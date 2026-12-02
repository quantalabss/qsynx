use crate::error::QsynxError;
use crate::ir::{Circuit, Clifford1q, Gate};
use crate::pass::{Pass, PassReport};
use crate::passes::cancel_inverses::CancelInversesPass;

/// Commutes Cliffords past `Rz`/`T`/`Tdg` and CNOT controls/targets to expose rotation merges
/// and inverse cancellations:
/// - Diagonal 1q gates (`Z, S, Sdg, T, Tdg, Rz`) commute past `CNOT` controls.
/// - `X` commutes past `CNOT` targets.
/// - `Z, S, Sdg` commute past `Rz`/`T`/`Tdg`.
/// - `X, Y` commute past `Rz(theta)` by negating `theta`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CommuteCliffordsPass;

impl Pass for CommuteCliffordsPass {
    fn name(&self) -> &'static str {
        "commute_cliffords"
    }

    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rz_before = circuit.rz_count();
        let gates_before = circuit.gates.len();

        let mut gates = circuit.gates.clone();
        for _iter in 0..8 {
            let prev_len = gates.len();
            let prev_rz = gates
                .iter()
                .filter(|g| matches!(g, Gate::Rz { .. }))
                .count();
            // 1. Push diagonal gates (Rz, T, Tdg, Z, S, Sdg) past CNOT controls toward the left
            //    and X/Y/Z/S/Sdg past Rz to expose merges.
            gates = commute_step(gates);
            let mut tmp = Circuit::new(circuit.num_qubits);
            tmp.qreg_name = circuit.qreg_name.clone();
            for g in gates {
                tmp.push_gate(g)?;
            }
            let (cleaned, _) = CancelInversesPass.run(&tmp)?;
            gates = cleaned.gates;
            let cur_rz = gates
                .iter()
                .filter(|g| matches!(g, Gate::Rz { .. }))
                .count();
            if gates.len() == prev_len && cur_rz == prev_rz {
                break;
            }
        }

        let mut out = Circuit::new(circuit.num_qubits);
        out.qreg_name = circuit.qreg_name.clone();
        for g in gates {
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

fn is_z_rotation_or_diag(g: Gate) -> bool {
    matches!(
        g,
        Gate::Rz { .. }
            | Gate::T { .. }
            | Gate::Tdg { .. }
            | Gate::Clifford1q {
                gate: Clifford1q::Z | Clifford1q::S | Clifford1q::Sdg,
                ..
            }
    )
}

fn qubit_of_1q(g: Gate) -> Option<usize> {
    match g {
        Gate::Clifford1q { target, .. }
        | Gate::T { target }
        | Gate::Tdg { target }
        | Gate::Rz { target, .. } => Some(target),
        Gate::Cnot { .. } => None,
    }
}

fn commute_step(mut gates: Vec<Gate>) -> Vec<Gate> {
    // Bubble Z-diagonal gates left past CNOT controls and disjoint gates until hitting
    // a matching Z-rotation or a non-commuting gate (H/X/Y/CNOT-target).
    let n = gates.len();
    for i in 1..n {
        let mut cur = i;
        while cur > 0 {
            let g_curr = gates[cur];
            let g_prev = gates[cur - 1];

            // Disjoint qubits always commute
            if gates_disjoint(g_prev, g_curr) {
                // Only swap if it moves a 1q Z-rotation/diagonal toward the left past a CNOT
                // or brings same-qubit gates adjacent (bounded bubble).
                if let (Some(q1), Some(q2)) = (qubit_of_1q(g_prev), qubit_of_1q(g_curr)) {
                    if q2 < q1 {
                        gates.swap(cur - 1, cur);
                        cur -= 1;
                        continue;
                    }
                    break;
                }
                if is_z_rotation_or_diag(g_curr) && matches!(g_prev, Gate::Cnot { .. }) {
                    gates.swap(cur - 1, cur);
                    cur -= 1;
                    continue;
                }
                break;
            }

            // Same-qubit or overlapping: check exact commutation rules
            match (g_prev, g_curr) {
                // Diagonal 1q gate commutes past CNOT control!
                (Gate::Cnot { control, .. }, g1)
                    if is_z_rotation_or_diag(g1) && qubit_of_1q(g1) == Some(control) =>
                {
                    gates.swap(cur - 1, cur);
                    cur -= 1;
                }
                // X on CNOT target commutes past CNOT!
                (
                    Gate::Cnot { target, .. },
                    Gate::Clifford1q {
                        gate: Clifford1q::X,
                        target: q,
                    },
                ) if q == target => {
                    gates.swap(cur - 1, cur);
                    cur -= 1;
                }
                // X/Y before Rz(theta) -> Rz(-theta) before X/Y (push X/Y right, Rz left!)
                (
                    Gate::Clifford1q {
                        gate: c1 @ (Clifford1q::X | Clifford1q::Y),
                        target: q1,
                    },
                    Gate::Rz { angle, target: q2 },
                ) if q1 == q2 => {
                    gates[cur - 1] = Gate::Rz {
                        angle: -angle,
                        target: q2,
                    };
                    gates[cur] = Gate::Clifford1q {
                        gate: c1,
                        target: q1,
                    };
                    cur -= 1;
                }
                // Z/S/Sdg before Rz(theta) -> Rz(theta) before Z/S/Sdg (push Z/S/Sdg right, Rz left)
                (
                    Gate::Clifford1q {
                        gate: c1 @ (Clifford1q::Z | Clifford1q::S | Clifford1q::Sdg),
                        target: q1,
                    },
                    g_rot @ (Gate::Rz { .. } | Gate::T { .. } | Gate::Tdg { .. }),
                ) if qubit_of_1q(g_rot) == Some(q1) => {
                    gates[cur - 1] = g_rot;
                    gates[cur] = Gate::Clifford1q {
                        gate: c1,
                        target: q1,
                    };
                    cur -= 1;
                }
                _ => break,
            }
        }
    }
    gates
}

fn gates_disjoint(a: Gate, b: Gate) -> bool {
    let (a0, a1) = match a {
        Gate::Clifford1q { target, .. }
        | Gate::T { target }
        | Gate::Tdg { target }
        | Gate::Rz { target, .. } => (target, target),
        Gate::Cnot { control, target } => (control, target),
    };
    let (b0, b1) = match b {
        Gate::Clifford1q { target, .. }
        | Gate::T { target }
        | Gate::Tdg { target }
        | Gate::Rz { target, .. } => (target, target),
        Gate::Cnot { control, target } => (control, target),
    };
    a0 != b0 && a0 != b1 && a1 != b0 && a1 != b1
}
