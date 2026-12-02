use crate::error::QsynxError;
use crate::ir::{normalize_angle, Circuit, Clifford1q, Gate};
use crate::pass::{Pass, PassReport};
use crate::passes::clifford1q_table::Clifford1qElem;
use std::f64::consts::PI;

/// Converts an `Rz(angle)` that is an exact multiple of `pi/2` (within `tol`) into `Clifford1q`,
/// or `None` if identity (`0 mod 2pi`), or `Some(None)` if not a multiple of `pi/2`.
pub(crate) fn simplify_rz_angle(angle: f64, tol: f64) -> Result<Option<Clifford1q>, ()> {
    let norm = normalize_angle(angle);
    let step = PI / 2.0;
    let k = (norm / step).round();
    if (norm - k * step).abs() > tol {
        return Err(());
    }
    let m = ((k as i64).rem_euclid(4)) as u8;
    Ok(match m {
        0 => None,
        1 => Some(Clifford1q::S),
        2 => Some(Clifford1q::Z),
        3 => Some(Clifford1q::Sdg),
        _ => unreachable!(),
    })
}

/// Cancels adjacent inverses, collapses 1q Clifford runs via the 24-element Clifford group table,
/// merges adjacent Z-rotations (`Rz`, `T`, `Tdg`), and cancels identical adjacent `CNOT`s.
#[derive(Debug, Default, Clone, Copy)]
pub struct CancelInversesPass;

impl Pass for CancelInversesPass {
    fn name(&self) -> &'static str {
        "cancel_inverses"
    }

    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rz_before = circuit.rz_count();
        let gates_before = circuit.gates.len();

        let mut work = circuit.gates.clone();
        loop {
            let next = run_single_pass(circuit.num_qubits, &work);
            if next == work {
                break;
            }
            work = next;
        }

        let mut out = Circuit::new(circuit.num_qubits);
        out.qreg_name = circuit.qreg_name.clone();
        for g in work {
            out.push_gate(g)?;
        }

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

fn run_single_pass(num_qubits: usize, gates: &[Gate]) -> Vec<Gate> {
    // Per-qubit pending tail representation to merge 1q runs cleanly between CNOTs.
    let mut out: Vec<Gate> = Vec::with_capacity(gates.len());
    let mut pending_cliff: Vec<Clifford1qElem> = vec![Clifford1qElem::IDENTITY; num_qubits];
    // Per-qubit index in `out` of the last emitted 1q non-Clifford (`Rz`/`T`/`Tdg`) if no CNOT touched that qubit since.
    let mut last_z_rot: Vec<Option<usize>> = vec![None; num_qubits];

    let flush_cliff = |q: usize, pending: &mut [Clifford1qElem], out: &mut Vec<Gate>| {
        let elem = std::mem::replace(&mut pending[q], Clifford1qElem::IDENTITY);
        for &cg in elem.to_gates() {
            out.push(Gate::Clifford1q {
                gate: cg,
                target: q,
            });
        }
    };

    for &g in gates {
        match g {
            Gate::Clifford1q {
                gate: cg,
                target: q,
            } => {
                let elem = Clifford1qElem::from_gate(cg);
                // If there is an active Z-rotation just before this Clifford and `elem` is Z-diagonal,
                // keep accumulating in `pending_cliff[q]` unless a non-diagonal Clifford breaks it.
                pending_cliff[q] = pending_cliff[q].then(elem);
                // Note: if `pending_cliff[q]` is NOT Z-diagonal, any later Rz cannot merge with `last_z_rot[q]`,
                // which we check when an Rz arrives!
            }
            Gate::Rz { angle, target: q } => {
                let norm = normalize_angle(angle);
                if let Ok(maybe_cliff) = simplify_rz_angle(norm, 1e-12) {
                    if let Some(cg) = maybe_cliff {
                        pending_cliff[q] = pending_cliff[q].then(Clifford1qElem::from_gate(cg));
                    }
                    continue;
                }
                // Can we commute `pending_cliff[q]` past this `Rz` to merge with `last_z_rot[q]`?
                if let Some(prev_idx) = last_z_rot[q] {
                    if pending_cliff[q].is_z_diagonal() {
                        // Z-diagonal Clifford commutes with Rz!
                        if let Some(merged_angle) = combine_z_gate(out[prev_idx], norm) {
                            update_or_clear_z_gate(
                                &mut out,
                                prev_idx,
                                q,
                                merged_angle,
                                &mut pending_cliff[q],
                                &mut last_z_rot[q],
                            );
                            continue;
                        }
                    } else if pending_cliff[q].flips_z() {
                        // X or Y flips sign of Rz: C * Rz(a) = Rz(-a) * C
                        if let Some(merged_angle) = combine_z_gate(out[prev_idx], -norm) {
                            update_or_clear_z_gate(
                                &mut out,
                                prev_idx,
                                q,
                                merged_angle,
                                &mut pending_cliff[q],
                                &mut last_z_rot[q],
                            );
                            continue;
                        }
                    }
                }
                flush_cliff(q, &mut pending_cliff, &mut out);
                let idx = out.len();
                out.push(Gate::Rz {
                    angle: norm,
                    target: q,
                });
                last_z_rot[q] = Some(idx);
            }
            Gate::T { target: q } | Gate::Tdg { target: q } => {
                let theta = if matches!(g, Gate::T { .. }) {
                    PI / 4.0
                } else {
                    -PI / 4.0
                };
                if let Some(prev_idx) = last_z_rot[q] {
                    if pending_cliff[q].is_z_diagonal() {
                        if let Some(merged_angle) = combine_z_gate(out[prev_idx], theta) {
                            update_or_clear_z_gate(
                                &mut out,
                                prev_idx,
                                q,
                                merged_angle,
                                &mut pending_cliff[q],
                                &mut last_z_rot[q],
                            );
                            continue;
                        }
                    } else if pending_cliff[q].flips_z() {
                        if let Some(merged_angle) = combine_z_gate(out[prev_idx], -theta) {
                            update_or_clear_z_gate(
                                &mut out,
                                prev_idx,
                                q,
                                merged_angle,
                                &mut pending_cliff[q],
                                &mut last_z_rot[q],
                            );
                            continue;
                        }
                    }
                }
                flush_cliff(q, &mut pending_cliff, &mut out);
                let idx = out.len();
                out.push(g);
                last_z_rot[q] = Some(idx);
            }
            Gate::Cnot { control, target } => {
                flush_cliff(control, &mut pending_cliff, &mut out);
                flush_cliff(target, &mut pending_cliff, &mut out);
                last_z_rot[control] = None;
                last_z_rot[target] = None;
                // Cancel immediate CNOT(c, t); CNOT(c, t) when no intervening gates on c or t exist in `out`
                if let Some(&Gate::Cnot {
                    control: pc,
                    target: pt,
                }) = out.last()
                {
                    if pc == control && pt == target {
                        out.pop();
                        continue;
                    }
                }
                out.push(Gate::Cnot { control, target });
            }
        }
    }

    for q in 0..num_qubits {
        flush_cliff(q, &mut pending_cliff, &mut out);
    }

    // Compact any placeholder identities (e.g. Rz(0) replaced by no-op marker via Clifford? Wait: we rewrite in-place)
    // Remove adjacent CNOT cancellations across disjoint-qubit gates and drop Rz(0) placeholders.
    compact_cnot_and_zero_rz(num_qubits, out)
}

