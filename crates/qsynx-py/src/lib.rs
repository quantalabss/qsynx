use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use qsynx_core::{verify_circuit, QsynxError};
use qsynx_io::{emit_qasm3, parse_qasm};
use qsynx_synth::{compile_circuit, SynthConfig};

fn to_py_err(err: QsynxError) -> PyErr {
    PyValueError::new_err(err.to_string())
}

fn compile_impl(qasm_str: &str, eps: f64) -> Result<(String, String), QsynxError> {
    let circuit = parse_qasm(qasm_str)?;
    let (compiled, report) = compile_circuit(&circuit, eps, SynthConfig::default())?;
    let report_json = serde_json::to_string(&report).map_err(|e| QsynxError::SynthesisError {
        message: e.to_string(),
    })?;
    Ok((emit_qasm3(&compiled), report_json))
}

/// Compile an OpenQASM 2.0 or 3.0 circuit string into Clifford+T OpenQASM 3.0 and a JSON resource report.
#[pyfunction]
#[pyo3(signature = (qasm_str, eps=1e-3))]
fn compile(qasm_str: &str, eps: f64) -> PyResult<(String, String)> {
    compile_impl(qasm_str, eps).map_err(to_py_err)
}

/// Verify equivalence of two OpenQASM circuits up to global phase within tolerance `eps` (<=10 qubits or Clifford-only).
#[pyfunction]
#[pyo3(signature = (reference_qasm, compiled_qasm, eps=1e-3))]
fn verify(reference_qasm: &str, compiled_qasm: &str, eps: f64) -> PyResult<bool> {
    let r = parse_qasm(reference_qasm).map_err(to_py_err)?;
    let c = parse_qasm(compiled_qasm).map_err(to_py_err)?;
    let rep = verify_circuit(&r, &c, eps).map_err(to_py_err)?;
    Ok(rep.equivalent)
}

#[pymodule]
fn _qsynx(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(compile, m)?)?;
    m.add_function(wrap_pyfunction!(verify, m)?)?;
    Ok(())
}
