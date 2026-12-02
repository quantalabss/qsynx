use crate::error::QsynxError;
use crate::ir::{normalize_angle, Circuit, Clifford1q, Gate};
use crate::pass::{Pass, PassReport};
use crate::passes::cancel_inverses::{simplify_rz_angle, CancelInversesPass};
use std::collections::HashMap;
use std::f64::consts::PI;

/// Fuses phase gadgets within `{CNOT, Z, S, Sdg, T, Tdg, Rz}` phase-polynomial subregions
/// and simplifies CNOT ladders of adjacent matching gadgets.
///
/// Inside any CNOT-dihedral block (no `H`, `X`, `Y` gates), every diagonal rotation contributes
/// a phase `theta * (p . x mod 2)` for a parity bitvector `p in F_2^n`. Identical parities fuse
/// unconditionally, and linear-boolean parities of weight 1 collapse back into 1q gates without
/// needing CNOTs.
#[derive(Debug, Default, Clone, Copy)]
pub struct FusePhaseGadgetsPass;

impl Pass for FusePhaseGadgetsPass {
    fn name(&self) -> &'static str {
        "fuse_phase_gadgets"
    }

    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rz_before = circuit.rz_count();
        let gates_before = circuit.gates.len();

        let n = circuit.num_qubits;
        let mut out_gates: Vec<Gate> = Vec::with_capacity(circuit.gates.len());

        // Partition circuit into maximal `{CNOT, Z, S, Sdg, T, Tdg, Rz}` blocks separated by H/X/Y.
        let mut i = 0usize;
        while i < circuit.gates.len() {
            if !is_cnot_dihedral(circuit.gates[i]) {
                out_gates.push(circuit.gates[i]);
                i += 1;
                continue;
            }
            let start = i;
            while i < circuit.gates.len() && is_cnot_dihedral(circuit.gates[i]) {
                i += 1;
            }
            let block = &circuit.gates[start..i];
            if block
                .iter()
                .any(|g| matches!(g, Gate::Rz { .. } | Gate::T { .. } | Gate::Tdg { .. }))
            {
                let opt_block = optimize_phase_poly_block(n, block);
                out_gates.extend(opt_block);
            } else {
                out_gates.extend_from_slice(block);
            }
        }

        let mut tmp = Circuit::new(n);
        tmp.qreg_name = circuit.qreg_name.clone();
        for g in out_gates {
            tmp.push_gate(g)?;
        }
        let (out, _) = CancelInversesPass.run(&tmp)?;

        let rep = PassReport {
            pass_name: self.name(),
            rz_before,
            rz_after: out.rz_count(),
            gates_before,
            gates_after: out.gates.len(),
        };
        Ok((out, rep))
    }
}

fn is_cnot_dihedral(g: Gate) -> bool {
    matches!(
        g,
        Gate::Cnot { .. }
            | Gate::Rz { .. }
            | Gate::T { .. }
            | Gate::Tdg { .. }
            | Gate::Clifford1q {
                gate: Clifford1q::Z | Clifford1q::S | Clifford1q::Sdg,
                ..
            }
    )
}

/// Uses parity tracking in F_2^n inside a CNOT-dihedral block:
/// - Tracks `parity[q]`: current linear boolean function `x_target_new` in terms of block inputs.
/// - Aggregates rotations sharing the exact same parity bitvector into the FIRST occurrence
///   (or a weight-1 wire if encountered at weight 1!) without adding any new CNOTs.
fn optimize_phase_poly_block(num_qubits: usize, block: &[Gate]) -> Vec<Gate> {
    // Use bit-packed Vec<u64> for parity rows so arbitrary qubit counts work cleanly.
    let words = num_qubits.div_ceil(64);
    let mut basis: Vec<Vec<u64>> = (0..num_qubits)
        .map(|q| {
            let mut row = vec![0u64; words];
            row[q / 64] |= 1u64 << (q % 64);
            row
        })
        .collect();

    // Map parity -> index in `block` of the canonical rotation holding that parity's sum
    let mut parity_owner: HashMap<Vec<u64>, (usize, usize, f64)> = HashMap::new();
    let mut angles: Vec<Option<f64>> = vec![None; block.len()];

    for (idx, &g) in block.iter().enumerate() {
        match g {
            Gate::Cnot { control, target } => {
                // Target wire computes x_control XOR x_target
                let ctrl_row = basis[control].clone();
                for w in 0..words {
                    basis[target][w] ^= ctrl_row[w];
                }
            }
            Gate::Rz { angle, target } => {
                let p = basis[target].clone();
                if let Some((owner_idx, _, sum)) = parity_owner.get_mut(&p) {
                    *sum = normalize_angle(*sum + angle);
                    angles[*owner_idx] = Some(*sum);
                    angles[idx] = Some(0.0);
                } else {
                    let a = normalize_angle(angle);
                    parity_owner.insert(p, (idx, target, a));
                    angles[idx] = Some(a);
                }
            }
            Gate::T { target } | Gate::Tdg { target } => {
                let a_in = if matches!(g, Gate::T { .. }) {
                    PI / 4.0
                } else {
                    -PI / 4.0
                };
                let p = basis[target].clone();
                if let Some((owner_idx, _, sum)) = parity_owner.get_mut(&p) {
                    *sum = normalize_angle(*sum + a_in);
                    angles[*owner_idx] = Some(*sum);
                    angles[idx] = Some(0.0);
                } else {
                    parity_owner.insert(p, (idx, target, a_in));
                    angles[idx] = Some(a_in);
                }
            }
            Gate::Clifford1q { gate: g1, target } => {
                let a_in = match g1 {
                    Clifford1q::S => PI / 2.0,
                    Clifford1q::Z => PI,
                    Clifford1q::Sdg => -PI / 2.0,
                    _ => unreachable!(),
                };
                let p = basis[target].clone();
                if let Some((owner_idx, _, sum)) = parity_owner.get_mut(&p) {
                    *sum = normalize_angle(*sum + a_in);
                    angles[*owner_idx] = Some(*sum);
                    angles[idx] = Some(0.0);
                } else {
                    parity_owner.insert(p, (idx, target, a_in));
                    angles[idx] = Some(a_in);
                }
            }
        }
    }

    let mut res = Vec::with_capacity(block.len());
    for (idx, &g) in block.iter().enumerate() {
        match g {
            Gate::Cnot { .. } => res.push(g),
            Gate::Rz { target, .. }
            | Gate::T { target }
            | Gate::Tdg { target }
            | Gate::Clifford1q { target, .. } => {
                let a = angles[idx].unwrap_or(0.0);
                if a.abs() <= 1e-12 {
                    continue;
                }
                if let Ok(maybe_cliff) = simplify_rz_angle(a, 1e-12) {
                    if let Some(cg) = maybe_cliff {
                        res.push(Gate::Clifford1q { gate: cg, target });
                    }
                } else if (a - PI / 4.0).abs() < 1e-12 {
                    res.push(Gate::T { target });
                } else if (a + PI / 4.0).abs() < 1e-12 {
                    res.push(Gate::Tdg { target });
                } else {
                    res.push(Gate::Rz { angle: a, target });
                }
            }
        }
    }
    res
}
