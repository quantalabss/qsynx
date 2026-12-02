use proptest::prelude::*;
use qsynx_core::{verify_circuit, Circuit, Clifford1q, Gate};
use qsynx_synth::{compile_circuit, SynthConfig};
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

fn arb_circuit_for_compile() -> impl Strategy<Value = (Circuit, f64)> {
    let circ = (1usize..=4).prop_flat_map(|nq| {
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
        prop::collection::vec(gate_strat, 1..=14)
            .prop_map(move |gates| Circuit::from_gates(nq, gates).unwrap())
    });
    let eps = prop_oneof![Just(1e-2), Just(1e-3), Just(1e-4)];
    (circ, eps)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn prop_compiled_circuit_equivalent_within_eps((c, eps) in arb_circuit_for_compile()) {
        let (compiled, report) = compile_circuit(&c, eps, SynthConfig::default()).unwrap();
        prop_assert!(compiled.is_clifford_t());
        prop_assert_eq!(report.logical_qubits, c.num_qubits);
        prop_assert!(report.t_depth <= report.t_depth_before_schedule);
        verify_circuit(&c, &compiled, eps).unwrap();
    }
}
