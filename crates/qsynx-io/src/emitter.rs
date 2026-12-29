use qsynx_core::{Circuit, Gate};
use std::fmt::Write;

/// Emits a `Circuit` as OpenQASM 3.0.
#[must_use]
pub fn emit_qasm3(circuit: &Circuit) -> String {
    let mut out = String::with_capacity(circuit.gates.len() * 20 + 64);
    out.push_str("OPENQASM 3.0;\n");
    out.push_str("include \"stdgates.inc\";\n");
    let qname = if circuit.qreg_name.is_empty() {
        "q"
    } else {
        &circuit.qreg_name
    };
    let _ = writeln!(out, "qubit[{}] {qname};", circuit.num_qubits);
    for (cname, size) in &circuit.cregs {
        let _ = writeln!(out, "bit[{size}] {cname};");
    }
    for &gate in &circuit.gates {
        write_gate(&mut out, qname, gate);
    }
    for (qubit, cname, cbit) in &circuit.measures {
        let _ = writeln!(out, "{cname}[{cbit}] = measure {qname}[{qubit}];");
    }
    out
}

/// Emits a `Circuit` as OpenQASM 2.0.
#[must_use]
pub fn emit_qasm2(circuit: &Circuit) -> String {
    let mut out = String::with_capacity(circuit.gates.len() * 20 + 64);
    out.push_str("OPENQASM 2.0;\n");
    out.push_str("include \"qelib1.inc\";\n");
    let qname = if circuit.qreg_name.is_empty() {
        "q"
    } else {
        &circuit.qreg_name
    };
    let _ = writeln!(out, "qreg {qname}[{}];", circuit.num_qubits);
    for (cname, size) in &circuit.cregs {
        let _ = writeln!(out, "creg {cname}[{size}];");
    }
    for &gate in &circuit.gates {
        write_gate(&mut out, qname, gate);
    }
    for (qubit, cname, cbit) in &circuit.measures {
        let _ = writeln!(out, "measure {qname}[{qubit}] -> {cname}[{cbit}];");
    }
    out
}

fn write_gate(out: &mut String, qname: &str, gate: Gate) {
    match gate {
        Gate::Clifford1q { gate: g1, target } => {
            let _ = writeln!(out, "{} {qname}[{target}];", g1.qasm_name());
        }
        Gate::Cnot { control, target } => {
            let _ = writeln!(out, "cx {qname}[{control}], {qname}[{target}];");
        }
        Gate::T { target } => {
            let _ = writeln!(out, "t {qname}[{target}];");
        }
        Gate::Tdg { target } => {
            let _ = writeln!(out, "tdg {qname}[{target}];");
        }
        Gate::Rz { angle, target } => {
            let _ = writeln!(out, "rz({angle:.16}) {qname}[{target}];");
        }
    }
}
