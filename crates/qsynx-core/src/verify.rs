use crate::error::QsynxError;
use crate::ir::{Circuit, Clifford1q, Gate};
use crate::tableau::CliffordTableau;
use num_complex::Complex64;
use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// Maximum qubit count supported for exact dense unitary simulation.
pub const MAX_EXACT_UNITARY_QUBITS: usize = 10;

/// Maximum qubit count supported for sampled statevector equivalence verification.
pub const MAX_STATEVECTOR_QUBITS: usize = 20;

/// Result of circuit verification.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifyReport {
    pub equivalent: bool,
    pub unitary_error: Option<f64>,
    pub tableau_checked: bool,
}

/// Result of sampled statevector verification for medium-large circuits (`11..=20` qubits).
#[derive(Debug, Clone, PartialEq)]
pub struct SampledVerifyReport {
    pub equivalent: bool,
    pub num_samples: usize,
    pub max_state_error: f64,
    pub mean_state_error: f64,
}

#[inline]
fn c(re: f64, im: f64) -> Complex64 {
    Complex64::new(re, im)
}

#[inline]
fn mat2_mul(a: [[Complex64; 2]; 2], b: [[Complex64; 2]; 2]) -> [[Complex64; 2]; 2] {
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

/// Returns the 2x2 unitary matrix of a single-qubit IR gate.
#[must_use]
pub fn gate_1q_matrix(gate: Gate) -> Option<[[Complex64; 2]; 2]> {
    match gate {
        Gate::Clifford1q { gate: g1, .. } => Some(match g1 {
            Clifford1q::X => [[c(0.0, 0.0), c(1.0, 0.0)], [c(1.0, 0.0), c(0.0, 0.0)]],
            Clifford1q::Y => [[c(0.0, 0.0), c(0.0, -1.0)], [c(0.0, 1.0), c(0.0, 0.0)]],
            Clifford1q::Z => [[c(1.0, 0.0), c(0.0, 0.0)], [c(0.0, 0.0), c(-1.0, 0.0)]],
            Clifford1q::H => [
                [c(FRAC_1_SQRT_2, 0.0), c(FRAC_1_SQRT_2, 0.0)],
                [c(FRAC_1_SQRT_2, 0.0), c(-FRAC_1_SQRT_2, 0.0)],
            ],
            Clifford1q::S => [[c(1.0, 0.0), c(0.0, 0.0)], [c(0.0, 0.0), c(0.0, 1.0)]],
            Clifford1q::Sdg => [[c(1.0, 0.0), c(0.0, 0.0)], [c(0.0, 0.0), c(0.0, -1.0)]],
        }),
        Gate::T { .. } => {
            let p = PI / 4.0;
            Some([
                [c(1.0, 0.0), c(0.0, 0.0)],
                [c(0.0, 0.0), c(p.cos(), p.sin())],
            ])
        }
        Gate::Tdg { .. } => {
            let p = -PI / 4.0;
            Some([
                [c(1.0, 0.0), c(0.0, 0.0)],
                [c(0.0, 0.0), c(p.cos(), p.sin())],
            ])
        }
        Gate::Rz { angle, .. } => {
            let h = 0.5 * angle;
            Some([
                [c(h.cos(), -h.sin()), c(0.0, 0.0)],
                [c(0.0, 0.0), c(h.cos(), h.sin())],
            ])
        }
        Gate::Cnot { .. } => None,
    }
}

enum FusedOp {
    U1q {
        target: usize,
        mat: [[Complex64; 2]; 2],
    },
    Cnot {
        control: usize,
        target: usize,
    },
}

fn fuse_1q_runs(circuit: &Circuit) -> Vec<FusedOp> {
    let mut fused = Vec::new();
    let mut pending: Vec<Option<[[Complex64; 2]; 2]>> = vec![None; circuit.num_qubits];

    let flush =
        |q: usize, pending: &mut [Option<[[Complex64; 2]; 2]>], fused: &mut Vec<FusedOp>| {
            if let Some(mat) = pending[q].take() {
                fused.push(FusedOp::U1q { target: q, mat });
            }
        };

    for &g in &circuit.gates {
        match g {
            Gate::Cnot { control, target } => {
                flush(control, &mut pending, &mut fused);
                flush(target, &mut pending, &mut fused);
                fused.push(FusedOp::Cnot { control, target });
            }
            Gate::Clifford1q { target, .. }
            | Gate::T { target }
            | Gate::Tdg { target }
            | Gate::Rz { target, .. } => {
                let mat = gate_1q_matrix(g).expect("1q gate has matrix");
                pending[target] = Some(match pending[target] {
                    None => mat,
                    Some(prev) => mat2_mul(mat, prev),
                });
            }
        }
    }
    for q in 0..circuit.num_qubits {
        flush(q, &mut pending, &mut fused);
    }
    fused
}

/// Simulates the exact `2^n x 2^n` unitary matrix of a circuit for `n <= 10`.
pub fn simulate_unitary(circuit: &Circuit) -> Result<Vec<Complex64>, QsynxError> {
    let n = circuit.num_qubits;
    if n > MAX_EXACT_UNITARY_QUBITS {
        return Err(QsynxError::TooManyQubitsForExactUnitary {
            num_qubits: n,
            max_qubits: MAX_EXACT_UNITARY_QUBITS,
        });
    }
    for &g in &circuit.gates {
        g.validate(n)?;
    }

    let dim = 1usize << n;
    let mut u = vec![c(0.0, 0.0); dim * dim];
    for i in 0..dim {
        u[i * dim + i] = c(1.0, 0.0);
    }

    let fused = fuse_1q_runs(circuit);
    for op in fused {
        match op {
            FusedOp::U1q { target, mat } => {
                let bit = 1usize << target;
                for row_base in 0..dim {
                    if row_base & bit != 0 {
                        continue;
                    }
                    let row0 = row_base * dim;
                    let row1 = (row_base | bit) * dim;
                    for col in 0..dim {
                        let v0 = u[row0 + col];
                        let v1 = u[row1 + col];
                        u[row0 + col] = mat[0][0] * v0 + mat[0][1] * v1;
                        u[row1 + col] = mat[1][0] * v0 + mat[1][1] * v1;
                    }
                }
            }
            FusedOp::Cnot { control, target } => {
                let c_bit = 1usize << control;
                let t_bit = 1usize << target;
                for row_base in 0..dim {
                    if (row_base & c_bit) == 0 || (row_base & t_bit) != 0 {
                        continue;
                    }
                    let row0 = row_base * dim;
                    let row1 = (row_base | t_bit) * dim;
                    for col in 0..dim {
                        u.swap(row0 + col, row1 + col);
                    }
                }
            }
        }
    }
    Ok(u)
}

/// Computes exact phase-invariant operator-norm error for a 2x2 unitary (`n = 1`) without cancellation.
#[must_use]
pub fn phase_invariant_op_error_2x2(
    u_target: [[Complex64; 2]; 2],
    u_approx: [[Complex64; 2]; 2],
) -> f64 {
    // W = u_target^\dagger * u_approx = e^{i*phi} (cos(alpha)*I + i*sin(alpha)*(n . sigma))
    let w00 = u_target[0][0].conj() * u_approx[0][0] + u_target[1][0].conj() * u_approx[1][0];
    let w01 = u_target[0][0].conj() * u_approx[0][1] + u_target[1][0].conj() * u_approx[1][1];
    let w10 = u_target[0][1].conj() * u_approx[0][0] + u_target[1][1].conj() * u_approx[1][0];
    let w11 = u_target[0][1].conj() * u_approx[0][1] + u_target[1][1].conj() * u_approx[1][1];
    let mu = (w00 + w11) * 0.5;
    let cos_alpha = mu.norm().min(1.0);
    let traceless_frob_sq =
        (w00 - mu).norm_sqr() + (w11 - mu).norm_sqr() + w01.norm_sqr() + w10.norm_sqr();
    let sin_alpha = (0.5 * traceless_frob_sq).sqrt().min(1.0);
    let alpha = sin_alpha.atan2(cos_alpha);
    2.0 * (alpha * 0.5).sin()
}

/// Computes `min_phi ||U_out - exp(i*phi) U_in||_op` for `dim = 2^n` (`n <= 10`) in O(dim^2) time.
fn phase_invariant_op_error_dense(dim: usize, u_in: &[Complex64], u_out: &[Complex64]) -> f64 {
    if dim == 2 {
        let a = [[u_in[0], u_in[1]], [u_in[2], u_in[3]]];
        let b = [[u_out[0], u_out[1]], [u_out[2], u_out[3]]];
        return phase_invariant_op_error_2x2(a, b);
    }

    // Tr(U_in^\dagger U_out) = sum_{i,j} conj(U_in[i, j]) * U_out[i, j] in O(dim^2).
    let mut tr = c(0.0, 0.0);
    for idx in 0..(dim * dim) {
        tr += u_in[idx].conj() * u_out[idx];
    }

    let tr_norm = tr.norm();
    // If trace is near zero, matrix is very far from a scalar phase multiple of identity
    if tr_norm < 1e-6 * dim as f64 {
        let frob_sq = (2.0 * dim as f64 - 2.0 * tr_norm).max(0.0);
        return (frob_sq.sqrt() / (dim as f64).sqrt()).max(1.0);
    }

    // Compute ||(U_out - e^{i*phi} U_in)||_2 = ||U_in^\dagger U_out - e^{i*phi} I||_2
    // via O(dim^2) matvecs: D v = U_out v - e^{i*phi} U_in v, D^\dagger y = U_out^\dagger y - e^{-i*phi} U_in^\dagger y.
    let phi = tr.im.atan2(tr.re);
    let e_phi = c(phi.cos(), phi.sin());
    let e_neg_phi = e_phi.conj();

    // Direct cancellation-free Frobenius norm squared: sum |U_out - e^{i*phi} U_in|^2
    let mut direct_frob_sq = 0.0f64;
    for idx in 0..(dim * dim) {
        direct_frob_sq += (u_out[idx] - e_phi * u_in[idx]).norm_sqr();
    }
    let frob_rms = (direct_frob_sq / dim as f64).sqrt();

    let k = 8usize.min(dim);
    let mut q_vecs = vec![vec![c(0.0, 0.0); dim]; k];
    for (m, qv) in q_vecs.iter_mut().enumerate() {
        let mut norm_sq = 0.0;
        for (i, slot) in qv.iter_mut().enumerate() {
            let seed = ((m + 1) * 1315423911 + i * 2654435761) as f64;
            let val = c((seed * 0.12345).sin(), (seed * 0.54321).cos());
            *slot = val;
            norm_sq += val.norm_sqr();
        }
        let inv = 1.0 / norm_sq.sqrt();
        for x in qv.iter_mut() {
            *x *= inv;
        }
    }

    let mut tmp = vec![c(0.0, 0.0); dim];
    let mut nxt = vec![c(0.0, 0.0); dim];
    let mut max_sv = 0.0f64;

    for _iter in 0..24 {
        for m in 0..k {
            let (left, right) = q_vecs.split_at_mut(m);
            let cur = &mut right[0];
            for prev in left {
                let dot: Complex64 = prev.iter().zip(cur.iter()).map(|(a, b)| a.conj() * b).sum();
                for (c_val, p_val) in cur.iter_mut().zip(prev.iter()) {
                    *c_val -= dot * p_val;
                }
            }
            let nrm: f64 = cur.iter().map(Complex64::norm_sqr).sum::<f64>().sqrt();
            if nrm > 1e-15 {
                let inv = 1.0 / nrm;
                for x in cur.iter_mut() {
                    *x *= inv;
                }
            }
        }

        max_sv = 0.0;
        for v in &mut q_vecs {
            for (i, t_slot) in tmp.iter_mut().enumerate() {
                let row = i * dim;
                let mut s_out = c(0.0, 0.0);
                let mut s_in = c(0.0, 0.0);
                for (j, &vj) in v.iter().enumerate() {
                    s_out += u_out[row + j] * vj;
                    s_in += u_in[row + j] * vj;
                }
                *t_slot = s_out - e_phi * s_in;
            }
            let sv_est = tmp.iter().map(Complex64::norm_sqr).sum::<f64>().sqrt();
            if sv_est > max_sv {
                max_sv = sv_est;
            }
            nxt.fill(c(0.0, 0.0));
            for (i, &ti) in tmp.iter().enumerate() {
                let row = i * dim;
                let t_in = e_neg_phi * ti;
                for (j, nxt_j) in nxt.iter_mut().enumerate() {
                    *nxt_j += u_out[row + j].conj() * ti - u_in[row + j].conj() * t_in;
                }
            }
            let nrm = nxt.iter().map(Complex64::norm_sqr).sum::<f64>().sqrt();
            if nrm > 1e-30 {
                let inv = 1.0 / nrm;
                for (v_i, &n_i) in v.iter_mut().zip(nxt.iter()) {
                    *v_i = n_i * inv;
                }
            }
        }
    }

    max_sv.max(frob_rms)
}

/// Verifies that `output` is equivalent to `input` up to global phase within `eps`.
///
/// - For Clifford-only circuits, always checks the exact stabilizer/destabilizer tableau
///   (valid for arbitrary qubit counts).
/// - For `num_qubits <= 10`, computes exact dense unitaries and verifies `op_error <= eps`.
pub fn verify_circuit(
    input: &Circuit,
    output: &Circuit,
    eps: f64,
) -> Result<VerifyReport, QsynxError> {
    if !eps.is_finite() || eps < 0.0 {
        return Err(QsynxError::InvalidEpsilon { eps });
    }
    if input.num_qubits != output.num_qubits {
        return Err(QsynxError::QubitCountMismatch {
            expected: input.num_qubits,
            actual: output.num_qubits,
        });
    }
    if input.measures != output.measures {
        return Err(QsynxError::VerificationFailed {
            reason: format!(
                "terminal measurements mismatch (input={}, output={})",
                input.measures.len(),
                output.measures.len()
            ),
        });
    }

    let mut tableau_checked = false;
    if input.is_clifford_only() && output.is_clifford_only() {
        let t_in = CliffordTableau::from_circuit(input)?;
        let t_out = CliffordTableau::from_circuit(output)?;
        if t_in != t_out {
            return Err(QsynxError::VerificationFailed {
                reason: "Clifford tableau mismatch between input and output circuits".to_string(),
            });
        }
        tableau_checked = true;
    }

    if input.num_qubits <= MAX_EXACT_UNITARY_QUBITS {
        let u_in = simulate_unitary(input)?;
        let u_out = simulate_unitary(output)?;
        let dim = 1usize << input.num_qubits;
        let err = phase_invariant_op_error_dense(dim, &u_in, &u_out);
        let tol = eps * (1.0 + 1e-9) + 1e-11;
        if err > tol {
            return Err(QsynxError::VerificationFailed {
                reason: format!(
                    "unitary operator-norm error {err:.6e} exceeds tolerance {eps:.6e}"
                ),
            });
        }
        return Ok(VerifyReport {
            equivalent: true,
            unitary_error: Some(err),
            tableau_checked,
        });
    }

    if tableau_checked {
        return Ok(VerifyReport {
            equivalent: true,
            unitary_error: None,
            tableau_checked: true,
        });
    }

    Err(QsynxError::TooManyQubitsForExactUnitary {
        num_qubits: input.num_qubits,
        max_qubits: MAX_EXACT_UNITARY_QUBITS,
    })
}

/// Verifies a Clifford-only circuit pair using the exact tableau verifier regardless of qubit count.
pub fn verify_clifford_region(input: &Circuit, output: &Circuit) -> Result<(), QsynxError> {
    if input.num_qubits != output.num_qubits {
        return Err(QsynxError::QubitCountMismatch {
            expected: input.num_qubits,
            actual: output.num_qubits,
        });
    }
    if input.measures != output.measures {
        return Err(QsynxError::VerificationFailed {
            reason: format!(
                "terminal measurements mismatch (input={}, output={})",
                input.measures.len(),
                output.measures.len()
            ),
        });
    }
    let t_in = CliffordTableau::from_circuit(input)?;
    let t_out = CliffordTableau::from_circuit(output)?;
    if t_in != t_out {
        return Err(QsynxError::VerificationFailed {
            reason: "Clifford tableau mismatch".to_string(),
        });
    }
    Ok(())
}

/// Applies `circuit` to an initial statevector of length `2^n` (for `n <= 20`).
pub fn apply_circuit_to_statevector(
    circuit: &Circuit,
    state: &mut [Complex64],
) -> Result<(), QsynxError> {
    let n = circuit.num_qubits;
    if n > MAX_STATEVECTOR_QUBITS {
        return Err(QsynxError::TooManyQubitsForExactUnitary {
            num_qubits: n,
            max_qubits: MAX_STATEVECTOR_QUBITS,
        });
    }
    let dim = 1usize << n;
    if state.len() != dim {
        return Err(QsynxError::VerificationFailed {
            reason: format!("statevector length {} != 2^{n}", state.len()),
        });
    }
    for &g in &circuit.gates {
        g.validate(n)?;
    }

    let fused = fuse_1q_runs(circuit);
    for op in fused {
        match op {
            FusedOp::U1q { target, mat } => {
                let bit = 1usize << target;
                for idx in 0..dim {
                    if idx & bit != 0 {
                        continue;
                    }
                    let i0 = idx;
                    let i1 = idx | bit;
                    let v0 = state[i0];
                    let v1 = state[i1];
                    state[i0] = mat[0][0] * v0 + mat[0][1] * v1;
                    state[i1] = mat[1][0] * v0 + mat[1][1] * v1;
                }
            }
            FusedOp::Cnot { control, target } => {
                let c_bit = 1usize << control;
                let t_bit = 1usize << target;
                for idx in 0..dim {
                    if (idx & c_bit) == 0 || (idx & t_bit) != 0 {
                        continue;
                    }
                    state.swap(idx, idx | t_bit);
                }
            }
        }
    }
    Ok(())
}

fn build_product_state(num_qubits: usize, seed: u64) -> Vec<Complex64> {
    let dim = 1usize << num_qubits;
    let mut s = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut next_f64 = || -> f64 {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s as f64) / (u64::MAX as f64)
    };

    let mut q_states = Vec::with_capacity(num_qubits);
    for _ in 0..num_qubits {
        let theta = next_f64() * PI;
        let phi = next_f64() * 2.0 * PI;
        let a0 = c((theta * 0.5).cos(), 0.0);
        let sin_h = (theta * 0.5).sin();
        let a1 = c(sin_h * phi.cos(), sin_h * phi.sin());
        q_states.push((a0, a1));
    }

    let mut state = vec![c(0.0, 0.0); dim];
    for (idx, slot) in state.iter_mut().enumerate() {
        let mut amp = c(1.0, 0.0);
        for (q, &(a0, a1)) in q_states.iter().enumerate() {
            amp *= if (idx >> q) & 1 == 0 { a0 } else { a1 };
        }
        *slot = amp;
    }
    state
}

