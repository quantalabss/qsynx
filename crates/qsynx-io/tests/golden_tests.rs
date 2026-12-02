use qsynx_core::{optimize_pre_synthesis, verify_circuit, Pass, TDepthSchedulerPass};
use qsynx_io::{emit_qasm3, parse_qasm};
use std::path::Path;

#[test]
fn test_golden_outputs() {
    let golden_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");

    // 1. Bell + T scheduling golden check
    let in1 = r#"
        OPENQASM 2.0;
        include "qelib1.inc";
        qreg q[2];
        h q[0];
        rz(pi/4) q[0];
        cx q[0], q[1];
        tdg q[1];
        t q[0];
    "#;
    let c1 = parse_qasm(in1).unwrap();
    let (opt1, _) = optimize_pre_synthesis(&c1).unwrap();
    let (sched1, _) = TDepthSchedulerPass.run(&opt1).unwrap();
    let got1 = emit_qasm3(&sched1);
    verify_circuit(&c1, &sched1, 1e-12).unwrap();
    let exp1 = std::fs::read_to_string(golden_dir.join("bell_t.qasm")).unwrap();
    assert_eq!(got1.trim(), exp1.trim());

    // 2. cp(pi/2) + rz(-pi/2) cancellation golden check
    let in2 = r#"
        OPENQASM 3.0;
        include "stdgates.inc";
        qubit[2] q;
        cp(pi/2) q[0], q[1];
        rz(pi/4) q[0];
        rz(-pi/4) q[1];
    "#;
    let c2 = parse_qasm(in2).unwrap();
    let (opt2, _) = optimize_pre_synthesis(&c2).unwrap();
    let (sched2, _) = TDepthSchedulerPass.run(&opt2).unwrap();
    let got2 = emit_qasm3(&sched2);
    verify_circuit(&c2, &sched2, 1e-12).unwrap();
    let exp2 = std::fs::read_to_string(golden_dir.join("cp_cancel.qasm")).unwrap();
    assert_eq!(got2.trim(), exp2.trim());
}
