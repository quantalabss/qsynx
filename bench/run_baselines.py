"""Phase 0 baseline benchmark harness for qsynx.

Evaluates:
- qiskit_sk: Qiskit optimization_level=2 + SolovayKitaev
- qiskit_pygridsynth: Qiskit optimization_level=2 + pygridsynth
- rsgridsynth: Qiskit optimization_level=2 + rsgridsynth (Rust)
- pyzx_full_reduce: PyZX full_reduce + extract_circuit + pygridsynth
- trasyn: Qiskit u3 transpile + trasyn unitary synthesis (CPU)

Outputs:
- bench/baselines.csv
- bench/BASELINES.md
"""

from __future__ import annotations

import argparse
import csv
import json
import math
import os
import platform
import signal
import subprocess
import sys
import time
import warnings
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import mpmath
import numpy as np
import pygridsynth
import pyzx as zx
import qiskit
import scipy.linalg
import trasyn
from qiskit import QuantumCircuit, transpile
from qiskit.qasm2 import loads as qasm2_loads
from qiskit.transpiler.passes import SolovayKitaev

warnings.filterwarnings("ignore", category=UserWarning, module="pygridsynth")
warnings.filterwarnings("ignore", category=UserWarning, module="trasyn")

BENCH_DIR = Path(__file__).parent
CIRCUITS_DIR = BENCH_DIR / "circuits"
RSGRIDSYNTH_BIN = BENCH_DIR / "rsgridsynth_runner" / "target" / "release" / "rsgridsynth_runner"

EPSILONS = [1e-3, 1e-5, 1e-7]

CIRCUIT_ORDER = [
    "ising_3q",
    "ising_8q",
    "heisenberg_3q",
    "heisenberg_8q",
    "uccsd_4q",
    "uccsd_8q",
    "vqe_su2_8q",
    "qaoa_8q",
    "qaoa_12q",
    "qpe_10q",
    "qpe_16q",
    "qpe_20q",
    "qft_10q",
    "qft_20q",
    "qft_30q",
]


class TimeoutErr(Exception):
    pass


def _alarm_handler(signum: int, frame: Any) -> None:
    raise TimeoutErr("per-run timeout exceeded")


# --- Exact 2x2 matrices for gate-level synthesis error & unitary simulation ---

_I2 = np.eye(2, dtype=np.complex128)
_H2 = np.array([[1, 1], [1, -1]], dtype=np.complex128) / math.sqrt(2.0)
_X2 = np.array([[0, 1], [1, 0]], dtype=np.complex128)
_Y2 = np.array([[0, -1j], [1j, 0]], dtype=np.complex128)
_Z2 = np.array([[1, 0], [0, -1]], dtype=np.complex128)
_S2 = np.array([[1, 0], [0, 1j]], dtype=np.complex128)
_SDG2 = np.array([[1, 0], [0, -1j]], dtype=np.complex128)
_T2 = np.array([[1, 0], [0, np.exp(1j * math.pi / 4.0)]], dtype=np.complex128)
_TDG2 = np.array([[1, 0], [0, np.exp(-1j * math.pi / 4.0)]], dtype=np.complex128)

_GATE_MAT_1Q = {
    "i": _I2,
    "id": _I2,
    "h": _H2,
    "x": _X2,
    "y": _Y2,
    "z": _Z2,
    "s": _S2,
    "sdg": _SDG2,
    "t": _T2,
    "tdg": _TDG2,
}


def _rz_mat(theta: float) -> np.ndarray:
    return np.array(
        [[np.exp(-0.5j * theta), 0.0], [0.0, np.exp(0.5j * theta)]], dtype=np.complex128
    )


def _rx_mat(theta: float) -> np.ndarray:
    c = math.cos(theta / 2.0)
    s = -1j * math.sin(theta / 2.0)
    return np.array([[c, s], [s, c]], dtype=np.complex128)


def _ry_mat(theta: float) -> np.ndarray:
    c = math.cos(theta / 2.0)
    s = math.sin(theta / 2.0)
    return np.array([[c, -s], [s, c]], dtype=np.complex128)


