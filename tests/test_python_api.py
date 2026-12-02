import json
from pathlib import Path
import pytest
import qsynx


def test_compile_and_verify_ising_3q() -> None:
    qasm_in = (Path(__file__).resolve().parent.parent / "bench/circuits/ising_3q.qasm").read_text()
    qasm_out, report_json = qsynx.compile(qasm_in, 1e-3)
    assert "OPENQASM 3.0;" in qasm_out
    rep = json.loads(report_json)
    assert rep["logical_qubits"] == 3
    assert rep["t_count"] > 0
    assert rep["t_depth"] <= rep["t_depth_before_schedule"]
    assert rep["eps"] == 1e-3
    assert rep["error_bound"] <= 1e-3
    assert qsynx.verify(qasm_in, qasm_out, 1e-3) is True


def test_compile_bad_inputs_raise_value_error() -> None:
    with pytest.raises(ValueError):
        qsynx.compile("OPENQASM 9.0; qreg q[1];", 1e-3)
    with pytest.raises(ValueError):
        qsynx.compile("OPENQASM 2.0; qreg q[1]; h q[0];", -1.0)
    with pytest.raises(ValueError):
        qsynx.compile("OPENQASM 2.0; qreg q[2]; cx q[0], q[0];", 1e-3)


def test_type_stubs_shipped() -> None:
    pkg_dir = Path(qsynx.__file__).resolve().parent
    assert (pkg_dir / "__init__.pyi").is_file()
    assert (pkg_dir / "py.typed").is_file()
