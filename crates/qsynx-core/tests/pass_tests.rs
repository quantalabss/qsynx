use qsynx_core::{
    optimize_pre_synthesis, verify_circuit, CancelInversesPass, Circuit, Clifford1q,
    CommuteCliffordsPass, FusePhaseGadgetsPass, Gate, MergeSamePauliPass, Pass,
    TDepthSchedulerPass,
};
use std::f64::consts::PI;

fn check_all_passes_preserve_unitary(c: &Circuit) {
    let passes: [&dyn Pass; 5] = [
        &CancelInversesPass,
        &CommuteCliffordsPass,
        &FusePhaseGadgetsPass,
        &MergeSamePauliPass,
        &TDepthSchedulerPass,
    ];
    for p in passes {
        let (out, _rep) = p.run(c).unwrap();
        verify_circuit(c, &out, 1e-10)
            .unwrap_or_else(|e| panic!("pass {} broke unitary equivalence: {e}", p.name()));
    }
    let (opt, _reps) = optimize_pre_synthesis(c).unwrap();
    verify_circuit(c, &opt, 1e-10).expect("full pipeline must preserve unitary");
}

#[test]
fn test_cancel_inverses_and_clifford_table() {
    let c = Circuit::from_gates(
        2,
        vec![
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Rz {
                angle: 0.3,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::Z,
                target: 0,
            },
            Gate::Rz {
                angle: -0.3,
                target: 0,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
        ],
    )
    .unwrap();
    let (out, rep) = CancelInversesPass.run(&c).unwrap();
    verify_circuit(&c, &out, 1e-12).unwrap();
    assert_eq!(rep.rz_removed(), 2);
    assert_eq!(out.rz_count(), 0);
    // Only Z(0) should remain
    assert_eq!(
        out.gates,
        vec![Gate::Clifford1q {
            gate: Clifford1q::Z,
            target: 0
        }]
    );
}

#[test]
fn test_commute_cliffords_exposes_rotation_merges() {
    // Rz(0.5, 0); CX(0, 1); X(0); Rz(0.5, 0); X(0) -> X commutes past Rz flipping sign -> Rz(0.5) cancels Rz(-0.5)!
    let c = Circuit::from_gates(
        2,
        vec![
            Gate::Rz {
                angle: 0.5,
                target: 0,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Clifford1q {
                gate: Clifford1q::X,
                target: 0,
            },
            Gate::Rz {
                angle: 0.5,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::X,
                target: 0,
            },
        ],
    )
    .unwrap();
    check_all_passes_preserve_unitary(&c);
    let (out, _) = CommuteCliffordsPass.run(&c).unwrap();
    assert_eq!(out.rz_count(), 0);
}

#[test]
fn test_merge_same_pauli_phase_teleportation() {
    // Two identical ZZ gadgets separated by a commuting XX gadget and Cliffords!
    let c = Circuit::from_gates(
        2,
        vec![
            // ZZ(0.3)
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Rz {
                angle: 0.3,
                target: 1,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            // XX(0.7) - commutes with ZZ!
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 1,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Rz {
                angle: 0.7,
                target: 1,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 1,
            },
            // ZZ(-0.3) - teleports and cancels first ZZ(0.3)!
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Rz {
                angle: -0.3,
                target: 1,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
        ],
    )
    .unwrap();
    check_all_passes_preserve_unitary(&c);
    let (out, rep) = MergeSamePauliPass.run(&c).unwrap();
    verify_circuit(&c, &out, 1e-12).unwrap();
    assert_eq!(rep.rz_removed(), 2);
    assert_eq!(out.rz_count(), 1);
}

#[test]
fn test_fuse_phase_gadgets_on_cp_chain() {
    // QFT-like cp(a, 0, 1); cp(b, 0, 2); cp(c, 1, 2)
    let mut c = Circuit::new(3);
    for &(ctrl, tgt, ang) in &[(0, 1, 0.4), (0, 2, 0.2), (1, 2, 0.4)] {
        let h = 0.5 * ang;
        c.push_gate(Gate::Rz {
            angle: h,
            target: ctrl,
        })
        .unwrap();
        c.push_gate(Gate::Rz {
            angle: h,
            target: tgt,
        })
        .unwrap();
        c.push_gate(Gate::Cnot {
            control: ctrl,
            target: tgt,
        })
        .unwrap();
        c.push_gate(Gate::Rz {
            angle: -h,
            target: tgt,
        })
        .unwrap();
        c.push_gate(Gate::Cnot {
            control: ctrl,
            target: tgt,
        })
        .unwrap();
    }
    // 9 Rz gates initially -> inside CNOT-dihedral block, parities are Z0, Z1, Z2, Z0Z1, Z0Z2, Z1Z2 (6 unique!)
    assert_eq!(c.rz_count(), 9);
    check_all_passes_preserve_unitary(&c);
    let (out, rep) = FusePhaseGadgetsPass.run(&c).unwrap();
    verify_circuit(&c, &out, 1e-12).unwrap();
    assert!(
        rep.rz_removed() >= 3,
        "expected at least 3 Rz removed, got {}",
        rep.rz_removed()
    );
}

#[test]
fn test_t_gates_merge_across_pauli_frame() {
    // T(0); H(0); H(1); CX(0,1); H(0); H(1); T(0) -> H(0) X-axis? Wait:
    // T(0) is Z0. H(0) turns Z0 -> X0. CX(0,1) turns X0 -> X0 X1. H(0) H(1) turns X0 X1 -> Z0 Z1.
    // Wait: Z0 and Z0 Z1 commute! So two T(0) separated by a commuting gadget merge to S(0)!
    let c = Circuit::from_gates(
        2,
        vec![
            Gate::T { target: 0 },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Rz {
                angle: 0.77,
                target: 1,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::T { target: 0 },
        ],
    )
    .unwrap();
    check_all_passes_preserve_unitary(&c);
    let (out, _) = optimize_pre_synthesis(&c).unwrap();
    assert_eq!(out.stats().t_count, 0);
    assert_eq!(out.rz_count(), 1);
    let _ = PI;
}

#[test]
fn test_t_depth_scheduler_reduces_t_depth_via_commutation() {
    // q1 has 2 sequential T gates separated by H: T(1); H(1); T(1) -> t_layer[1] = 2.
    // Then CNOT(0, 1); T(0): naively CNOT raises t_layer[0] to 2, so T(0) is at layer 3 (T-depth 3)!
    // Commuting T(0) before CNOT(0, 1) puts T(0) in layer 1 in parallel with T(1) -> T-depth 2!
    let c = Circuit::from_gates(
        2,
        vec![
            Gate::T { target: 1 },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 1,
            },
            Gate::T { target: 1 },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::T { target: 0 },
        ],
    )
    .unwrap();
    assert_eq!(c.stats().t_depth, 3);
    let (sched, _) = TDepthSchedulerPass.run(&c).unwrap();
    verify_circuit(&c, &sched, 1e-12).unwrap();
    assert_eq!(sched.stats().t_depth, 2);
    assert_eq!(sched.num_qubits, 2);
}
