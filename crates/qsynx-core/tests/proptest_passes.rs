use proptest::prelude::*;
use qsynx_core::{
    optimize_pre_synthesis, verify_circuit, CancelInversesPass, Circuit, Clifford1q,
    CommuteCliffordsPass, FusePhaseGadgetsPass, Gate, MergeSamePauliPass, Pass,
    TDepthSchedulerPass,
};
use std::f64::consts::PI;

fn arb_clifford1q() -> impl Strategy<Value = Clifford1q> {
    prop_oneof![
        Just(Clifford1q::X),
        Just(Clifford1q::Y),
        Just(Clifford1q::Z),
        Just(Clifford1q::H),
        Just(Clifford1q::S),
        Just(Clifford1q::Sdg),
    ]
}

fn arb_circuit(max_qubits: usize, max_gates: usize) -> impl Strategy<Value = Circuit> {
    (1usize..=max_qubits).prop_flat_map(move |nq| {
        let gate_strat = if nq == 1 {
            prop_oneof![
                arb_clifford1q().prop_map(|g| Gate::Clifford1q { gate: g, target: 0 }),
                Just(Gate::T { target: 0 }),
                Just(Gate::Tdg { target: 0 }),
                (-PI..PI).prop_map(|a| Gate::Rz {
                    angle: a,
                    target: 0
                }),
            ]
            .boxed()
        } else {
            prop_oneof![
                (arb_clifford1q(), 0..nq)
                    .prop_map(|(g, t)| Gate::Clifford1q { gate: g, target: t }),
                (0..nq).prop_map(|t| Gate::T { target: t }),
                (0..nq).prop_map(|t| Gate::Tdg { target: t }),
                (-PI..PI, 0..nq).prop_map(|(a, t)| Gate::Rz {
                    angle: a,
                    target: t
                }),
                (0..nq, 0..nq)
                    .prop_filter("distinct qubits", |(c, t)| c != t)
                    .prop_map(|(c, t)| Gate::Cnot {
                        control: c,
                        target: t
                    }),
            ]
            .boxed()
        };
        prop::collection::vec(gate_strat, 0..=max_gates)
            .prop_map(move |gates| Circuit::from_gates(nq, gates).unwrap())
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn prop_all_passes_preserve_unitary(c in arb_circuit(4, 24)) {
        let passes: [&dyn Pass; 5] = [
            &CancelInversesPass,
            &CommuteCliffordsPass,
            &FusePhaseGadgetsPass,
            &MergeSamePauliPass,
            &TDepthSchedulerPass,
        ];
        for p in passes {
            let (out, _) = p.run(&c).unwrap();
            verify_circuit(&c, &out, 1e-10).unwrap();
        }
        let (opt, _) = optimize_pre_synthesis(&c).unwrap();
        verify_circuit(&c, &opt, 1e-10).unwrap();
    }
}
