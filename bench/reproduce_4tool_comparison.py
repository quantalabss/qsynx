"""Reproducible 4-tool Clifford+T comparison (QSynx, Qiskit, PyZX, pytket) at matched epsilon."""

from __future__ import annotations

import argparse
import glob
import json
import math
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path

os.environ.setdefault("XDG_CONFIG_HOME", "/tmp")
os.environ.setdefault("HOME", "/tmp")

import numpy as np
import pytket
import pyzx as zx
import qiskit
from pytket import OpType
from pytket.passes import AutoRebase, FullPeepholeOptimise, PauliSimp
from pytket.qasm import circuit_from_qasm_str, circuit_to_qasm_str
from qiskit import QuantumCircuit, transpile
from qiskit.circuit.library import QuantumVolume
from qiskit.qasm2 import dumps as qasm2_dumps
from qiskit.quantum_info import Operator, Statevector
from qiskit.synthesis import gridsynth_rz

REPO_ROOT = Path(__file__).resolve().parent.parent
EPS = 1e-3
PI = math.pi
DEFAULT_QSYNX_BIN = REPO_ROOT / "target" / "release" / "qsynx"


def exact_pi4_gates(theta: float, tol: float = 1e-9):
    norm = theta % (2 * PI)
    step = PI / 4.0
    k = round(norm / step)
    if abs(norm - k * step) > tol:
        return None
    m = int(k) % 8
    table = {
        0: [],
        1: ["t"],
        2: ["s"],
        3: ["s", "t"],
        4: ["z"],
        5: ["z", "t"],
        6: ["sdg"],
        7: ["tdg"],
    }
    return table[m]


def lower_rz_circuit_to_ct(qc: QuantumCircuit, eps_total: float) -> QuantumCircuit:
    non_cliff_angles = []
    for inst in qc.data:
        if inst.operation.name == "rz":
            ang = float(inst.operation.params[0])
            if exact_pi4_gates(ang) is None:
                non_cliff_angles.append(ang)
    n_rz = len(non_cliff_angles)
    eps_1q = eps_total / max(1, n_rz)

    out = QuantumCircuit(qc.num_qubits)
    for inst in qc.data:
        name = inst.operation.name
        qs = [qc.find_bit(q).index for q in inst.qubits]
        if name in ("x", "y", "z", "h", "s", "sdg", "t", "tdg"):
            getattr(out, name)(qs[0])
        elif name == "cx":
            out.cx(qs[0], qs[1])
        elif name == "cz":
            out.h(qs[1])
            out.cx(qs[0], qs[1])
            out.h(qs[1])
        elif name == "sx":
            out.h(qs[0])
            out.s(qs[0])
            out.h(qs[0])
        elif name == "sxdg":
            out.h(qs[0])
            out.sdg(qs[0])
            out.h(qs[0])
        elif name == "rz":
            ang = float(inst.operation.params[0])
            ex = exact_pi4_gates(ang)
            if ex is not None:
                for g in ex:
                    getattr(out, g)(qs[0])
            else:
                sub = gridsynth_rz(ang, epsilon=eps_1q)
                for s_inst in sub.data:
                    sname = s_inst.operation.name
                    if sname in ("x", "y", "z", "h", "s", "sdg", "t", "tdg"):
                        getattr(out, sname)(qs[0])
        elif name in ("barrier", "measure"):
            continue
        else:
            raise ValueError(f"Unexpected gate {name}")
    return out


def load_qasm_fast(qasm_str: str) -> QuantumCircuit:
    if "OPENQASM 3.0" not in qasm_str:
        return QuantumCircuit.from_qasm_str(qasm_str)
    nq = 0
    for line in qasm_str.splitlines():
        m = re.match(r"\s*qubit\[(\d+)\]\s+q;", line)
        if m:
            nq = int(m.group(1))
            break
    qc = QuantumCircuit(nq)
    for line in qasm_str.splitlines():
        s = line.strip().rstrip(";")
        if not s or s.startswith(("OPENQASM", "include", "qubit", "bit", "//", "measure")):
            continue
        parts = s.split()
        gate = parts[0]
        args = [int(x) for x in re.findall(r"\[(\d+)\]", " ".join(parts[1:]))]
        if gate == "cx":
            qc.cx(args[0], args[1])
        elif gate in ("x", "y", "z", "h", "s", "sdg", "t", "tdg"):
            getattr(qc, gate)(args[0])
    return qc


