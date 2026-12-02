use crate::error::QsynxError;
use crate::ir::{normalize_angle, Circuit, Clifford1q, Gate};
use crate::pass::{Pass, PassReport};
use crate::passes::cancel_inverses::{simplify_rz_angle, CancelInversesPass};
use crate::tableau::Pauli1q;
use std::f64::consts::PI;

/// Signed n-qubit Pauli operator in the Heisenberg frame.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FramePauli {
    sign_neg: bool,
    ops: Vec<Pauli1q>,
}

impl FramePauli {
    fn single(num_qubits: usize, q: usize, p: Pauli1q) -> Self {
        let mut ops = vec![Pauli1q::I; num_qubits];
        ops[q] = p;
        Self {
            sign_neg: false,
            ops,
        }
    }

    fn commutes_with(&self, other: &Self) -> bool {
        let mut anti = 0usize;
        for (&a, &b) in self.ops.iter().zip(other.ops.iter()) {
            if a != Pauli1q::I && b != Pauli1q::I && a != b {
                anti += 1;
            }
        }
        anti.is_multiple_of(2)
    }

    fn same_axis_relation(&self, other: &Self) -> Option<bool> {
        if self.ops == other.ops {
            Some(self.sign_neg != other.sign_neg)
        } else {
            None
        }
    }

    /// Multiplies two commuting `FramePauli` operators (`self * other`).
    fn mul_commuting(&self, other: &Self) -> Self {
        mul_with_i_power(self, other, 0)
    }

    /// Multiplies two anti-commuting `FramePauli` operators by `i` (`+1`) or `-i` (`-1`).
    fn mul_anticommuting_by_i(&self, other: &Self, i_sign: i8) -> Self {
        debug_assert!(i_sign == 1 || i_sign == -1);
        mul_with_i_power(self, other, i_sign)
    }
}

fn mul_1q(a: Pauli1q, b: Pauli1q) -> (u8, Pauli1q) {
    // Returns (i_power mod 4, Pauli1q) for a * b = i^{power} * out
    match (a, b) {
        (Pauli1q::I, x) | (x, Pauli1q::I) => (0, x),
        (Pauli1q::X, Pauli1q::X) | (Pauli1q::Y, Pauli1q::Y) | (Pauli1q::Z, Pauli1q::Z) => {
            (0, Pauli1q::I)
        }
        (Pauli1q::X, Pauli1q::Y) => (1, Pauli1q::Z),
        (Pauli1q::Y, Pauli1q::X) => (3, Pauli1q::Z),
        (Pauli1q::Y, Pauli1q::Z) => (1, Pauli1q::X),
        (Pauli1q::Z, Pauli1q::Y) => (3, Pauli1q::X),
        (Pauli1q::Z, Pauli1q::X) => (1, Pauli1q::Y),
        (Pauli1q::X, Pauli1q::Z) => (3, Pauli1q::Y),
    }
}

fn mul_with_i_power(a: &FramePauli, b: &FramePauli, extra_i_sign: i8) -> FramePauli {
    let mut pow: u32 = match extra_i_sign {
        0 => 0,
        1 => 1,
        -1 => 3,
        _ => unreachable!(),
    };
    if a.sign_neg {
        pow += 2;
    }
    if b.sign_neg {
        pow += 2;
    }
    let mut ops = Vec::with_capacity(a.ops.len());
    for (&pa, &pb) in a.ops.iter().zip(b.ops.iter()) {
        let (p, po) = mul_1q(pa, pb);
        pow += u32::from(p);
        ops.push(po);
    }
    debug_assert_eq!(pow % 2, 0, "result must be Hermitian (+/- 1 phase)");
    FramePauli {
        sign_neg: (pow % 4) == 2,
        ops,
    }
}

/// Tracks the inverse Clifford frame `Phi_L(P) = L^\dagger P L` as gates `G` accumulate on the left (`L_new = G * L`).
struct InverseCliffordFrame {
    x_img: Vec<FramePauli>,
    z_img: Vec<FramePauli>,
}

impl InverseCliffordFrame {
    fn identity(num_qubits: usize) -> Self {
        let x_img = (0..num_qubits)
            .map(|q| FramePauli::single(num_qubits, q, Pauli1q::X))
            .collect();
        let z_img = (0..num_qubits)
            .map(|q| FramePauli::single(num_qubits, q, Pauli1q::Z))
            .collect();
        Self { x_img, z_img }
    }

    fn update(&mut self, gate: Gate) {
        match gate {
            Gate::Clifford1q {
                gate: g1,
                target: q,
            } => match g1 {
                Clifford1q::X => self.z_img[q].sign_neg ^= true,
                Clifford1q::Y => {
                    self.x_img[q].sign_neg ^= true;
                    self.z_img[q].sign_neg ^= true;
                }
                Clifford1q::Z => self.x_img[q].sign_neg ^= true,
                Clifford1q::H => std::mem::swap(&mut self.x_img[q], &mut self.z_img[q]),
                Clifford1q::S => {
                    // S^\dagger X S = -Y = -i X Z
                    self.x_img[q] = self.x_img[q].mul_anticommuting_by_i(&self.z_img[q], -1);
                }
                Clifford1q::Sdg => {
                    // S X S^\dagger = +Y = +i X Z
                    self.x_img[q] = self.x_img[q].mul_anticommuting_by_i(&self.z_img[q], 1);
                }
            },
            Gate::Cnot {
                control: c,
                target: t,
            } => {
                // CNOT(c, t)^\dagger = CNOT(c, t):
                // X_c -> X_c X_t; Z_t -> Z_c Z_t
                self.x_img[c] = self.x_img[c].mul_commuting(&self.x_img[t]);
                self.z_img[t] = self.z_img[c].mul_commuting(&self.z_img[t]);
            }
            Gate::T { .. } | Gate::Tdg { .. } | Gate::Rz { .. } => {}
        }
    }
}

