use qsynx_core::{verify_circuit, Circuit, Clifford1q, Gate, QsynxError};
use qsynx_io::{emit_qasm2, emit_qasm3, parse_qasm};
use std::path::Path;

#[test]
fn test_parse_qasm2_and_qasm3_roundtrip() {
    let q2 = r#"
        OPENQASM 2.0;
        include "qelib1.inc";
        qreg q[3];
        creg c[3];
        // line comment
        h q[0];
        /* block
           comment */
        rx(pi/4) q[1];
        ry(-2*pi/3) q[2];
        u3(0.3, 0.5, -0.7) q[0];
        cx q[0], q[1];
        cz q[1], q[2];
        swap q[0], q[2];
        cp(1.5e-3) q[0], q[1];
        rxx(0.2) q[0], q[1];
        ryy(0.3) q[1], q[2];
        rzz(-0.4) q[0], q[2];
        ccx q[0], q[1], q[2];
        measure q -> c;
    "#;

    let c2 = parse_qasm(q2).unwrap();
    assert_eq!(c2.num_qubits, 3);
    assert_eq!(c2.measures.len(), 3);
    let emitted3 = emit_qasm3(&c2);
    assert!(emitted3.contains("measure q[0]"));
    let c3 = parse_qasm(&emitted3).unwrap();
    verify_circuit(&c2, &c3, 1e-12).unwrap();

    let emitted2 = emit_qasm2(&c3);
    let c2_rt = parse_qasm(&emitted2).unwrap();
    verify_circuit(&c2, &c2_rt, 1e-12).unwrap();
}

#[test]
fn test_barrier_is_rejected_not_silently_dropped() {
    let q2 =
        "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[2];\nh q[0];\nbarrier q;\ncx q[0], q[1];\n";
    let err = parse_qasm(q2).unwrap_err();
    assert!(matches!(err, QsynxError::UnsupportedFeature { .. }));
}

#[test]
fn test_parse_qasm3_single_qubits_and_custom_gates() {
    let q3 = r#"
        OPENQASM 3.0;
        include "stdgates.inc";
        qubit a;
        qubit b;
        bit[2] m;
        gate my_bell x, y {
            h x;
            cx x, y;
        }
        my_bell a, b;
        rz(sin(pi/6) * pi) a;
        sx b;
        sxdg b;
        m[0] = measure a;
        m[1] = measure b;
    "#;
    let c = parse_qasm(q3).unwrap();
    assert_eq!(c.num_qubits, 2);

    // Compare against explicit bell + rz(pi/2) -> s
    let mut expected = Circuit::from_gates(
        2,
        vec![
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::Rz {
                angle: std::f64::consts::FRAC_PI_2,
                target: 0,
            },
        ],
    )
    .unwrap();
    expected.cregs = vec![("m".to_string(), 2)];
    expected.measures = vec![(0, "m".to_string(), 0), (1, "m".to_string(), 1)];
    verify_circuit(&c, &expected, 1e-12).unwrap();
}

#[test]
fn test_parse_all_bench_circuits() {
    let bench_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("bench/circuits");
    let entries = std::fs::read_dir(&bench_dir).unwrap();
    let mut count = 0;
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "qasm") {
            let src = std::fs::read_to_string(&path).unwrap();
            let c = parse_qasm(&src).unwrap_or_else(|e| panic!("failed to parse {path:?}: {e}"));
            let rt = parse_qasm(&emit_qasm3(&c)).unwrap();
            assert_eq!(c.num_qubits, rt.num_qubits);
            if c.num_qubits <= 10 {
                verify_circuit(&c, &rt, 1e-12).unwrap();
            }
            count += 1;
        }
    }
    assert_eq!(count, 15, "expected all 15 Phase 0 circuits");
}

#[test]
fn test_bad_qasm_inputs_never_panic() {
    let bad_inputs = [
        "OPENQASM 9.0; qreg q[1];",
        "qreg q[2]; h q[2];",
        "qreg q[2]; cx q[0], q[0];",
        "qreg q[1]; rz(1/0) q[0];",
        "qreg q[1]; rz(sqrt(-1)) q[0];",
        "qreg q[1]; /* unterminated",
        "include \"unterminated;",
        "qreg q[1]; foobar q[0];",
        "qreg q[1]; creg c[1]; measure q[0] -> c[0]; h q[0];",
        "qreg q[1]; reset q[0];",
        "qreg q[1]; if(c==1) h q[0];",
        "gate rec a { rec a; } qreg q[1]; rec q[0];",
        ";;; ??? !!!",
    ];
    for bad in bad_inputs {
        let res = parse_qasm(bad);
        assert!(res.is_err(), "expected error for bad input: {bad}");
        let _: QsynxError = res.unwrap_err();
    }
}