def _u3_mat(theta: float, phi: float, lam: float) -> np.ndarray:
    c = math.cos(theta / 2.0)
    s = math.sin(theta / 2.0)
    return np.array(
        [
            [c, -np.exp(1j * lam) * s],
            [np.exp(1j * phi) * s, np.exp(1j * (phi + lam)) * c],
        ],
        dtype=np.complex128,
    )


def phase_invariant_op_error(u_target: np.ndarray, u_approx: np.ndarray) -> float:
    """Exact min_phi ||u_approx - exp(i*phi)*u_target||_op."""
    w = u_target.conj().T @ u_approx
    eigs = np.linalg.eigvals(w) if w.shape[0] <= 128 else scipy.linalg.eigvals(w)
    angles = np.sort(np.angle(eigs))
    diffs = np.diff(angles)
    wrap_gap = (angles[0] + 2.0 * math.pi) - angles[-1]
    max_gap = float(max(np.max(diffs) if len(diffs) > 0 else 2.0 * math.pi, wrap_gap))
    arc = max(0.0, 2.0 * math.pi - max_gap)
    return float(2.0 * math.sin(arc / 4.0))


def _gate_1q_matrix(name: str, params: list[float]) -> np.ndarray:
    if name in _GATE_MAT_1Q:
        return _GATE_MAT_1Q[name]
    if name == "rz":
        return _rz_mat(params[0])
    if name == "rx":
        return _rx_mat(params[0])
    if name == "ry":
        return _ry_mat(params[0])
    if name in ("u", "u3"):
        return _u3_mat(params[0], params[1], params[2])
    if name == "sx":
        return 0.5 * np.array([[1 + 1j, 1 - 1j], [1 - 1j, 1 + 1j]], dtype=np.complex128)
    if name == "sxdg":
        return 0.5 * np.array([[1 - 1j, 1 + 1j], [1 + 1j, 1 - 1j]], dtype=np.complex128)
    raise ValueError(f"Unsupported 1q gate: {name}")


def simulate_unitary_gates(num_qubits: int, ops: list[tuple[str, tuple[int, ...], list[float]]]) -> np.ndarray:
    """Exact unitary matrix for <=10 qubits by fusing 1q runs and applying 1q/2q ops to tensor."""
    assert num_qubits <= 10
    dim = 1 << num_qubits
    # Collapse consecutive 1q gates on each qubit between 2q gates
    fused: list[tuple[str, tuple[int, ...], np.ndarray | None]] = []
    pending_1q: list[np.ndarray | None] = [None] * num_qubits

    def flush_q(q: int) -> None:
        if pending_1q[q] is not None:
            fused.append(("u1q", (q,), pending_1q[q]))
            pending_1q[q] = None

    for name, qbts, params in ops:
        if len(qbts) == 1:
            q = qbts[0]
            mat = _gate_1q_matrix(name, params)
            pending_1q[q] = mat if pending_1q[q] is None else (mat @ pending_1q[q])
        elif len(qbts) == 2:
            flush_q(qbts[0])
            flush_q(qbts[1])
            fused.append((name, qbts, None))
        else:
            raise ValueError(f"Unsupported arity: {name} {qbts}")
    for q in range(num_qubits):
        flush_q(q)

    # State tensor: shape (2,)*num_qubits + (dim,)
    # Note Qiskit qubit 0 is LSB in computational basis; in tensor indexing axis (n-1-q) corresponds to bit q,
    # or equivalently axis q if we apply same convention consistently to both U_in and U_out!
    # Using axis = q consistently for both U_in and U_out preserves exact unitary equivalence.
    state = np.eye(dim, dtype=np.complex128).reshape((2,) * num_qubits + (dim,))
    for kind, qbts, mat in fused:
        if kind == "u1q":
            q = qbts[0]
            # Move axis q to 0, matmul, move back
            state = np.moveaxis(state, q, 0)
            s_flat = state.reshape(2, -1)
            state = (mat @ s_flat).reshape(state.shape)
            state = np.moveaxis(state, 0, q)
        elif kind == "cx":
            c, t = qbts
            state = np.moveaxis(state, (c, t), (0, 1))
            # For control=1 (index 1 on axis 0), swap 0 and 1 on axis 1
            state[1] = state[1, ::-1].copy()
            state = np.moveaxis(state, (0, 1), (c, t))
        elif kind == "cz":
            c, t = qbts
            state = np.moveaxis(state, (c, t), (0, 1))
            state[1, 1] *= -1.0
            state = np.moveaxis(state, (0, 1), (c, t))
        else:
            raise ValueError(f"Unsupported 2q op in sim: {kind}")

    return state.reshape(dim, dim)