/// Phase-teleportation pass (Kissinger & van de Wetering style at the IR level):
/// tracks each rotation's Heisenberg Pauli operator `L^\dagger Z_q L` across the entire
/// circuit without altering the CNOT/Clifford skeleton, and merges rotations with
/// identical Pauli support whenever all intervening active rotations commute.
#[derive(Debug, Default, Clone, Copy)]
pub struct MergeSamePauliPass;

struct RotEntry {
    gate_idx: usize,
    target: usize,
    angle: f64,
    pauli: FramePauli,
    active: bool,
}

impl Pass for MergeSamePauliPass {
    fn name(&self) -> &'static str {
        "merge_same_pauli"
    }

    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rz_before = circuit.rz_count();
        let gates_before = circuit.gates.len();

        let mut frame = InverseCliffordFrame::identity(circuit.num_qubits);
        let mut rots: Vec<RotEntry> = Vec::new();

        for (idx, &gate) in circuit.gates.iter().enumerate() {
            match gate {
                Gate::Clifford1q { .. } | Gate::Cnot { .. } => {
                    frame.update(gate);
                }
                Gate::Rz { angle, target } => {
                    rots.push(RotEntry {
                        gate_idx: idx,
                        target,
                        angle: normalize_angle(angle),
                        pauli: frame.z_img[target].clone(),
                        active: true,
                    });
                }
                Gate::T { target } => {
                    rots.push(RotEntry {
                        gate_idx: idx,
                        target,
                        angle: PI / 4.0,
                        pauli: frame.z_img[target].clone(),
                        active: true,
                    });
                }
                Gate::Tdg { target } => {
                    rots.push(RotEntry {
                        gate_idx: idx,
                        target,
                        angle: -PI / 4.0,
                        pauli: frame.z_img[target].clone(),
                        active: true,
                    });
                }
            }
        }

        // Greedy forward teleportation: for each active rotation i, find the earliest active j > i
        // with P_i = +- P_j such that P_i commutes with all active m in (i, j), and teleport i -> j.
        // Run to fixed point in case zeroing rotations unblocks further merges.
        loop {
            let mut changed = false;
            for i in 0..rots.len() {
                if !rots[i].active {
                    continue;
                }
                let mut found: Option<(usize, bool)> = None;
                for j in (i + 1)..rots.len() {
                    if !rots[j].active {
                        continue;
                    }
                    if let Some(sign_flip) = rots[i].pauli.same_axis_relation(&rots[j].pauli) {
                        found = Some((j, sign_flip));
                        break;
                    }
                    if !rots[i].pauli.commutes_with(&rots[j].pauli) {
                        break;
                    }
                }
                if let Some((j, sign_flip)) = found {
                    let delta = if sign_flip {
                        -rots[i].angle
                    } else {
                        rots[i].angle
                    };
                    let new_angle = normalize_angle(rots[j].angle + delta);
                    rots[i].angle = 0.0;
                    rots[i].active = false;
                    rots[j].angle = new_angle;
                    if simplify_rz_angle(new_angle, 1e-12).is_ok() {
                        // Became Identity or Clifford! Mark inactive so further rotations can pass it!
                        rots[j].active = false;
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        // Rebuild circuit with updated rotation angles
        let mut new_gates = circuit.gates.clone();
        let mut remove_flags = vec![false; new_gates.len()];
        for r in &rots {
            if r.angle.abs() <= 1e-12 {
                remove_flags[r.gate_idx] = true;
            } else if let Ok(maybe_cliff) = simplify_rz_angle(r.angle, 1e-12) {
                if let Some(cg) = maybe_cliff {
                    new_gates[r.gate_idx] = Gate::Clifford1q {
                        gate: cg,
                        target: r.target,
                    };
                } else {
                    remove_flags[r.gate_idx] = true;
                }
            } else if (r.angle - PI / 4.0).abs() < 1e-12 {
                new_gates[r.gate_idx] = Gate::T { target: r.target };
            } else if (r.angle + PI / 4.0).abs() < 1e-12 {
                new_gates[r.gate_idx] = Gate::Tdg { target: r.target };
            } else {
                new_gates[r.gate_idx] = Gate::Rz {
                    angle: r.angle,
                    target: r.target,
                };
            }
        }

        let mut tmp = Circuit::new(circuit.num_qubits);
        tmp.qreg_name = circuit.qreg_name.clone();
        for (g, rem) in new_gates.into_iter().zip(remove_flags) {
            if !rem {
                tmp.push_gate(g)?;
            }
        }

        // Collapse any newly exposed CNOT/Clifford cancellations after zeroed rotations!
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