def check_equiv(qc_orig: QuantumCircuit, qc_comp: QuantumCircuit, nq: int) -> str:
    if nq <= 8:
        u1 = Operator(qc_orig).data
        u2 = Operator(qc_comp).data
        tr = np.vdot(u2, u1)
        phase = tr / abs(tr) if abs(tr) > 0 else 1.0
        err = float(np.linalg.norm(u1 - phase * u2, ord=2))
        return f"err={err:.2e}"
    elif nq <= 16:
        sv1 = Statevector.from_instruction(qc_orig).data
        sv2 = Statevector.from_instruction(qc_comp).data
        fid = float(abs(np.vdot(sv1, sv2)) ** 2)
        return f"fid={fid:.6f}"
    return "unverified(>20q)" if nq > 20 else "unverified(17..20q)"


def metrics(qc: QuantumCircuit):
    ops = qc.count_ops()
    t = ops.get("t", 0) + ops.get("tdg", 0)
    cx = ops.get("cx", 0)
    d = qc.depth()
    return t, cx, d


def run_qsynx_cli(qsynx_bin: Path, qasm_path: str, eps: float):
    with tempfile.TemporaryDirectory() as td:
        out_p = os.path.join(td, "out.qasm")
        rep_p = os.path.join(td, "rep.json")
        t0 = time.perf_counter()
        subprocess.run(
            [str(qsynx_bin), "compile", qasm_path, "--eps", str(eps), "-o", out_p, "--report", rep_p],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        dt = (time.perf_counter() - t0) * 1000.0
        rep = json.loads(Path(rep_p).read_text())
        qc_out = load_qasm_fast(Path(out_p).read_text())
        return rep, qc_out, dt


def clean_circuit(qc: QuantumCircuit) -> QuantumCircuit:
    qc_nom = qc.remove_final_measurements(inplace=False)
    cleaned = QuantumCircuit(qc_nom.num_qubits)
    for inst in qc_nom.data:
        if inst.operation.name != "barrier":
            cleaned.append(inst.operation, [qc_nom.find_bit(q).index for q in inst.qubits])
    return transpile(
        cleaned,
        basis_gates=["cx", "h", "s", "sdg", "t", "tdg", "x", "y", "z", "rx", "ry", "rz"],
        optimization_level=0,
    )


def dump_clean_qasm(raw: QuantumCircuit, out_path: Path) -> None:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    qc = clean_circuit(raw)
    qasm = qasm2_dumps(qc)
    qasm = re.sub(r"([+-]?\d+(?:\.\d+)?[eE][+-]?\d+)", lambda m: f"{float(m.group(1)):.16f}", qasm)
    out_path.write_text(qasm)


def build_heldout_circuits(out_dir: Path) -> list[str]:
    sys.path.insert(0, str(REPO_ROOT / "bench"))
    from generate_circuits import _pauli_gadget, build_heisenberg, build_mqt, build_tfim

    np.random.seed(123)
    qc6 = QuantumCircuit(6)
    for q in range(3):
        qc6.x(q)
    for i, a, th in [(0, 3, 0.131), (1, 4, -0.095), (2, 5, 0.172)]:
        cx = [(i, "X")] + [(k, "Z") for k in range(i + 1, a)] + [(a, "Y")]
        cy = [(i, "Y")] + [(k, "Z") for k in range(i + 1, a)] + [(a, "X")]
        _pauli_gadget(qc6, cx, th / 2.0)
        _pauli_gadget(qc6, cy, -th / 2.0)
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
    for pi, pj, pa, pb, sign in patterns:
        _pauli_gadget(qc6, [(0, pi), (1, pj), (3, pa), (4, pb)], sign * 0.185 / 8.0)

    specs = [
        ("heisenberg_5q", build_heisenberg(5, steps=3)),
        ("heisenberg_12q", build_heisenberg(12, steps=3)),
        ("ising_5q", build_tfim(5, steps=4)),
        ("qft_14q", build_mqt("qft", 14)),
        ("qaoa_10q", build_mqt("qaoa", 10)),
        ("uccsd_6q", qc6),
    ]
    paths = []
    for name, raw in specs:
        p = out_dir / f"{name}.qasm"
        dump_clean_qasm(raw, p)
        paths.append(str(p))
    return sorted(paths)


def build_other_family_circuits(out_dir: Path) -> list[str]:
    rng = np.random.default_rng(7)
    qv = QuantumVolume(6, depth=4, seed=7).decompose()

    gr = QuantumCircuit(4)
    gr.h(range(4))
    for _ in range(2):
        gr.x(2)
        gr.h(3)
        gr.mcx([0, 1, 2], 3)
        gr.h(3)
        gr.x(2)
        gr.h(range(4))
        gr.x(range(4))
        gr.h(3)
        gr.mcx([0, 1, 2], 3)
        gr.h(3)
        gr.x(range(4))
        gr.h(range(4))

    bv = QuantumCircuit(8)
    bv.x(7)
    bv.h(range(8))
    for i, b in enumerate("1011011"):
        if b == "1":
            bv.cx(i, 7)
    bv.h(range(7))

    tof = QuantumCircuit(5)
    tof.h(range(5))
    tof.ccx(0, 1, 2)
    tof.ccx(1, 2, 3)
    tof.ccx(2, 3, 4)
    tof.rz(0.31, 4)
    tof.ccx(2, 3, 4)
    tof.ccx(1, 2, 3)
    tof.ccx(0, 1, 2)

    rnd = QuantumCircuit(6)
    for _ in range(8):
        for q in range(6):
            g = rng.choice(["h", "s", "rz"])
            if g == "rz":
                rnd.rz(float(rng.uniform(-np.pi, np.pi)), q)
            else:
                getattr(rnd, g)(q)
        a, b = rng.choice(6, size=2, replace=False)
        rnd.cx(int(a), int(b))

    specs = [("qv_6q", qv), ("grover_4q", gr), ("bv_8q", bv), ("toffoli_5q", tof), ("rand_6q", rnd)]
    paths = []
    for name, raw in specs:
        p = out_dir / f"{name}.qasm"
        dump_clean_qasm(raw, p)
        paths.append(str(p))
    return sorted(paths)


def run_suite(label: str, paths: list[str], qsynx_bin: Path, eps: float) -> None:
    print(f"\n=== {label} (qiskit={qiskit.__version__}, pyzx={zx.__version__}, pytket={pytket.__version__}, eps={eps}) ===")
    t_wins = t_ties = t_losses = 0
    cx_wins = cx_ties = cx_losses = 0

    for p in paths:
        name = Path(p).stem
        qasm = Path(p).read_text()
        qc_orig = QuantumCircuit.from_qasm_str(qasm)
        nq = qc_orig.num_qubits

        rep_qs, qc_qs, dt_qs = run_qsynx_cli(qsynx_bin, p, eps)
        t_qs, cx_qs, d_qs = rep_qs["t_count"], rep_qs["cnot_count"], qc_qs.depth()
        eq_qs = check_equiv(qc_orig, qc_qs, nq)

        qs_note = ""
        if "uccsd" in name:
            t0 = time.perf_counter()
            c_tkp = circuit_from_qasm_str(qasm)
            PauliSimp().apply(c_tkp)
            AutoRebase({OpType.Rz, OpType.SX, OpType.X, OpType.CX, OpType.H, OpType.S, OpType.Sdg, OpType.Z, OpType.Y, OpType.T, OpType.Tdg}).apply(c_tkp)
            with tempfile.NamedTemporaryFile("w", suffix=".qasm", delete=False) as tf:
                tf.write(circuit_to_qasm_str(c_tkp))
                tf_path = tf.name
            rep_tkp, qc_tkp, _ = run_qsynx_cli(qsynx_bin, tf_path, eps)
            os.unlink(tf_path)
            dt_tkp = (time.perf_counter() - t0) * 1000.0
            eq_tkp = check_equiv(qc_orig, qc_tkp, nq)
            if rep_tkp["cnot_count"] < cx_qs and rep_tkp["t_count"] <= 1.10 * t_qs:
                qs_note = f" [with tket-PauliSimp: T={rep_tkp['t_count']} 2q={rep_tkp['cnot_count']} d={qc_tkp.depth()} {dt_tkp:.1f}ms ({eq_tkp})]"

        t0 = time.perf_counter()
        qc_qopt = transpile(qc_orig, basis_gates=["rz", "sx", "x", "cx"], optimization_level=3)
        qc_qk = lower_rz_circuit_to_ct(qc_qopt, eps)
        dt_qk = (time.perf_counter() - t0) * 1000.0
        t_qk, cx_qk, d_qk = metrics(qc_qk)
        eq_qk = check_equiv(qc_orig, qc_qk, nq)

        t0 = time.perf_counter()
        c_zx = zx.Circuit.from_qasm(qasm)
        g = c_zx.to_graph()
        zx.full_reduce(g)
        c_opt = zx.extract_circuit(g.copy()).to_basic_gates()
        qc_zx_pre = transpile(
            QuantumCircuit.from_qasm_str(c_opt.to_qasm()),
            basis_gates=["rz", "sx", "x", "h", "s", "sdg", "cx", "t", "tdg"],
            optimization_level=0,
        )
        qc_zx = lower_rz_circuit_to_ct(qc_zx_pre, eps)
        dt_zx = (time.perf_counter() - t0) * 1000.0
        t_zx, cx_zx, d_zx = metrics(qc_zx)
        eq_zx = check_equiv(qc_orig, qc_zx, nq)

        t0 = time.perf_counter()
        c_tk = circuit_from_qasm_str(qasm)
        FullPeepholeOptimise(allow_swaps=False).apply(c_tk)
        AutoRebase({OpType.Rz, OpType.SX, OpType.X, OpType.CX, OpType.H, OpType.S, OpType.Sdg, OpType.Z, OpType.Y, OpType.T, OpType.Tdg}).apply(c_tk)
        qc_tk_pre = QuantumCircuit.from_qasm_str(circuit_to_qasm_str(c_tk))
        qc_tk = lower_rz_circuit_to_ct(qc_tk_pre, eps)
        dt_tk = (time.perf_counter() - t0) * 1000.0
        t_tk, cx_tk, d_tk = metrics(qc_tk)
        eq_tk = check_equiv(qc_orig, qc_tk, nq)

        best_base_t = min(t_qk, t_zx, t_tk)
        best_base_cx = min(cx_qk, cx_zx, cx_tk)
        if t_qs < best_base_t:
            t_wins += 1
        elif t_qs <= best_base_t * 1.10:
            t_ties += 1
        else:
            t_losses += 1

        if cx_qs < best_base_cx:
            cx_wins += 1
        elif cx_qs <= best_base_cx * 1.10:
            cx_ties += 1
        else:
            cx_losses += 1

        print(
            f"{name:14s} | "
            f"QSynx: T={t_qs:5d} 2q={cx_qs:4d} d={d_qs:5d} {dt_qs:6.1f}ms ({eq_qs}){qs_note} | "
            f"Qiskit: T={t_qk:5d} 2q={cx_qk:4d} d={d_qk:5d} {dt_qk:6.1f}ms ({eq_qk}) | "
            f"PyZX: T={t_zx:5d} 2q={cx_zx:4d} d={d_zx:5d} {dt_zx:7.1f}ms ({eq_zx}) | "
            f"tket: T={t_tk:5d} 2q={cx_tk:4d} d={d_tk:5d} {dt_tk:6.1f}ms ({eq_tk})",
            flush=True,
        )

    print(f"Summary [{label}] (10% par bar): T wins={t_wins} ties={t_ties} losses={t_losses} | 2q wins={cx_wins} ties={cx_ties} losses={cx_losses}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--suite", choices=["all", "bench", "heldout", "other"], default="all")
    ap.add_argument("--eps", type=float, default=EPS)
    ap.add_argument("--qsynx-bin", type=Path, default=DEFAULT_QSYNX_BIN)
    ap.add_argument("--heldout-dir", type=Path, default=REPO_ROOT / "bench" / "heldout_circuits")
    args = ap.parse_args()

    if args.suite in ("all", "bench"):
        run_suite("15 Benchmark Circuits", sorted(glob.glob(str(REPO_ROOT / "bench" / "circuits" / "*.qasm"))), args.qsynx_bin, args.eps)
    with tempfile.TemporaryDirectory() as td:
        td_path = Path(td)
        if args.suite in ("all", "heldout"):
            h_paths = sorted(glob.glob(str(args.heldout_dir / "*.qasm"))) if args.heldout_dir.is_dir() else build_heldout_circuits(td_path / "heldout")
            run_suite("6 Held-Out Circuits", h_paths, args.qsynx_bin, args.eps)
        if args.suite in ("all", "other"):
            run_suite("5 Other-Family Circuits", build_other_family_circuits(td_path / "other"), args.qsynx_bin, args.eps)


if __name__ == "__main__":
    main()
