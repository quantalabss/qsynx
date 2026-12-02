use crate::CliffordOrT;
use num_complex::Complex64;
use qsynx_core::{
    gate_1q_matrix, normalize_angle, phase_invariant_op_error_2x2, Circuit, Clifford1q, Gate,
    QsynxError,
};
use std::collections::HashSet;
use std::sync::OnceLock;

#[inline]
fn c(re: f64, im: f64) -> Complex64 {
    Complex64::new(re, im)
}

#[inline]
fn mat_mul(a: [[Complex64; 2]; 2], b: [[Complex64; 2]; 2]) -> [[Complex64; 2]; 2] {
    [
        [
            a[0][0] * b[0][0] + a[0][1] * b[1][0],
            a[0][0] * b[0][1] + a[0][1] * b[1][1],
        ],
        [
            a[1][0] * b[0][0] + a[1][1] * b[1][0],
            a[1][0] * b[0][1] + a[1][1] * b[1][1],
        ],
    ]
}

struct ExactEntry {
    mat: [[Complex64; 2]; 2],
    gates: Vec<CliffordOrT>,
}

fn all_clifford_1q_mats() -> Vec<([[Complex64; 2]; 2], Vec<CliffordOrT>)> {
    // Generate all 24 1q Clifford matrices up to global phase
    let gens = [
        Clifford1q::H,
        Clifford1q::S,
        Clifford1q::Sdg,
        Clifford1q::X,
        Clifford1q::Y,
        Clifford1q::Z,
    ];
    let mut entries: Vec<([[Complex64; 2]; 2], Vec<CliffordOrT>)> = Vec::new();
    let id = [[c(1.0, 0.0), c(0.0, 0.0)], [c(0.0, 0.0), c(1.0, 0.0)]];
    entries.push((id, Vec::new()));

    let mut idx = 0usize;
    while idx < entries.len() {
        let (cur_mat, cur_gates) = (entries[idx].0, entries[idx].1.clone());
        idx += 1;
        for &g in &gens {
            let gm = gate_1q_matrix(Gate::Clifford1q { gate: g, target: 0 }).unwrap();
            let nxt = mat_mul(gm, cur_mat);
            if !entries
                .iter()
                .any(|(m, _)| phase_invariant_op_error_2x2(*m, nxt) < 1e-10)
            {
                let mut ng = cur_gates.clone();
                ng.push(CliffordOrT::Clifford(g));
                entries.push((nxt, ng));
            }
        }
    }
    entries
}

/// Canonicalizes a 2x2 unitary up to global phase into a quantized integer key for O(1) lookup.
fn canonical_unitary_key(u: [[Complex64; 2]; 2]) -> [i64; 8] {
    // Pick the entry with largest magnitude to fix the global phase deterministically.
    let entries = [u[0][0], u[0][1], u[1][0], u[1][1]];
    let mut best = entries[0];
    let mut best_norm = best.norm_sqr();
    for &e in &entries[1..] {
        let n = e.norm_sqr();
        if n > best_norm + 1e-12 {
            best = e;
            best_norm = n;
        }
    }
    let inv_phase = if best_norm > 0.0 {
        best.conj() / best_norm.sqrt()
    } else {
        c(1.0, 0.0)
    };
    let q = |x: f64| (x * 1e9).round() as i64;
    let a = u[0][0] * inv_phase;
    let b = u[0][1] * inv_phase;
    let d = u[1][0] * inv_phase;
    let e = u[1][1] * inv_phase;
    [
        q(a.re),
        q(a.im),
        q(b.re),
        q(b.im),
        q(d.re),
        q(d.im),
        q(e.re),
        q(e.im),
    ]
}