fn combine_z_gate(prev: Gate, add_angle: f64) -> Option<f64> {
    let prev_angle = match prev {
        Gate::Rz { angle, .. } => angle,
        Gate::T { .. } => PI / 4.0,
        Gate::Tdg { .. } => -PI / 4.0,
        _ => return None,
    };
    Some(normalize_angle(prev_angle + add_angle))
}

fn update_or_clear_z_gate(
    out: &mut [Gate],
    prev_idx: usize,
    q: usize,
    merged_angle: f64,
    pending_q: &mut Clifford1qElem,
    last_rot_q: &mut Option<usize>,
) {
    if let Ok(maybe_cliff) = simplify_rz_angle(merged_angle, 1e-12) {
        // Merged rotation became Identity or a Clifford!
        // Mark `out[prev_idx]` as `Rz(0.0)` (deleted in compaction) and fold Clifford into `pending_q`
        // (note: if `pending_q` was X/Y, `Z_cliff * pending_q` commutes up to `C * Z = Z^\dagger * C`,
        // so we prepend `maybe_cliff` BEFORE `pending_q`: `new_pending = cliff.then(*pending_q)`!).
        out[prev_idx] = Gate::Rz {
            angle: 0.0,
            target: q,
        };
        if let Some(cg) = maybe_cliff {
            *pending_q = Clifford1qElem::from_gate(cg).then(*pending_q);
        }
        *last_rot_q = None;
    } else if (merged_angle - PI / 4.0).abs() < 1e-12 {
        out[prev_idx] = Gate::T { target: q };
    } else if (merged_angle + PI / 4.0).abs() < 1e-12 {
        out[prev_idx] = Gate::Tdg { target: q };
    } else {
        out[prev_idx] = Gate::Rz {
            angle: merged_angle,
            target: q,
        };
    }
}

fn compact_cnot_and_zero_rz(num_qubits: usize, gates: Vec<Gate>) -> Vec<Gate> {
    let mut out: Vec<Gate> = Vec::with_capacity(gates.len());
    // Track last gate index in `out` touching each qubit to cancel CNOT(c,t); CNOT(c,t) even across disjoint qubits
    let mut last_on_qubit: Vec<Option<usize>> = vec![None; num_qubits];
    let mut removed = Vec::new();

    for g in gates {
        if let Gate::Rz { angle, .. } = g {
            if angle.abs() <= 1e-12 {
                continue;
            }
        }
        if let Gate::Cnot { control, target } = g {
            if let (Some(i1), Some(i2)) = (last_on_qubit[control], last_on_qubit[target]) {
                if i1 == i2 {
                    if let Gate::Cnot {
                        control: pc,
                        target: pt,
                    } = out[i1]
                    {
                        if pc == control && pt == target {
                            removed[i1] = true;
                            // Recompute last_on_qubit conservatively by marking None? Wait: a single scan after is safer!
                            // To remain exact, set both to None or rebuild in outer fixpoint loop!
                            last_on_qubit[control] = None;
                            last_on_qubit[target] = None;
                            continue;
                        }
                    }
                }
            }
        }
        let idx = out.len();
        out.push(g);
        removed.push(false);
        match g {
            Gate::Clifford1q { target: q, .. }
            | Gate::T { target: q }
            | Gate::Tdg { target: q }
            | Gate::Rz { target: q, .. } => {
                last_on_qubit[q] = Some(idx);
            }
            Gate::Cnot { control, target } => {
                last_on_qubit[control] = Some(idx);
                last_on_qubit[target] = Some(idx);
            }
        }
    }

    out.into_iter()
        .zip(removed)
        .filter_map(|(g, rem)| if rem { None } else { Some(g) })
        .collect()
}
