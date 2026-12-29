# qsynx

Developed by **QuantaLabs Private Limited** ([quantalabs.cc](https://quantalabs.cc) · [contact@quantalabs.cc](mailto:contact@quantalabs.cc)).

An open-source Clifford+T quantum circuit compiler (`OpenQASM 2.0/3.0 -> Clifford+T + JSON resource report`) written in Rust with Python bindings via PyO3/maturin, competitive on T-count on our test circuits, with an optional `tket` pre-pass for UCCSD.

> **Version & License**: `v0.1.0`, licensed under **Apache-2.0** ([LICENSE](LICENSE), [NOTICE](NOTICE)). See [SOURCES_AND_LICENSES.md](SOURCES_AND_LICENSES.md) for the full dependency, competitor, and patent audit.

## Architecture

- `qsynx-core`: Typed circuit IR (`Clifford1q`, `Cnot`, `T`, `Tdg`, `Rz`, `cregs`, terminal `measures`), structured `QsynxError` (no panics on bad input; `barrier` returns `UnsupportedFeature`), exact unitary verifier ($\le 10$ qubits), sampled statevector verifier ($11\text{–}20$ qubits), Heisenberg Clifford tableau verifier, pre-synthesis passes (`CancelInversesPass`, `Heisenberg3CnotPass`, `CommuteCliffordsPass`, `FusePhaseGadgetsPass`, `MergeSamePauliPass`), and `TDepthSchedulerPass`.
- `qsynx-io`: OpenQASM 2.0 and OpenQASM 3.0 parser (with arithmetic expressions, custom `gate` expansion, standard gate lowering, terminal `measure` preservation) and OpenQASM 2.0/3.0 emitters.
- `qsynx-synth`: `RotSynthesizer` trait wrapping Ross-Selinger `rsgridsynth`, exact $\pi/4$ recognition, exact small-$T$ ($\le 3T$) + ZYZ Euler 1q block compression, angle-conjugation memoization, and Rayon parallel batch synthesis.
- `qsynx-cli`: Command-line interface (`qsynx inspect`, `qsynx compile`, `qsynx verify`).
- `qsynx-py`: Python extension (`qsynx.compile(qasm_str, eps)` and `qsynx.verify(...)`) with PEP 561 type stubs (`__init__.pyi`, `py.typed`).

## Benchmark Results ($\epsilon = 10^{-3}$)

Compared against Qiskit `2.6.3` (`optimization_level=3` + `gridsynth_rz`), PyZX `0.10.7` (`full_reduce` + `gridsynth_rz`), and pytket `2.18.6` (`FullPeepholeOptimise(allow_swaps=False)` + `gridsynth_rz`) using a 10% par bar:

- **15 benchmark circuits** (`bench/circuits/`):
  - **T-count**: `1 win, 14 ties, 0 losses` (within 10% of the best baseline on all 15 circuits).
  - **2-qubit (CNOT) count**:
    - QSynx standalone: `0 wins, 12 ties, 3 losses` (`uccsd_4q`: 60 vs 31, `uccsd_8q`: 152 vs 84, `qft_30q`: 738 vs 630).
    - With optional `tket PauliSimp` on UCCSD: `uccsd_4q` drops to `30` CNOTs and `uccsd_8q` drops to `86` CNOTs (`1 win, 13 ties, 1 loss`).
    - On `qft_30q`, Qiskit `opt=2/3` (`630` CNOTs) drops 180 small `Rz` rotations (`sum(|θ|/2) = 9.17e-4`) before `gridsynth_rz`, exceeding the `1e-3` error budget; among baselines staying within `1e-3`, QSynx (`T=22927, 2q=738`) is lowest on both T-count and CNOTs.
- **6 held-out same-family circuits** (`heisenberg_5q`, `heisenberg_12q`, `ising_5q`, `qaoa_10q`, `qft_14q`, `uccsd_6q`):
  - **T-count**: `0 wins, 6 ties, 0 losses`.
  - **2-qubit (CNOT) count**: `0 wins, 5 ties, 1 loss` standalone (`uccsd_6q`: 80 vs 47); `1 win, 5 ties, 0 losses` with optional `tket PauliSimp` (`uccsd_6q`: 44 CNOTs).
- **5 other-family circuits** (`bv_8q`, `grover_4q`, `qv_6q`, `rand_6q`, `toffoli_5q`):
  - **T-count**: `1 win, 3 ties, 1 loss` (`qv_6q` Quantum Volume: `8322` vs Qiskit `6124`, ~36% more T gates).
  - **2-qubit (CNOT) count**: `1 win, 4 ties, 0 losses` (`toffoli_5q`: `30` vs `34`).

Reproduce the 4-tool comparison (including held-out and other-family circuits) with:

```bash
python bench/reproduce_4tool_comparison.py --suite all
```
- **Verification coverage**:
  - `<= 10q`: exact unitary verification (`err <= 4.61e-4`).
  - `11..=20q`: sampled statevector verification (including `qft_20q` and `qpe_20q` via `qsynx verify`).
  - `> 20q`: **`qft_30q` is unverified** (`verify` does not run dense/statevector simulation above 20 qubits for non-Clifford circuits).

## Limits

- **Connectivity**: Logical all-to-all connectivity only (no hardware topology routing/mapping).
- **Verification**: Exact unitary check up to 10 qubits; sampled statevector check for 11–20 qubits; circuits above 20 qubits (`qft_30q`) are unverified.
- **2-qubit optimization scope**: Includes an exact 3-CNOT rewrite for `XX+YY+ZZ` blocks (`Heisenberg3CnotPass`), but does not implement general 2-qubit KAK resynthesis (so random `SU(4)` circuits such as Quantum Volume `qv_6q` incur higher T-count than Qiskit) and does not reimplement Pauli-gadget resynthesis for UCCSD.
- **Unsupported QASM features**: `barrier` returns `QsynxError::UnsupportedFeature`.

## Optional `tket` Pre-Pass for UCCSD

For UCCSD-style circuits, `pytket.passes.PauliSimp` (`Apache-2.0`) can be run as an optional Python pre-pass before `qsynx.compile`, accepting the output only when equivalence holds, CNOT count decreases, and T-count stays within `1.10x` of standalone QSynx:

```python
from pytket import OpType
from pytket.passes import AutoRebase, PauliSimp
from pytket.qasm import circuit_from_qasm_str, circuit_to_qasm_str
import qsynx

c = circuit_from_qasm_str(qasm_in)
PauliSimp().apply(c)
AutoRebase({OpType.Rz, OpType.SX, OpType.X, OpType.CX, OpType.H, OpType.S, OpType.Sdg, OpType.Z, OpType.Y, OpType.T, OpType.Tdg}).apply(c)
qasm_tk, rep_tk = qsynx.compile(circuit_to_qasm_str(c), eps=1e-3)
```

*(Note: avoid `FullPeepholeOptimise(allow_swaps=True)` before `circuit_to_qasm_str`, as implicit qubit permutations are not emitted to OpenQASM 2.0.)*

## Usage

```bash
cargo build --release -p qsynx-cli
./target/release/qsynx inspect bench/circuits/qpe_10q.qasm
./target/release/qsynx compile bench/circuits/qpe_10q.qasm --eps 1e-3 -o out.qasm --report report.json
./target/release/qsynx verify bench/circuits/qpe_10q.qasm out.qasm --eps 1e-3
```

```bash
maturin build --release -m crates/qsynx-py/Cargo.toml
pip install --force-reinstall target/wheels/qsynx-*.whl
```

## Testing

```bash
cargo fmt --all -- --check
cargo clippy --workspace --exclude qsynx-py --all-targets -- -D warnings
cargo check -p qsynx-py --features extension-module
cargo test --workspace --exclude qsynx-py
pytest tests/test_python_api.py
```

## Credits

- **Ross–Selinger `gridsynth`**: `rsgridsynth` (`MIT`, Shun Yamamoto, Nobuyuki Yoshioka, and IBM), implementing Ross & Selinger (2014/2016), *Optimal ancilla-free Clifford+T approximation of z-rotations* (`arXiv:1403.2975`).
- **3-CNOT `XX+YY+ZZ` canonical form**: Vatan & Williams (2004), *Optimal quantum circuits for general two-qubit gates* (`arXiv:quant-ph/0308006`, Fig. 4).
- **Rust ecosystem**: `nalgebra` (`Apache-2.0`), `pyo3`, `serde`, `serde_json`, `rayon`, `clap`, `thiserror`, `num-complex`, `proptest` (`MIT OR Apache-2.0`).
- **Benchmarking & optional UCCSD pass**: `qiskit` (`Apache-2.0`), `pyzx` (`Apache-2.0`), `pytket` (`Apache-2.0`), `mqt.bench` (`MIT`).