fn exact_small_t_table() -> &'static Vec<Vec<ExactEntry>> {
    static TABLE: OnceLock<Vec<Vec<ExactEntry>>> = OnceLock::new();
    TABLE.get_or_init(|| {
        // Buckets by T-count: 0, 1, 2, 3 (trasyn-style exact small-T dictionary)
        let cliffords = all_clifford_1q_mats();
        let t_mat = gate_1q_matrix(Gate::T { target: 0 }).unwrap();
        let tdg_mat = gate_1q_matrix(Gate::Tdg { target: 0 }).unwrap();

        let mut seen_keys: HashSet<[i64; 8]> = HashSet::with_capacity(4096);
        let mut by_t: Vec<Vec<ExactEntry>> = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];

        // T = 0
        for (m, g) in &cliffords {
            seen_keys.insert(canonical_unitary_key(*m));
            by_t[0].push(ExactEntry {
                mat: *m,
                gates: g.clone(),
            });
        }

        // T = 1..=3: append (T or Tdg) + Clifford to previous level, deduplicating modulo global phase in O(1)
        for t_lvl in 1..=3 {
            let prev_len = by_t[t_lvl - 1].len();
            for p_idx in 0..prev_len {
                let base_mat = by_t[t_lvl - 1][p_idx].mat;
                let base_gates = by_t[t_lvl - 1][p_idx].gates.clone();
                for (t_gate, tm) in [(CliffordOrT::T, t_mat), (CliffordOrT::Tdg, tdg_mat)] {
                    let with_t = mat_mul(tm, base_mat);
                    for (cm, cg) in &cliffords {
                        let cand = mat_mul(*cm, with_t);
                        let key = canonical_unitary_key(cand);
                        if seen_keys.insert(key) {
                            let mut ng = base_gates.clone();
                            ng.push(t_gate);
                            ng.extend_from_slice(cg);
                            by_t[t_lvl].push(ExactEntry {
                                mat: cand,
                                gates: ng,
                            });
                        }
                    }
                }
            }
        }
        by_t
    })
}

/// Attempts whole-unitary exact synthesis for a 2x2 matrix up to `3` T gates.
#[must_use]
pub fn try_exact_small_t_1q(u: [[Complex64; 2]; 2], tol: f64) -> Option<Vec<CliffordOrT>> {
    for bucket in exact_small_t_table() {
        for entry in bucket {
            if phase_invariant_op_error_2x2(u, entry.mat) <= tol {
                return Some(entry.gates.clone());
            }
        }
    }
    None
}

/// ZYZ Euler decomposition of any 2x2 unitary `U` (up to global phase) into
/// `Rz(lam) -> Ry(theta) -> Rz(phi)` (circuit order).
#[must_use]
pub fn zyz_euler_decompose(u: [[Complex64; 2]; 2]) -> (f64, f64, f64) {
    // Normalize det(U) to 1 -> SU(2)
    let det = u[0][0] * u[1][1] - u[0][1] * u[1][0];
    let phase = det.im.atan2(det.re) * 0.5;
    let inv_phase = c(phase.cos(), -phase.sin());
    let s00 = u[0][0] * inv_phase;
    let s01 = u[0][1] * inv_phase;
    let s10 = u[1][0] * inv_phase;
    let s11 = u[1][1] * inv_phase;

    // For SU(2):
    // s00 = exp(-i(phi+lam)/2) cos(theta/2)
    // s10 = exp(i(phi-lam)/2) sin(theta/2)
    let c_half = s00.norm().clamp(0.0, 1.0);
    let s_half = s10.norm().clamp(0.0, 1.0);
    let theta = 2.0 * s_half.atan2(c_half);

    let (phi, lam) = if s_half < 1e-12 {
        // Pure Z rotation: s00 = exp(-i*(phi+lam)/2), s11 = exp(i*(phi+lam)/2)
        let sum = 2.0 * s11.im.atan2(s11.re);
        (normalize_angle(sum), 0.0)
    } else if c_half < 1e-12 {
        // Pure X/Y plane rotation (theta = pi): s10 = exp(i*(phi-lam)/2), s01 = -exp(-i*(phi-lam)/2)
        let diff = 2.0 * s10.im.atan2(s10.re);
        (normalize_angle(diff), 0.0)
    } else {
        let sum_half = s11.im.atan2(s11.re); // (phi + lam) / 2
        let diff_half = s10.im.atan2(s10.re); // (phi - lam) / 2
        let _ = s01;
        (
            normalize_angle(sum_half + diff_half),
            normalize_angle(sum_half - diff_half),
        )
    };
    (normalize_angle(theta), phi, lam)
}