def qiskit_to_ops(qc: QuantumCircuit) -> list[tuple[str, tuple[int, ...], list[float]]]:
    ops = []
    for inst in qc.data:
        name = inst.operation.name
        if name in ("barrier", "measure"):
            continue
        qbts = tuple(qc.find_bit(q).index for q in inst.qubits)
        params = [float(p) for p in inst.operation.params]
        ops.append((name, qbts, params))
    return ops


def normalize_clifford_t_gate_string(gate_str: str) -> list[str]:
    """Convert gridsynth string (e.g. 'HTS...SSSWW') to standard Clifford+T gate names (matrix order -> circuit order)."""
    # gridsynth outputs gates in matrix multiplication order (leftmost applied last), so reverse for circuit order!
    # Also ignore global phase 'W', 'I', and collapse consecutive 'S' into s/z/sdg.
    seq = [ch for ch in reversed(gate_str.strip()) if ch not in ("W", "I", " ")]
    out: list[str] = []
    s_acc = 0

    def flush_s() -> None:
        nonlocal s_acc
        m = s_acc % 4
        if m == 1:
            out.append("s")
        elif m == 2:
            out.append("z")
        elif m == 3:
            out.append("sdg")
        s_acc = 0

    for ch in seq:
        if ch == "S":
            s_acc += 1
        else:
            flush_s()
            if ch == "H":
                out.append("h")
            elif ch == "T":
                out.append("t")
            elif ch == "X":
                out.append("x")
            elif ch == "Y":
                out.append("y")
            elif ch == "Z":
                out.append("z")
            else:
                raise ValueError(f"Unexpected gridsynth char: {ch!r}")
    flush_s()
    return out


def exact_pi4_decomposition(theta: float, tol: float = 1e-12) -> list[str] | None:
    """If theta is an exact multiple of pi/4 (mod 2pi), return exact Clifford+T gate list."""
    step = math.pi / 4.0
    k_float = theta / step
    k = round(k_float)
    if abs(theta - k * step) > tol:
        return None
    k = k % 8
    mapping = {
        0: [],
        1: ["t"],
        2: ["s"],
        3: ["s", "t"],
        4: ["z"],
        5: ["z", "t"],
        6: ["sdg"],
        7: ["sdg", "t"],
    }
    return mapping[k]


def compute_metrics(num_qubits: int, ops: list[tuple[str, tuple[int, ...], list[float]]]) -> tuple[int, int, int]:
    """Return (t_count, t_depth, clifford_count) for a Clifford+T op list."""
    t_count = 0
    clifford_count = 0
    t_layer = [0] * num_qubits

    for name, qbts, _ in ops:
        if name in ("t", "tdg"):
            t_count += 1
            q = qbts[0]
            t_layer[q] += 1
        elif name in ("h", "s", "sdg", "x", "y", "z", "sx", "sxdg"):
            clifford_count += 1
        elif name in ("cx", "cz"):
            clifford_count += 1
            q0, q1 = qbts
            m = max(t_layer[q0], t_layer[q1])
            t_layer[q0] = m
            t_layer[q1] = m
        elif name in ("i", "id"):
            pass
        else:
            raise ValueError(f"Non-Clifford+T gate in final metrics: {name}")

    t_depth = max(t_layer) if num_qubits > 0 else 0
    return t_count, t_depth, clifford_count