/// Statistical statevector verification across `num_samples` deterministic Haar-random product states
/// (valid up to `MAX_STATEVECTOR_QUBITS = 20`). Checks `min_phi ||U_out |psi> - e^{i phi} U_in |psi>||_2 <= eps`.
pub fn verify_sampled_statevector(
    input: &Circuit,
    output: &Circuit,
    eps: f64,
    num_samples: usize,
) -> Result<SampledVerifyReport, QsynxError> {
    if !eps.is_finite() || eps < 0.0 {
        return Err(QsynxError::InvalidEpsilon { eps });
    }
    if input.num_qubits != output.num_qubits {
        return Err(QsynxError::QubitCountMismatch {
            expected: input.num_qubits,
            actual: output.num_qubits,
        });
    }
    if input.measures != output.measures {
        return Err(QsynxError::VerificationFailed {
            reason: format!(
                "terminal measurements mismatch (input={}, output={})",
                input.measures.len(),
                output.measures.len()
            ),
        });
    }
    if input.num_qubits > MAX_STATEVECTOR_QUBITS {
        return Err(QsynxError::TooManyQubitsForExactUnitary {
            num_qubits: input.num_qubits,
            max_qubits: MAX_STATEVECTOR_QUBITS,
        });
    }
    if input.measures != output.measures {
        return Err(QsynxError::VerificationFailed {
            reason: format!(
                "terminal measurements mismatch (input={}, output={})",
                input.measures.len(),
                output.measures.len()
            ),
        });
    }
    let samples = num_samples.max(1);
    let mut max_err = 0.0f64;
    let mut sum_err = 0.0f64;

    for sample_idx in 0..samples {
        let init = build_product_state(input.num_qubits, (sample_idx as u64) + 1);
        let mut s_in = init.clone();
        let mut s_out = init;
        apply_circuit_to_statevector(input, &mut s_in)?;
        apply_circuit_to_statevector(output, &mut s_out)?;

        // Optimal phase phi = arg(<s_in | s_out>)
        let mut overlap = c(0.0, 0.0);
        for (a, b) in s_in.iter().zip(s_out.iter()) {
            overlap += a.conj() * b;
        }
        let phi = overlap.im.atan2(overlap.re);
        let e_phi = c(phi.cos(), phi.sin());

        // Direct cancellation-free L2 norm
        let err_sq: f64 = s_in
            .iter()
            .zip(s_out.iter())
            .map(|(a, b)| (*b - e_phi * (*a)).norm_sqr())
            .sum();
        let err = err_sq.sqrt();
        if err > max_err {
            max_err = err;
        }
        sum_err += err;
    }

    let tol = eps * (1.0 + 1e-9) + 1e-11;
    if max_err > tol {
        return Err(QsynxError::VerificationFailed {
            reason: format!("sampled statevector error {max_err:.6e} exceeds tolerance {eps:.6e}"),
        });
    }

    Ok(SampledVerifyReport {
        equivalent: true,
        num_samples: samples,
        max_state_error: max_err,
        mean_state_error: sum_err / (samples as f64),
    })
}
