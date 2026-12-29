use crate::error::QsynxError;
use crate::ir::{Circuit, Clifford1q, Gate};
use crate::pass::{Pass, PassReport};
use crate::tableau::{CliffordTableau, Pauli1q};

/// Rewrites 2-qubit `{Clifford1q, Cnot, Rz}` blocks implementing an `XX + YY + ZZ`
/// interaction (`Rxx(tx) · Ryy(ty) · Rzz(tz)` up to a product 1q Clifford) into
/// the exact 3-CNOT canonical form of Vatan & Williams (2004), Fig. 4, using only
/// 1-qubit Cliffords and the original unmerged rotation angles (`tz`, `-tx`, `ty`).
#[derive(Debug, Default, Clone, Copy)]
pub struct Heisenberg3CnotPass;

impl Pass for Heisenberg3CnotPass {
    fn name(&self) -> &'static str {
        "heisenberg_3cnot"
    }

    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rz_before = circuit.rz_count();
        let gates_before = circuit.gates.len();

        let n = circuit.num_qubits;
        let mut used = vec![false; circuit.gates.len()];
        let mut out_gates: Vec<Gate> = Vec::with_capacity(circuit.gates.len());

        for i in 0..circuit.gates.len() {
            if used[i] {
                continue;
            }
            if let Gate::Cnot { control, target } = circuit.gates[i] {
                let (a, b) = if control < target {
                    (control, target)
                } else {
                    (target, control)
                };
                if let Some((block_indices, replacement)) =
                    try_extract_and_rewrite(n, &circuit.gates, &used, i, a, b)
                {
                    for idx in block_indices {
                        used[idx] = true;
                    }
                    out_gates.extend(replacement);
                    continue;
                }
            }
            used[i] = true;
            out_gates.push(circuit.gates[i]);
        }

        let mut out = Circuit::empty_like(circuit);
        for g in out_gates {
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

fn gate_qubits(g: Gate) -> (usize, Option<usize>) {
    match g {
        Gate::Clifford1q { target, .. }
        | Gate::T { target }
        | Gate::Tdg { target }
        | Gate::Rz { target, .. } => (target, None),
        Gate::Cnot { control, target } => (control, Some(target)),
    }
}

fn on_pair_only(g: Gate, a: usize, b: usize) -> bool {
    match gate_qubits(g) {
        (q, None) => q == a || q == b,
        (q1, Some(q2)) => (q1 == a && q2 == b) || (q1 == b && q2 == a),
    }
}

fn touches_pair(g: Gate, a: usize, b: usize) -> bool {
    match gate_qubits(g) {
        (q, None) => q == a || q == b,
        (q1, Some(q2)) => q1 == a || q1 == b || q2 == a || q2 == b,
    }
}

/// Collects a maximal 2-qubit `{Clifford1q, Cnot, Rz}` block on `{a, b}` starting at `start_idx`
/// (commuting past gates on disjoint qubits), and rewrites it to 3 CNOTs if it implements
/// `C_prod · Rxx(tx) · Ryy(ty) · Rzz(tz)` with `>= 4` CNOTs.
fn try_extract_and_rewrite(
    _num_qubits: usize,
    gates: &[Gate],
    used: &[bool],
    start_idx: usize,
    a: usize,
    b: usize,
) -> Option<(Vec<usize>, Vec<Gate>)> {
    let mut indices = Vec::new();
    let mut block = Vec::new();
    let mut cnot_count = 0usize;
    let mut rz_count = 0usize;

    // Also pull any immediately preceding 1q Cliffords on {a, b} that were already emitted?
    // Not necessary for standard Rxx/Ryy/Rzz blocks, as we start at the first Cnot or 1q gate;
    // we collect forward from `start_idx` until a gate touches {a, b} and a 3rd qubit (or T/Tdg).
    for (j, &g) in gates.iter().enumerate().skip(start_idx) {
        if used[j] {
            continue;
        }
        if on_pair_only(g, a, b) {
            if matches!(g, Gate::T { .. } | Gate::Tdg { .. }) {
                break;
            }
            if matches!(g, Gate::Cnot { .. }) {
                cnot_count += 1;
            } else if matches!(g, Gate::Rz { .. }) {
                rz_count += 1;
            }
            indices.push(j);
            block.push(g);
            // Stop once we have 3 Rz gates and a balanced closing Cnot (e.g. 6 CNOTs)
            // or keep collecting while still on {a, b} up to 3 Rz gates; if a 4th Rz appears, abort.
            if rz_count > 3 {
                return None;
            }
        } else if touches_pair(g, a, b) {
            // Entangles a or b with a 3rd qubit: cannot commute past.
            break;
        }
    }

    if cnot_count < 4 || rz_count != 3 {
        return None;
    }

    // Map {a, b} -> {0, 1} and build 2-qubit Clifford tableau of `block` (ignoring Rz gates)
    // plus compute Heisenberg Pauli of each Rz gate: C_prefix^\dagger Z_q C_prefix.
    let remap = |g: Gate| -> Gate {
        let m = |q: usize| if q == a { 0 } else { 1 };
        match g {
            Gate::Clifford1q { gate, target } => Gate::Clifford1q {
                gate,
                target: m(target),
            },
            Gate::Cnot { control, target } => Gate::Cnot {
                control: m(control),
                target: m(target),
            },
            Gate::Rz { angle, target } => Gate::Rz {
                angle,
                target: m(target),
            },
            Gate::T { target } => Gate::T { target: m(target) },
            Gate::Tdg { target } => Gate::Tdg { target: m(target) },
        }
    };

    let local_block: Vec<Gate> = block.iter().copied().map(remap).collect();
    let mut tab = CliffordTableau::identity(2);
    let mut rz_paulis: Vec<(bool, Pauli1q, Pauli1q, f64)> = Vec::with_capacity(3);

    for (idx, &g) in local_block.iter().enumerate() {
        if let Gate::Rz { angle, target } = g {
            // Conjugate Z_{target} backwards through `local_block[..idx]` Cliffords
            let mut neg = false;
            let mut p0 = if target == 0 { Pauli1q::Z } else { Pauli1q::I };
            let mut p1 = if target == 1 { Pauli1q::Z } else { Pauli1q::I };
            for &prev in local_block[..idx].iter().rev() {
                match prev {
                    Gate::Clifford1q { gate, target: t } => {
                        let inv = gate.inverse();
                        if t == 0 {
                            let (f, np) = p0.conj_1q(inv);
                            neg ^= f;
                            p0 = np;
                        } else {
                            let (f, np) = p1.conj_1q(inv);
                            neg ^= f;
                            p1 = np;
                        }
                    }
                    Gate::Cnot { control, target: t } => {
                        let (f, nc, nt) = if control == 0 && t == 1 {
                            Pauli1q::conj_cnot(p0, p1)
                        } else {
                            let (f, nc, nt) = Pauli1q::conj_cnot(p1, p0);
                            (f, nt, nc)
                        };
                        neg ^= f;
                        p0 = nc;
                        p1 = nt;
                    }
                    Gate::Rz { .. } => {}
                    Gate::T { .. } | Gate::Tdg { .. } => return None,
                }
            }
            rz_paulis.push((neg, p0, p1, angle));
        } else {
            tab.apply_gate(g).ok()?;
        }
    }

    // Check that total Clifford `tab` is a 1-qubit product Clifford (no entanglement between 0 and 1).
    // Images: 0 -> X_0, 1 -> X_1, 2 -> Z_0, 3 -> Z_1.
    if tab.images[0].ops[1] != Pauli1q::I
        || tab.images[2].ops[1] != Pauli1q::I
        || tab.images[1].ops[0] != Pauli1q::I
        || tab.images[3].ops[0] != Pauli1q::I
    {
        return None;
    }

    // Check that the 3 Rz Paulis are a permutation of {XX, YY, ZZ}.
    let mut tx: Option<f64> = None;
    let mut ty: Option<f64> = None;
    let mut tz: Option<f64> = None;
    for (neg, p0, p1, angle) in rz_paulis {
        let signed = if neg { -angle } else { angle };
        match (p0, p1) {
            (Pauli1q::X, Pauli1q::X) if tx.is_none() => tx = Some(signed),
            (Pauli1q::Y, Pauli1q::Y) if ty.is_none() => ty = Some(signed),
            (Pauli1q::Z, Pauli1q::Z) if tz.is_none() => tz = Some(signed),
            _ => return None,
        }
    }
    let (tx, ty, tz) = (tx?, ty?, tz?);

    // Emit exact Vatan & Williams (2004) Fig. 4 3-CNOT circuit for Rxx(tx) Ryy(ty) Rzz(tz) on (a, b):
    //   Sdg(b)
    //   CX(b, a)
    //   Rz(tz - pi/2, a) = Sdg(a), Rz(tz, a)
    //   Ry(pi/2 - tx, b) = Sdg(b), H(b), Rz(-tx, b), S(b), H(b), S(b)
    //   CX(a, b)
    //   Ry(ty - pi/2, b) = Sdg(b), H(b), Rz(ty, b), Sdg(b), H(b), S(b)
    //   CX(b, a)
    //   S(a)
    let mut out = vec![
        Gate::Clifford1q {
            gate: Clifford1q::Sdg,
            target: b,
        },
        Gate::Cnot {
            control: b,
            target: a,
        },
        Gate::Clifford1q {
            gate: Clifford1q::Sdg,
            target: a,
        },
        Gate::Rz {
            angle: tz,
            target: a,
        },
        Gate::Clifford1q {
            gate: Clifford1q::Sdg,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: b,
        },
        Gate::Rz {
            angle: -tx,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::S,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::S,
            target: b,
        },
        Gate::Cnot {
            control: a,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::Sdg,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: b,
        },
        Gate::Rz {
            angle: ty,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::Sdg,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: b,
        },
        Gate::Clifford1q {
            gate: Clifford1q::S,
            target: b,
        },
        Gate::Cnot {
            control: b,
            target: a,
        },
        Gate::Clifford1q {
            gate: Clifford1q::S,
            target: a,
        },
    ];

    // Append residual 1q product Cliffords C_a and C_b
    out.extend(synth_clifford_1q(
        (tab.images[0].sign_neg, tab.images[0].ops[0]),
        (tab.images[2].sign_neg, tab.images[2].ops[0]),
        a,
    ));
    out.extend(synth_clifford_1q(
        (tab.images[1].sign_neg, tab.images[1].ops[1]),
        (tab.images[3].sign_neg, tab.images[3].ops[1]),
        b,
    ));

    Some((indices, out))
}

fn synth_clifford_1q(
    mut x_img: (bool, Pauli1q),
    mut z_img: (bool, Pauli1q),
    target: usize,
) -> Vec<Gate> {
    let mut seq = Vec::new();
    let apply = |g: Clifford1q,
                 x: &mut (bool, Pauli1q),
                 z: &mut (bool, Pauli1q),
                 s: &mut Vec<Clifford1q>| {
        let (fx, nx) = x.1.conj_1q(g);
        x.0 ^= fx;
        x.1 = nx;
        let (fz, nz) = z.1.conj_1q(g);
        z.0 ^= fz;
        z.1 = nz;
        s.push(g);
    };

    match z_img.1 {
        Pauli1q::Z => {}
        Pauli1q::X => apply(Clifford1q::H, &mut x_img, &mut z_img, &mut seq),
        Pauli1q::Y => {
            apply(Clifford1q::Sdg, &mut x_img, &mut z_img, &mut seq);
            apply(Clifford1q::H, &mut x_img, &mut z_img, &mut seq);
        }
        Pauli1q::I => {}
    }

    if x_img.1 == Pauli1q::Y {
        apply(Clifford1q::Sdg, &mut x_img, &mut z_img, &mut seq);
    }

    match (x_img.0, z_img.0) {
        (false, false) => {}
        (false, true) => apply(Clifford1q::X, &mut x_img, &mut z_img, &mut seq),
        (true, false) => apply(Clifford1q::Z, &mut x_img, &mut z_img, &mut seq),
        (true, true) => apply(Clifford1q::Y, &mut x_img, &mut z_img, &mut seq),
    }

    seq.into_iter()
        .rev()
        .map(|g| Gate::Clifford1q {
            gate: g.inverse(),
            target,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify::verify_circuit;

    fn cnot_count(c: &Circuit) -> usize {
        c.gates
            .iter()
            .filter(|g| matches!(g, Gate::Cnot { .. }))
            .count()
    }

    fn push_rxx(c: &mut Circuit, a: usize, b: usize, theta: f64) -> Result<(), QsynxError> {
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: a,
        })?;
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: b,
        })?;
        c.push_gate(Gate::Cnot {
            control: a,
            target: b,
        })?;
        c.push_gate(Gate::Rz {
            angle: theta,
            target: b,
        })?;
        c.push_gate(Gate::Cnot {
            control: a,
            target: b,
        })?;
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: a,
        })?;
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: b,
        })?;
        Ok(())
    }

    fn push_ryy(c: &mut Circuit, a: usize, b: usize, theta: f64) -> Result<(), QsynxError> {
        for &q in &[a, b] {
            c.push_gate(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            })?;
            c.push_gate(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: q,
            })?;
            c.push_gate(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            })?;
        }
        c.push_gate(Gate::Cnot {
            control: a,
            target: b,
        })?;
        c.push_gate(Gate::Rz {
            angle: theta,
            target: b,
        })?;
        c.push_gate(Gate::Cnot {
            control: a,
            target: b,
        })?;
        for &q in &[a, b] {
            c.push_gate(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            })?;
            c.push_gate(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: q,
            })?;
            c.push_gate(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            })?;
        }
        Ok(())
    }

    fn push_rzz(c: &mut Circuit, a: usize, b: usize, theta: f64) -> Result<(), QsynxError> {
        c.push_gate(Gate::Cnot {
            control: a,
            target: b,
        })?;
        c.push_gate(Gate::Rz {
            angle: theta,
            target: b,
        })?;
        c.push_gate(Gate::Cnot {
            control: a,
            target: b,
        })?;
        Ok(())
    }

    #[test]
    fn rewrites_xx_yy_zz_to_3_cnots_exactly() -> Result<(), QsynxError> {
        let mut c = Circuit::new(2);
        push_rxx(&mut c, 0, 1, 0.4)?;
        push_ryy(&mut c, 0, 1, 0.37)?;
        push_rzz(&mut c, 0, 1, 0.24)?;

        let (opt, _) = Heisenberg3CnotPass.run(&c)?;
        assert_eq!(cnot_count(&opt), 3);
        assert_eq!(opt.rz_count(), 3);

        let v = verify_circuit(&c, &opt, 1e-12)?;
        assert!(v.equivalent);
        assert!(v.unitary_error.unwrap_or(1.0) < 1e-12);
        Ok(())
    }

    #[test]
    fn rewrites_permuted_zz_xx_yy_with_residual_clifford() -> Result<(), QsynxError> {
        let mut c = Circuit::new(2);
        push_rzz(&mut c, 1, 0, -0.31)?;
        push_rxx(&mut c, 0, 1, 0.52)?;
        push_ryy(&mut c, 1, 0, 0.19)?;
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: 0,
        })?;
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::S,
            target: 1,
        })?;

        let (opt, _) = Heisenberg3CnotPass.run(&c)?;
        assert_eq!(cnot_count(&opt), 3);
        let v = verify_circuit(&c, &opt, 1e-12)?;
        assert!(v.equivalent);
        assert!(v.unitary_error.unwrap_or(1.0) < 1e-12);
        Ok(())
    }
}
