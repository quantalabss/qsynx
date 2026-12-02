"""Deterministic benchmark circuit generator for qsynx Phase 0 baselines."""

from __future__ import annotations

import os
import re
from pathlib import Path
import numpy as np
from qiskit import QuantumCircuit, transpile
from qiskit.qasm2 import dumps as qasm2_dumps
from mqt.bench import BenchmarkLevel, get_benchmark


CIRCUITS_DIR = Path(__file__).parent / "circuits"


def build_tfim(num_qubits: int, steps: int = 4, j: float = 1.0, h: float = 0.7, dt: float = 0.25) -> QuantumCircuit:
    """First-order Trotterized Transverse-Field Ising Model: H = -J sum Z_i Z_{i+1} - h sum X_i."""
    qc = QuantumCircuit(num_qubits)
    zz_angle = -2.0 * j * dt
    rx_angle = -2.0 * h * dt
    for _ in range(steps):
        for i in range(num_qubits - 1):
            qc.rzz(zz_angle, i, i + 1)
        for i in range(num_qubits):
            qc.rx(rx_angle, i)
    return qc


def build_heisenberg(
    num_qubits: int, steps: int = 3, jxy: float = 1.0, jz: float = 0.6, dt: float = 0.2
) -> QuantumCircuit:
    """First-order Trotterized XXZ Heisenberg model: H = sum (Jxy (X_i X_{i+1} + Y_i Y_{i+1}) + Jz Z_i Z_{i+1})."""
    qc = QuantumCircuit(num_qubits)
    ang_xy = 2.0 * jxy * dt
    ang_z = 2.0 * jz * dt
    for _ in range(steps):
        for i in range(num_qubits - 1):
            qc.rxx(ang_xy, i, i + 1)
            qc.ryy(ang_xy, i, i + 1)
            qc.rzz(ang_z, i, i + 1)
    return qc


def _pauli_gadget(qc: QuantumCircuit, paulis: list[tuple[int, str]], angle: float) -> None:
    """Append exp(-i * angle/2 * P) using CNOT ladder + Rz."""
    active = [(q, p) for q, p in paulis if p != "I"]
    if not active:
        return
    for q, p in active:
        if p == "X":
            qc.h(q)
        elif p == "Y":
            qc.sdg(q)
            qc.h(q)
    for idx in range(len(active) - 1):
        qc.cx(active[idx][0], active[idx + 1][0])
    qc.rz(angle, active[-1][0])
    for idx in range(len(active) - 2, -1, -1):
        qc.cx(active[idx][0], active[idx + 1][0])
    for q, p in active:
        if p == "X":
            qc.h(q)
        elif p == "Y":
            qc.h(q)
            qc.s(q)


def build_uccsd_4q() -> QuantumCircuit:
    """4-qubit H2 STO-3G Jordan-Wigner UCCSD ansatz (1 Trotter step, HF init + singles + doubles)."""
    qc = QuantumCircuit(4)
    # Hartree-Fock |0011>
    qc.x(0)
    qc.x(1)
    # Single excitations (0->2, 1->3): X0 Z1 Y2 - Y0 Z1 X2
    theta1 = 0.1432
    _pauli_gadget(qc, [(0, "X"), (1, "Z"), (2, "Y")], theta1 / 2.0)
    _pauli_gadget(qc, [(0, "Y"), (1, "Z"), (2, "X")], -theta1 / 2.0)
    _pauli_gadget(qc, [(1, "X"), (2, "Z"), (3, "Y")], theta1 / 2.0)
    _pauli_gadget(qc, [(1, "Y"), (2, "Z"), (3, "X")], -theta1 / 2.0)
    # Double excitation (0,1 -> 2,3): standard 8-term JW expansion
    theta2 = -0.2268
    double_terms = [
        ([("X", "X", "X", "Y")], +1.0),
        ([("X", "X", "Y", "X")], +1.0),
        ([("X", "Y", "X", "X")], -1.0),
        ([("Y", "X", "X", "X")], -1.0),
        ([("Y", "Y", "Y", "X")], -1.0),
        ([("Y", "Y", "X", "Y")], -1.0),
        ([("Y", "X", "Y", "Y")], +1.0),
        ([("X", "Y", "Y", "Y")], +1.0),
    ]
    for (pstr,), sign in double_terms:
        _pauli_gadget(qc, list(enumerate(pstr)), sign * theta2 / 8.0)
    return qc


