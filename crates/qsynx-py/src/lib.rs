use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use qsynx_core::{verify_circuit, Circuit, Gate, QsynxError};
use qsynx_io::{emit_qasm3, parse_qasm};
use qsynx_synth::{RotSynthesizer, RsGridsynthSynthesizer};

fn to_py_err(err: QsynxError) -> PyErr {
    PyValueError::new_err(err.to_string())
}

fn compile_impl(qasm_str: &str, eps: f64) -> Result<(String, String), QsynxError> {
    if !eps.is_finite() || eps <= 0.0 {
        return Err(QsynxError::InvalidEpsilon { eps });
    }
    let circuit = parse_qasm(qasm_str)?;
    let n_rz = circuit.rz_count().max(1);
    let eps_gate = eps / (n_rz as f64);
    let synth = RsGridsynthSynthesizer;
    let mut out = Circuit::new(circuit.num_qubits);
    out.qreg_name = circuit.qreg_name.clone();
    for &gate in &circuit.gates {
        match gate {
            Gate::Rz { angle, target } => {
                for g in synth.synthesize_rz(angle, eps_gate)? {
                    out.push_gate(g.into_gate(target))?;
                }
            }
            other => out.push_gate(other)?,
        }
    }
    let stats = out.stats();
    let report = serde_json::json!({
        "t_count": stats.t_count,
        "t_depth": stats.t_depth,
        "logical_qubits": stats.logical_qubits,
        "clifford_count": stats.clifford_count,
        "eps": eps,
    })
    .to_string();
    Ok((emit_qasm3(&out), report))
}

#[pyfunction]
#[pyo3(signature = (qasm_str, eps=1e-3))]
fn compile(qasm_str: &str, eps: f64) -> PyResult<(String, String)> {
    compile_impl(qasm_str, eps).map_err(to_py_err)
}

#[pyfunction]
fn verify(reference_qasm: &str, compiled_qasm: &str, eps: f64) -> PyResult<bool> {
    let r = parse_qasm(reference_qasm).map_err(to_py_err)?;
    let c = parse_qasm(compiled_qasm).map_err(to_py_err)?;
    let rep = verify_circuit(&r, &c, eps).map_err(to_py_err)?;
    Ok(rep.equivalent)
}

#[pymodule]
fn qsynx(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(compile, m)?)?;
    m.add_function(wrap_pyfunction!(verify, m)?)?;
    Ok(())
}
