use qsynx_core::{verify_circuit, Circuit, Clifford1q, Gate};
use qsynx_synth::{exact_pi4_rz, RotSynthesizer, RsGridsynthSynthesizer};
use std::f64::consts::PI;

#[test]
fn test_exact_pi4_recognition() {
    for k in -16..=16 {
        let theta = (k as f64) * PI / 4.0;
        let gates = exact_pi4_rz(theta, 1e-12).expect("multiple of pi/4");
        let expected = Circuit::from_gates(1, vec![Gate::Rz { angle: theta, target: 0 }]).unwrap();
        let mut actual = Circuit::new(1);
        for g in gates {
            actual.push_gate(g.into_gate(0)).unwrap();
        }
        verify_circuit(&expected, &actual, 1e-12).unwrap();
    }
}

#[test]
fn test_rsgridsynth_fallback_verifier() {
    let synth = RsGridsynthSynthesizer;
    for eps in [1e-3, 1e-5, 1e-7] {
        for theta in [0.37, -1.2345, 2.71828, 0.001] {
            let gates = synth.synthesize_rz(theta, eps).unwrap();
            let expected =
                Circuit::from_gates(1, vec![Gate::Rz { angle: theta, target: 0 }]).unwrap();
            let mut actual = Circuit::new(1);
            for g in gates {
                actual.push_gate(g.into_gate(0)).unwrap();
            }
            verify_circuit(&expected, &actual, eps).unwrap();
        }
    }

    // Verify full 3-qubit circuit synthesis
    let mut circ = Circuit::new(3);
    circ.push_gate(Gate::Clifford1q { gate: Clifford1q::H, target: 0 }).unwrap();
    circ.push_gate(Gate::Rz { angle: 0.37, target: 0 }).unwrap();
    circ.push_gate(Gate::Cnot { control: 0, target: 1 }).unwrap();
    circ.push_gate(Gate::Rz { angle: -0.71, target: 1 }).unwrap();
    circ.push_gate(Gate::Cnot { control: 1, target: 2 }).unwrap();
    circ.push_gate(Gate::Rz { angle: 1.13, target: 2 }).unwrap();

    let eps = 1e-5;
    let eps_gate = eps / 3.0;
    let mut out = Circuit::new(3);
    for &g in &circ.gates {
        match g {
            Gate::Rz { angle, target } => {
                for cg in synth.synthesize_rz(angle, eps_gate).unwrap() {
                    out.push_gate(cg.into_gate(target)).unwrap();
                }
            }
            other => out.push_gate(other).unwrap(),
        }
    }
    verify_circuit(&circ, &out, eps).unwrap();
}
