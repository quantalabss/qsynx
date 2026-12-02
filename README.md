# qsynx

An SDK-agnostic, fault-tolerant quantum circuit compiler written in Rust (`OpenQASM 2.0/3.0 -> optimized Clifford+T + JSON resource report`), with Python bindings via PyO3/maturin.

> **Status & License**: Private workspace (`All rights reserved, license TBD`).

## Architecture

- `qsynx-core`: Typed circuit IR (`Clifford1q`, `Cnot`, `T`, `Tdg`, `Rz`), structured `QsynxError` (no panics on bad input), exact unitary verifier ($\le 10$ qubits, phase-invariant operator norm), Heisenberg Clifford tableau verifier (arbitrary qubit counts), Phase 2 pre-synthesis rotation optimization passes (`CancelInversesPass`, `CommuteCliffordsPass`, `FusePhaseGadgetsPass`, `MergeSamePauliPass`), and Phase 4 commutation-aware `TDepthSchedulerPass`.
- `qsynx-io`: OpenQASM 2.0 and OpenQASM 3.0 parser (with arithmetic expressions, custom `gate` expansion, and standard gate lowering) and OpenQASM 2.0/3.0 emitters.
- `qsynx-synth`: `RotSynthesizer` trait wrapping Ross-Selinger `rsgridsynth`, exact $\pi/4$ recognition, exact small-$T$ ($\le 3T$) + ZYZ Euler 1q block compression, angle-conjugation memoization, and Rayon parallel batch synthesis.
- `qsynx-cli`: Command-line interface (`qsynx inspect`, `qsynx compile`, `qsynx verify`).
- `qsynx-py`: Python extension (`qsynx.compile(qasm_str, eps)` and `qsynx.verify(...)`) with PEP 561 type stubs (`__init__.pyi`, `py.typed`).

## CLI Usage

```bash
cargo build --release -p qsynx-cli
./target/release/qsynx --help
./target/release/qsynx inspect bench/circuits/qpe_10q.qasm
./target/release/qsynx compile bench/circuits/qpe_10q.qasm --eps 1e-5 -o out.qasm --report report.json
./target/release/qsynx verify bench/circuits/qpe_10q.qasm out.qasm --eps 1e-5
```

## Python Usage

```bash
maturin build --release -m crates/qsynx-py/Cargo.toml
pip install --force-reinstall target/wheels/qsynx-*.whl
```

```python
import json
import qsynx

qasm3, report_json = qsynx.compile(open("bench/circuits/ising_3q.qasm").read(), eps=1e-5)
report = json.loads(report_json)
assert qsynx.verify(open("bench/circuits/ising_3q.qasm").read(), qasm3, eps=1e-5)
```

## Testing & Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --exclude qsynx-py --all-targets -- -D warnings
cargo check -p qsynx-py --features extension-module
cargo test --workspace --exclude qsynx-py
pytest tests/test_python_api.py
```