def build_uccsd_8q() -> QuantumCircuit:
    """8-qubit Jordan-Wigner UCCSD-style ansatz (HF init + 4 single + 2 double excitations)."""
    qc = QuantumCircuit(8)
    for q in range(4):
        qc.x(q)
    singles = [(0, 4, 0.112), (1, 5, -0.087), (2, 6, 0.195), (3, 7, -0.144)]
    for i, a, th in singles:
        chain_x = [(i, "X")] + [(k, "Z") for k in range(i + 1, a)] + [(a, "Y")]
        chain_y = [(i, "Y")] + [(k, "Z") for k in range(i + 1, a)] + [(a, "X")]
        _pauli_gadget(qc, chain_x, th / 2.0)
        _pauli_gadget(qc, chain_y, -th / 2.0)
    doubles = [(0, 1, 4, 5, 0.214), (2, 3, 6, 7, -0.173)]
    patterns = [
        ("X", "X", "X", "Y", +1.0),
        ("X", "X", "Y", "X", +1.0),
        ("X", "Y", "X", "X", -1.0),
        ("Y", "X", "X", "X", -1.0),
        ("Y", "Y", "Y", "X", -1.0),
        ("Y", "Y", "X", "Y", -1.0),
        ("Y", "X", "Y", "Y", +1.0),
        ("X", "Y", "Y", "Y", +1.0),
    ]
    for i, j, a, b, th in doubles:
        for pi, pj, pa, pb, sign in patterns:
            _pauli_gadget(qc, [(i, pi), (j, pj), (a, pa), (b, pb)], sign * th / 8.0)
    return qc


def clean_circuit(qc: QuantumCircuit) -> QuantumCircuit:
    """Strip measurements/barriers and decompose to standard OpenQASM 2.0 basis {cx, h, s, sdg, t, tdg, x, y, z, rx, ry, rz}."""
    qc_nom = qc.remove_final_measurements(inplace=False)
    # Remove any remaining barriers
    cleaned = QuantumCircuit(qc_nom.num_qubits)
    for inst in qc_nom.data:
        if inst.operation.name == "barrier":
            continue
        cleaned.append(inst.operation, [qc_nom.find_bit(q).index for q in inst.qubits])
    # Transpile at opt_level 0 to basic gates supported universally
    return transpile(
        cleaned,
        basis_gates=["cx", "h", "s", "sdg", "t", "tdg", "x", "y", "z", "rx", "ry", "rz"],
        optimization_level=0,
    )


def build_mqt(name: str, size: int) -> QuantumCircuit:
    qc = get_benchmark(name, BenchmarkLevel.INDEP, circuit_size=size, random_parameters=True)
    return qc


def main() -> None:
    os.makedirs(CIRCUITS_DIR, exist_ok=True)
    np.random.seed(42)

    specs: list[tuple[str, QuantumCircuit]] = [
        ("ising_3q", build_tfim(3, steps=4)),
        ("ising_8q", build_tfim(8, steps=4)),
        ("heisenberg_3q", build_heisenberg(3, steps=3)),
        ("heisenberg_8q", build_heisenberg(8, steps=3)),
        ("qpe_10q", build_mqt("qpeinexact", 10)),
        ("qpe_16q", build_mqt("qpeinexact", 16)),
        ("qpe_20q", build_mqt("qpeinexact", 20)),
        ("qft_10q", build_mqt("qft", 10)),
        ("qft_20q", build_mqt("qft", 20)),
        ("qft_30q", build_mqt("qft", 30)),
        ("qaoa_8q", build_mqt("qaoa", 8)),
        ("qaoa_12q", build_mqt("qaoa", 12)),
        ("uccsd_4q", build_uccsd_4q()),
        ("uccsd_8q", build_uccsd_8q()),
        ("vqe_su2_8q", build_mqt("vqe_su2", 8)),
    ]

    for name, raw_qc in specs:
        qc = clean_circuit(raw_qc)
        qasm = qasm2_dumps(qc)
        # Format scientific notation as fixed-point decimals so all QASM 2.0 parsers (including PyZX) handle them cleanly
        qasm = re.sub(r"([+-]?\d+(?:\.\d+)?[eE][+-]?\d+)", lambda m: f"{float(m.group(1)):.16f}", qasm)
        out_path = CIRCUITS_DIR / f"{name}.qasm"
        out_path.write_text(qasm, encoding="utf-8")
        print(f"wrote {name}: {qc.num_qubits}q, ops={dict(qc.count_ops())}")


if __name__ == "__main__":
    main()