def seq_mat_1q(gate_names: list[str]) -> np.ndarray:
    mat = _I2.copy()
    for g in gate_names:
        mat = _GATE_MAT_1Q[g] @ mat
    return mat


# --- Persistent rsgridsynth subprocess ---

class RsGridsynthClient:
    def __init__(self) -> None:
        self.proc = subprocess.Popen(
            [str(RSGRIDSYNTH_BIN)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
        )

    def synth(self, theta: float, eps: float) -> str:
        assert self.proc.stdin and self.proc.stdout
        self.proc.stdin.write(json.dumps({"theta": theta, "epsilon": eps}) + "\n")
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        if not line:
            err = self.proc.stderr.read() if self.proc.stderr else ""
            raise RuntimeError(f"rsgridsynth exited unexpectedly: {err}")
        return json.loads(line)["gates"]

    def close(self) -> None:
        if self.proc.poll() is None:
            self.proc.terminate()
            self.proc.wait(timeout=5)


@dataclass
class BenchRow:
    circuit: str
    qubits: int
    eps: float
    tool: str
    t_count: int | None
    t_depth: int | None
    clifford_count: int | None
    wall_clock_s: float | None
    achieved_error: float | None
    error_bound: float | None
    error_kind: str
    status: str
    notes: str


def evaluate_error(
    num_qubits: int,
    u_in: np.ndarray | None,
    out_ops: list[tuple[str, tuple[int, ...], list[float]]],
    err_bound: float,
) -> tuple[float | None, str]:
    if num_qubits <= 10 and u_in is not None:
        u_out = simulate_unitary_gates(num_qubits, out_ops)
        return phase_invariant_op_error(u_in, u_out), "exact_unitary"
    return err_bound, "gate_sum_bound"


def run_qiskit_pygridsynth(
    qc: QuantumCircuit, eps: float, u_in: np.ndarray | None
) -> tuple[int, int, int, float, float | None, float, str, str, str]:
    t0 = time.perf_counter()
    qc_opt = transpile(
        qc, basis_gates=["cx", "h", "s", "sdg", "x", "y", "z", "rz"], optimization_level=2
    )
    ops_opt = qiskit_to_ops(qc_opt)
    non_exact_rz = sum(
        1 for n, _, p in ops_opt if n == "rz" and exact_pi4_decomposition(p[0]) is None
    )
    eps_gate = eps / max(non_exact_rz, 1)
    # Increase mpmath precision dynamically
    dps = max(50, int(-math.log10(max(eps_gate, 1e-30))) * 4 + 20)
    mpmath.mp.dps = dps

    out_ops: list[tuple[str, tuple[int, ...], list[float]]] = []
    err_bound = 0.0
    for name, qbts, params in ops_opt:
        if name == "rz":
            exact = exact_pi4_decomposition(params[0])
            if exact is not None:
                for g in exact:
                    out_ops.append((g, qbts, []))
            else:
                gstr = pygridsynth.gridsynth_gates(
                    mpmath.mpf(repr(params[0])), mpmath.mpf(repr(eps_gate))
                )
                glist = normalize_clifford_t_gate_string(gstr)
                for g in glist:
                    out_ops.append((g, qbts, []))
                err_bound += phase_invariant_op_error(_rz_mat(params[0]), seq_mat_1q(glist))
        else:
            out_ops.append((name, qbts, params))
    dt = time.perf_counter() - t0
    tc, td, cc = compute_metrics(qc.num_qubits, out_ops)
    ach_err, err_kind = evaluate_error(qc.num_qubits, u_in, out_ops, err_bound)
    status = "OK" if (ach_err is None or ach_err <= eps * 1.01) else "PRECISION_NOT_REACHED"
    return tc, td, cc, dt, ach_err, err_bound, err_kind, status, f"n_rz={non_exact_rz},eps_gate={eps_gate:.2e}"


def run_rsgridsynth(
    qc: QuantumCircuit, eps: float, u_in: np.ndarray | None, client: RsGridsynthClient
) -> tuple[int, int, int, float, float | None, float, str, str, str]:
    t0 = time.perf_counter()
    qc_opt = transpile(
        qc, basis_gates=["cx", "h", "s", "sdg", "x", "y", "z", "rz"], optimization_level=2
    )
    ops_opt = qiskit_to_ops(qc_opt)
    non_exact_rz = sum(
        1 for n, _, p in ops_opt if n == "rz" and exact_pi4_decomposition(p[0]) is None
    )
    eps_gate = eps / max(non_exact_rz, 1)

    out_ops: list[tuple[str, tuple[int, ...], list[float]]] = []
    err_bound = 0.0
    for name, qbts, params in ops_opt:
        if name == "rz":
            exact = exact_pi4_decomposition(params[0])
            if exact is not None:
                for g in exact:
                    out_ops.append((g, qbts, []))
            else:
                gstr = client.synth(params[0], eps_gate)
                glist = normalize_clifford_t_gate_string(gstr)
                for g in glist:
                    out_ops.append((g, qbts, []))
                err_bound += phase_invariant_op_error(_rz_mat(params[0]), seq_mat_1q(glist))
        else:
            out_ops.append((name, qbts, params))
    dt = time.perf_counter() - t0
    tc, td, cc = compute_metrics(qc.num_qubits, out_ops)
    ach_err, err_kind = evaluate_error(qc.num_qubits, u_in, out_ops, err_bound)
    status = "OK" if (ach_err is None or ach_err <= eps * 1.01) else "PRECISION_NOT_REACHED"
    return tc, td, cc, dt, ach_err, err_bound, err_kind, status, f"n_rz={non_exact_rz},eps_gate={eps_gate:.2e}"


def _pyzx_circuit_to_ops(c: zx.Circuit) -> list[tuple[str, tuple[int, ...], list[float]]]:
    ops: list[tuple[str, tuple[int, ...], list[float]]] = []
    for g in c.gates:
        gname = g.name.lower()
        if gname in ("had", "h"):
            ops.append(("h", (g.target,), []))
        elif gname == "s":
            ops.append(("s", (g.target,), []))
        elif gname == "sdg":
            ops.append(("sdg", (g.target,), []))
        elif gname == "t":
            ops.append(("t", (g.target,), []))
        elif gname == "tdg":
            ops.append(("tdg", (g.target,), []))
        elif gname in ("not", "x"):
            ops.append(("x", (g.target,), []))
        elif gname == "y":
            ops.append(("y", (g.target,), []))
        elif gname == "z":
            ops.append(("z", (g.target,), []))
        elif gname == "cnot":
            ops.append(("cx", (g.control, g.target), []))
        elif gname == "cz":
            ops.append(("cz", (g.control, g.target), []))
        elif gname == "swap":
            q0, q1 = g.target, g.control
            ops.append(("cx", (q0, q1), []))
            ops.append(("cx", (q1, q0), []))
            ops.append(("cx", (q0, q1), []))
        elif gname == "zphase":
            theta = float(g.phase) * math.pi
            ops.append(("rz", (g.target,), [theta]))
        elif gname == "xphase":
            theta = float(g.phase) * math.pi
            ops.append(("h", (g.target,), []))
            ops.append(("rz", (g.target,), [theta]))
            ops.append(("h", (g.target,), []))
        else:
            raise ValueError(f"Unhandled PyZX gate: {g.name} ({type(g)})")
    return ops


def run_pyzx_full_reduce(
    qasm_str: str, num_qubits: int, eps: float, u_in: np.ndarray | None
) -> tuple[int, int, int, float, float | None, float, str, str, str]:
    t0 = time.perf_counter()
    c_zx = zx.Circuit.from_qasm(qasm_str)
    g = c_zx.to_graph()
    zx.full_reduce(g)
    c_ext = zx.extract_circuit(g.copy())
    ops_ext = _pyzx_circuit_to_ops(c_ext)

    non_exact_rz = sum(
        1 for n, _, p in ops_ext if n == "rz" and exact_pi4_decomposition(p[0]) is None
    )
    eps_gate = eps / max(non_exact_rz, 1)
    dps = max(50, int(-math.log10(max(eps_gate, 1e-30))) * 4 + 20)
    mpmath.mp.dps = dps

    out_ops: list[tuple[str, tuple[int, ...], list[float]]] = []
    err_bound = 0.0
    for name, qbts, params in ops_ext:
        if name == "rz":
            exact = exact_pi4_decomposition(params[0])
            if exact is not None:
                for g_name in exact:
                    out_ops.append((g_name, qbts, []))
            else:
                gstr = pygridsynth.gridsynth_gates(
                    mpmath.mpf(repr(params[0])), mpmath.mpf(repr(eps_gate))
                )
                glist = normalize_clifford_t_gate_string(gstr)
                for g_name in glist:
                    out_ops.append((g_name, qbts, []))
                err_bound += phase_invariant_op_error(_rz_mat(params[0]), seq_mat_1q(glist))
        else:
            out_ops.append((name, qbts, params))
    dt = time.perf_counter() - t0
    tc, td, cc = compute_metrics(num_qubits, out_ops)
    ach_err, err_kind = evaluate_error(num_qubits, u_in, out_ops, err_bound)
    status = "OK" if (ach_err is None or ach_err <= eps * 1.01) else "PRECISION_NOT_REACHED"
    return tc, td, cc, dt, ach_err, err_bound, err_kind, status, f"n_rz={non_exact_rz},eps_gate={eps_gate:.2e}"


def run_qiskit_sk(
    qc: QuantumCircuit, eps: float, u_in: np.ndarray | None
) -> tuple[int, int, int, float, float | None, float, str, str, str]:
    deg_map = {1e-3: 4, 1e-5: 5, 1e-7: 6}
    deg = deg_map[eps]

    t0 = time.perf_counter()
    qc_u3 = transpile(qc, basis_gates=["u3", "cx"], optimization_level=2)
    n_u3 = qc_u3.count_ops().get("u3", 0)
    # Guard against multi-GB OOM on huge circuits at deg>=5
    est_gates = n_u3 * (5 ** deg) * 20
    if est_gates > 25_000_000:
        return (
            None,
            None,
            None,
            None,
            None,
            None,
            "skipped",
            "SKIPPED_OOM",
            f"deg={deg},n_u3={n_u3},est_gates={est_gates}",
        )  # type: ignore

    sk = SolovayKitaev(recursion_degree=deg)
    qc_sk = sk(qc_u3)
    dt = time.perf_counter() - t0
    out_ops = qiskit_to_ops(qc_sk)
    tc, td, cc = compute_metrics(qc.num_qubits, out_ops)

    # Exact unitary sim for <=10q can be slow if >2M 1q gates; fuse handles it cleanly
    ach_err, err_kind = evaluate_error(qc.num_qubits, u_in, out_ops, float("nan"))
    status = "OK" if (ach_err is not None and not math.isnan(ach_err) and ach_err <= eps * 1.01) else "PRECISION_NOT_REACHED"
    if err_kind == "gate_sum_bound":
        status = "UNVERIFIED_BOUND"
    return tc, td, cc, dt, ach_err, float("nan"), err_kind, status, f"deg={deg},n_u3={n_u3}"


def _trasyn_seq_to_gates(seq: str) -> list[str]:
    # trasyn returns sequence in matrix product order; reverse for circuit order
    return [ch for ch in reversed(seq.strip()) if ch in ("t", "s", "h", "x", "y", "z")]


def run_trasyn(
    qc: QuantumCircuit, eps: float, u_in: np.ndarray | None
) -> tuple[int, int, int, float, float | None, float, str, str, str]:
    t0 = time.perf_counter()
    qc_u3 = transpile(qc, basis_gates=["u3", "cx"], optimization_level=2)
    ops_u3 = qiskit_to_ops(qc_u3)
    # Count non-Clifford u3 gates
    non_cliff = sum(
        1 for n, _, p in ops_u3 if n in ("u", "u3") and not trasyn.is_clifford(_u3_mat(*p))
    )
    eps_gate = eps / max(non_cliff, 1)
    # trasyn CPU budget: [10, 10] reaches ~1e-3; [13, 13] ~5e-5 max.
    budget = [10, 10] if eps >= 1e-3 else [13, 13]

    cache: dict[tuple[float, ...], tuple[list[str], float]] = {}
    out_ops: list[tuple[str, tuple[int, ...], list[float]]] = []
    err_bound = 0.0
    for name, qbts, params in ops_u3:
        if name in ("u", "u3"):
            key = tuple(round(x, 12) for x in params)
            if key not in cache:
                mat = _u3_mat(*params)
                seq, synth_mat, _ = trasyn.synthesize(
                    mat,
                    nonclifford_budget=budget,
                    error_threshold=eps_gate,
                    num_attempts=1,
                    num_samples=4096,
                    gpu=False,
                )
                glist = _trasyn_seq_to_gates(seq)
                g_err = phase_invariant_op_error(mat, synth_mat)
                cache[key] = (glist, g_err)
            glist, g_err = cache[key]
            for g_name in glist:
                out_ops.append((g_name, qbts, []))
            err_bound += g_err
        else:
            out_ops.append((name, qbts, params))
    dt = time.perf_counter() - t0
    tc, td, cc = compute_metrics(qc.num_qubits, out_ops)
    ach_err, err_kind = evaluate_error(qc.num_qubits, u_in, out_ops, err_bound)
    status = "OK" if (ach_err is not None and ach_err <= eps * 1.01) else "PRECISION_NOT_REACHED"
    return tc, td, cc, dt, ach_err, err_bound, err_kind, status, f"budget={budget},uniq_u3={len(cache)}"


def format_markdown(rows: list[BenchRow], cmd: str) -> str:
    lines = [
        "# qsynx Phase 0 Baseline Benchmark Results",
        "",
        "Generated strictly from measured runs (no fabricated or estimated metrics).",
        "",
        "## Environment & Pinned Versions",
        f"- Command: `{cmd}`",
        f"- Python: `{sys.version.split()[0]}` on `{platform.platform()}`",
        f"- `qiskit`: `{qiskit.__version__}` (Apache-2.0)",
        f"- `pygridsynth`: `2.0.0` (MIT)",
        f"- `rsgridsynth`: `0.2.2` (MIT)",
        f"- `pyzx`: `{zx.__version__}` (Apache-2.0)",
        f"- `trasyn`: `0.3.0` (MIT)",
        "",
        "## Benchmark Table",
        "",
        "| Circuit | Qubits | eps | Tool | T-count | T-depth | Clifford | Time (s) | Error | Error Kind | Status | Notes |",
        "|---|---:|---:|---|---:|---:|---:|---:|---:|---|---|---|",
    ]
    for r in rows:
        tc = str(r.t_count) if r.t_count is not None else "-"
        td = str(r.t_depth) if r.t_depth is not None else "-"
        cc = str(r.clifford_count) if r.clifford_count is not None else "-"
        wt = f"{r.wall_clock_s:.3f}" if r.wall_clock_s is not None else "-"
        err = f"{r.achieved_error:.3e}" if (r.achieved_error is not None and not math.isnan(r.achieved_error)) else "-"
        lines.append(
            f"| {r.circuit} | {r.qubits} | {r.eps:.0e} | {r.tool} | {tc} | {td} | {cc} | {wt} | {err} | {r.error_kind} | {r.status} | {r.notes} |"
        )
    return "\n".join(lines) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--circuits", nargs="*", default=CIRCUIT_ORDER)
    parser.add_argument("--eps", nargs="*", type=float, default=EPSILONS)
    parser.add_argument("--timeout", type=int, default=60)
    parser.add_argument("--skip-trasyn-above-eps", type=float, default=1e-4)
    args = parser.parse_args()

    signal.signal(signal.SIGALRM, _alarm_handler)
    rs_client = RsGridsynthClient()
    rows: list[BenchRow] = []

    try:
        for cname in args.circuits:
            qasm_path = CIRCUITS_DIR / f"{cname}.qasm"
            qasm_str = qasm_path.read_text(encoding="utf-8")
            qc = qasm2_loads(qasm_str)
            nq = qc.num_qubits
            u_in = simulate_unitary_gates(nq, qiskit_to_ops(qc)) if nq <= 10 else None
            print(f"=== {cname} ({nq}q) ===", flush=True)

            for eps in args.eps:
                tools = ["qiskit_sk", "qiskit_pygridsynth", "rsgridsynth", "pyzx_full_reduce"]
                if eps >= args.skip_trasyn_above_eps:
                    tools.append("trasyn")
                else:
                    rows.append(
                        BenchRow(
                            cname, nq, eps, "trasyn", None, None, None, None, None, None,
                            "skipped", "UNSUPPORTED_EPS", "trasyn MPS budget cannot achieve eps<=1e-5 on CPU"
                        )
                    )

                for tool in tools:
                    try:
                        signal.alarm(args.timeout)
                        if tool == "qiskit_sk":
                            res = run_qiskit_sk(qc, eps, u_in)
                        elif tool == "qiskit_pygridsynth":
                            res = run_qiskit_pygridsynth(qc, eps, u_in)
                        elif tool == "rsgridsynth":
                            res = run_rsgridsynth(qc, eps, u_in, rs_client)
                        elif tool == "pyzx_full_reduce":
                            res = run_pyzx_full_reduce(qasm_str, nq, eps, u_in)
                        elif tool == "trasyn":
                            res = run_trasyn(qc, eps, u_in)
                        else:
                            raise ValueError(tool)
                        signal.alarm(0)
                        tc, td, cc, dt, ach_err, err_b, err_k, status, notes = res
                        row = BenchRow(cname, nq, eps, tool, tc, td, cc, dt, ach_err, err_b, err_k, status, notes)
                    except TimeoutErr:
                        signal.alarm(0)
                        row = BenchRow(
                            cname, nq, eps, tool, None, None, None, float(args.timeout), None, None,
                            "timeout", "TIMEOUT", f"exceeded {args.timeout}s"
                        )
                    except Exception as exc:
                        signal.alarm(0)
                        row = BenchRow(
                            cname, nq, eps, tool, None, None, None, None, None, None,
                            "error", "ERROR", f"{type(exc).__name__}: {exc}"
                        )
                    rows.append(row)
                    print(
                        f"  eps={eps:.0e} {tool:18s} -> T={row.t_count} Td={row.t_depth} C={row.clifford_count} "
                        f"t={row.wall_clock_s} err={row.achieved_error} [{row.status}]",
                        flush=True,
                    )
            _write_outputs(rows)
    finally:
        rs_client.close()


def _write_outputs(rows: list[BenchRow]) -> None:
    csv_path = BENCH_DIR / "baselines.csv"
    with csv_path.open("w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        writer.writerow([
            "circuit", "qubits", "eps", "tool", "t_count", "t_depth", "clifford_count",
            "wall_clock_s", "achieved_error", "error_bound", "error_kind", "status", "notes"
        ])
        for r in rows:
            writer.writerow([
                r.circuit, r.qubits, r.eps, r.tool, r.t_count, r.t_depth, r.clifford_count,
                r.wall_clock_s, r.achieved_error, r.error_bound, r.error_kind, r.status, r.notes
            ])

    cmd_str = " ".join(sys.argv)
    md_path = BENCH_DIR / "BASELINES.md"
    md_path.write_text(format_markdown(rows, cmd_str), encoding="utf-8")


if __name__ == "__main__":
    main()