fn zyz_to_gates(theta: f64, phi: f64, lam: f64, target: usize) -> Vec<Gate> {
    let mut out = Vec::new();
    let push_rz = |a: f64, out: &mut Vec<Gate>| {
        let n = normalize_angle(a);
        if n.abs() > 1e-12 {
            out.push(Gate::Rz { angle: n, target });
        }
    };
    push_rz(lam, &mut out);
    let nt = normalize_angle(theta);
    if nt.abs() > 1e-12 {
        out.push(Gate::Clifford1q {
            gate: Clifford1q::Sdg,
            target,
        });
        out.push(Gate::Clifford1q {
            gate: Clifford1q::H,
            target,
        });
        out.push(Gate::Rz { angle: nt, target });
        out.push(Gate::Clifford1q {
            gate: Clifford1q::H,
            target,
        });
        out.push(Gate::Clifford1q {
            gate: Clifford1q::S,
            target,
        });
    }
    push_rz(phi, &mut out);
    out
}

/// Collapses contiguous multi-rotation 1-qubit blocks between 2-qubit gates using
/// exact small-T dictionary synthesis (<=3 T gates) or ZYZ Euler reduction when
/// doing so strictly reduces the number of continuous `Rz` gates.
pub fn compress_1q_blocks(circuit: &Circuit) -> Result<Circuit, QsynxError> {
    let mut out_gates: Vec<Gate> = Vec::with_capacity(circuit.gates.len());
    let mut pending: Vec<Vec<Gate>> = vec![Vec::new(); circuit.num_qubits];

    let flush_q = |q: usize, pending: &mut [Vec<Gate>], out: &mut Vec<Gate>| {
        let block = std::mem::take(&mut pending[q]);
        if block.is_empty() {
            return;
        }
        let n_noncliff = block.iter().filter(|g| !g.is_clifford()).count();
        if n_noncliff <= 1 {
            out.extend(block);
            return;
        }

        // Compute exact 2x2 unitary of the 1q block
        let mut mat = [[c(1.0, 0.0), c(0.0, 0.0)], [c(0.0, 0.0), c(1.0, 0.0)]];
        for &g in &block {
            if let Some(gm) = gate_1q_matrix(g) {
                mat = mat_mul(gm, mat);
            }
        }

        // Check exact <=3 T-gate dictionary first
        if let Some(exact) = try_exact_small_t_1q(mat, 1e-10) {
            let exact_t = exact
                .iter()
                .filter(|g| matches!(g, CliffordOrT::T | CliffordOrT::Tdg))
                .count();
            let block_rz = block
                .iter()
                .filter(|g| matches!(g, Gate::Rz { .. }))
                .count();
            if block_rz > 0 || exact_t <= n_noncliff {
                for g in exact {
                    out.push(g.into_gate(q));
                }
                return;
            }
        }

        // Otherwise check if ZYZ Euler reduces the number of Rz gates (e.g. >3 Rz in a block)
        let block_rz = block
            .iter()
            .filter(|g| matches!(g, Gate::Rz { .. }))
            .count();
        if block_rz > 3 {
            let (theta, phi, lam) = zyz_euler_decompose(mat);
            let zyz = zyz_to_gates(theta, phi, lam, q);
            let zyz_rz = zyz.iter().filter(|g| matches!(g, Gate::Rz { .. })).count();
            if zyz_rz < block_rz {
                out.extend(zyz);
                return;
            }
        }

        out.extend(block);
    };

    for &g in &circuit.gates {
        match g {
            Gate::Cnot { control, target } => {
                flush_q(control, &mut pending, &mut out_gates);
                flush_q(target, &mut pending, &mut out_gates);
                out_gates.push(g);
            }
            Gate::Clifford1q { target, .. }
            | Gate::T { target }
            | Gate::Tdg { target }
            | Gate::Rz { target, .. } => {
                pending[target].push(g);
            }
        }
    }
    for q in 0..circuit.num_qubits {
        flush_q(q, &mut pending, &mut out_gates);
    }

    let mut out = Circuit::new(circuit.num_qubits);
    out.qreg_name = circuit.qreg_name.clone();
    for g in out_gates {
        out.push_gate(g)?;
    }
    Ok(out)
}
