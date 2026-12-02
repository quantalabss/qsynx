# Phase 2 Pre-Synthesis Optimization — Rotation Removal Report

Measured by `cargo test -p qsynx-io --test bench_pass_tests --offline -- --nocapture` (all 9 circuits with $\le 10$ qubits passed exact unitary verification after every individual pass and after the full fixed-point pipeline).

| Circuit | Raw `Rz` | After `CancelInverses` | After `CommuteCliffords` | After `FusePhaseGadgets` | After `MergeSamePauli` | Final `Rz` | Total `Rz` Removed |
|---|---:|---:|---:|---:|---:|---:|---:|
| `ising_3q` | 20 | 20 | 20 | 20 | 20 | 20 | 0 |
| `ising_8q` | 60 | 60 | 60 | 60 | 60 | 60 | 0 |
| `heisenberg_3q` | 42 | 18 | 18 | 18 | 18 | 18 | 24 |
| `heisenberg_8q` | 147 | 63 | 63 | 63 | 63 | 63 | 84 |
| `uccsd_4q` | 12 | 12 | 12 | 12 | 12 | 12 | 0 |
| `uccsd_8q` | 24 | 24 | 24 | 24 | 24 | 24 | 0 |
| `vqe_su2_8q` | 160 | 64 | 64 | 64 | 64 | 64 | 96 |
| `qaoa_8q` | 44 | 44 | 44 | 44 | 44 | 44 | 0 |
| `qaoa_12q` | 96 | 96 | 96 | 96 | 96 | 96 | 0 |
| `qpe_10q` | 135 | 127 | 99 | 80 | 52 | 52 | 83 |
| `qpe_16q` | 360 | 346 | 255 | 224 | 133 | 133 | 227 |
| `qpe_20q` | 570 | 552 | 399 | 360 | 207 | 207 | 363 |
| `qft_10q` | 135 | 135 | 135 | 80 | 52 | 52 | 83 |
| `qft_20q` | 570 | 570 | 570 | 360 | 207 | 207 | 363 |
| `qft_30q` | 1170 | 1170 | 1170 | 750 | 417 | 417 | 753 |

## Observations
- **`heisenberg_3q`/`8q` & `vqe_su2_8q`**: `CancelInversesPass` (using the exact 24-element 1q Clifford canonicalizer + `Rz` commutation/merging) removes `57%` (`42 -> 18`, `147 -> 63`) on Heisenberg (matching `pyzx_full_reduce` and outperforming Qiskit `opt_level=2`'s `55`/`185`) and `60%` (`160 -> 64`) on `vqe_su2_8q`.
- **`qpe_*` & `qft_*`**: All four passes contribute (`CancelInverses` -> `CommuteCliffords` -> `FusePhaseGadgets` -> `MergeSamePauli` Heisenberg phase teleportation), reducing `qpe_20q` (`570 -> 207`) and `qft_20q` (`570 -> 207`) identically to `pyzx_full_reduce` without altering the CNOT backbone, and reducing `qft_30q` from `1170 -> 417`.
- **`ising_*`, `uccsd_*`, `qaoa_*`**: Individual Trotter/ansatz Pauli terms have distinct Pauli supports or non-commuting intervening terms, so rotation count remains unchanged (honest negative result for rotation merging on these families).
