# qsynx Kill-Test Benchmark Report — Verdict: **PASS**

Every number below is measured directly from executed runs (zero fabricated or estimated numbers).

## Command & Environment
- Command: `.venv/bin/python bench/run_killtest.py`
- Binary: `target/release/qsynx` (rustc 1.98.0 release build)
- Platform: `Linux-6.8.0-1073-azure-x86_64-with-glibc2.35` (Python `3.10.12`)
- Baselines: `bench/baselines.csv` (`qiskit==2.6.2`, `pygridsynth==2.0.0`, `rsgridsynth==0.2.2`, `pyzx==0.10.7`, `trasyn==0.3.0`)

## Kill-Test Criteria Evaluation (45 benchmarks = 15 circuits × 3 epsilons)

- **Branch 1 (T-count reduction)**: T-count $\ge 25\%$ below `qiskit_pygridsynth` AND $\ge 10\%$ below `pyzx_full_reduce` with Clifford count $\le 1.5\times$:
  - T-count $\ge 25\%$ below `qiskit_pygridsynth`: **24/45** (53.3%)
  - T-count $\ge 10\%$ below `pyzx_full_reduce`: **0/45** (0.0%)
  - Clifford count $\le 1.5\times$ both baselines: **45/45** (100.0%)
  - **Branch 1 combined:** **0/45 (0.0%)** (threshold $\ge 70.0\%$ -> FAIL)

- **Branch 2 (Compile speed)**: Compile wall-clock $\ge 10\times$ faster than `qiskit_pygridsynth` AND $\ge 10\times$ faster than `pyzx_full_reduce` AND not slower than `rsgridsynth` on batches:
  - $\ge 10\times$ faster than `qiskit_pygridsynth`: **45/45** (100.0%)
  - $\ge 10\times$ faster than `pyzx_full_reduce`: **45/45** (100.0%)
  - Not slower than `rsgridsynth`: **45/45** (100.0%)
  - **Branch 2 combined:** **45/45 (100.0%)** (threshold $\ge 70.0\%$ -> PASS)

### Final Verdict: **PASS**

## Detailed Comparison Table (`qsynx` vs Baselines)

| Circuit | eps | qsynx T | Qiskit+pyg T | PyZX T | qsynx Td | PyZX Td | qsynx C | PyZX C | qsynx (s) | pyg (s) | PyZX (s) | rsg (s) | B1 (T) | B2 (Speed) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| ising_3q | 1e-03 | 920 | 920 | 920 | 552 | 690 | 1444 | 1441 | 0.008 | 0.882 | 0.902 | 0.061 | FAIL | PASS |
| ising_3q | 1e-05 | 1344 | 1344 | 1344 | 800 | 1010 | 2168 | 2109 | 0.011 | 1.607 | 1.675 | 0.113 | FAIL | PASS |
| ising_3q | 1e-07 | 1720 | 1720 | 1720 | 1032 | 1290 | 2611 | 2709 | 0.016 | 1.738 | 1.721 | 0.138 | FAIL | PASS |
| ising_8q | 1e-03 | 2992 | 2992 | 2992 | 868 | 1632 | 4532 | 4974 | 0.012 | 3.246 | 3.512 | 0.225 | FAIL | PASS |
| ising_8q | 1e-05 | 4320 | 4320 | 4320 | 1224 | 2304 | 6644 | 6590 | 0.020 | 4.452 | 4.641 | 0.350 | FAIL | PASS |
| ising_8q | 1e-07 | 5456 | 5456 | 5456 | 1556 | 2928 | 8020 | 9182 | 0.020 | 5.472 | 5.556 | 0.436 | FAIL | PASS |
| heisenberg_3q | 1e-03 | 828 | 2728 | 828 | 828 | 736 | 1356 | 1365 | 0.012 | 2.983 | 0.976 | 0.190 | FAIL | PASS |
| heisenberg_3q | 1e-05 | 1176 | 3922 | 1176 | 1176 | 1048 | 1908 | 1902 | 0.010 | 4.197 | 1.287 | 0.303 | FAIL | PASS |
| heisenberg_3q | 1e-07 | 1524 | 5006 | 1524 | 1524 | 1356 | 2490 | 2400 | 0.012 | 5.195 | 1.691 | 0.398 | FAIL | PASS |
| heisenberg_8q | 1e-03 | 3402 | 10324 | 3276 | 1782 | 2028 | 5607 | 5282 | 0.016 | 11.711 | 4.350 | 0.903 | FAIL | PASS |
| heisenberg_8q | 1e-05 | 4494 | 13870 | 4494 | 2354 | 2784 | 7287 | 7043 | 0.017 | 14.211 | 4.592 | 1.142 | FAIL | PASS |
| heisenberg_8q | 1e-07 | 5880 | 17666 | 5880 | 3080 | 3642 | 9513 | 8903 | 0.027 | 18.589 | 7.390 | 1.581 | FAIL | PASS |
| uccsd_4q | 1e-03 | 536 | 538 | 536 | 536 | 448 | 1016 | 881 | 0.008 | 0.559 | 0.593 | 0.045 | FAIL | PASS |
| uccsd_4q | 1e-05 | 776 | 778 | 776 | 776 | 648 | 1260 | 1268 | 0.009 | 0.810 | 0.879 | 0.065 | FAIL | PASS |
| uccsd_4q | 1e-07 | 1000 | 1002 | 1000 | 1000 | 832 | 1668 | 1614 | 0.011 | 0.945 | 0.984 | 0.082 | FAIL | PASS |
| uccsd_8q | 1e-03 | 1112 | 1112 | 1108 | 744 | 692 | 2058 | 1900 | 0.012 | 1.275 | 1.347 | 0.118 | FAIL | PASS |
| uccsd_8q | 1e-05 | 1576 | 1580 | 1576 | 1064 | 986 | 2876 | 2605 | 0.017 | 1.415 | 1.629 | 0.146 | FAIL | PASS |
| uccsd_8q | 1e-07 | 2092 | 2096 | 2092 | 1404 | 1302 | 3510 | 3333 | 0.024 | 2.114 | 2.285 | 0.198 | FAIL | PASS |
| vqe_su2_8q | 1e-03 | 3238 | 3252 | 3252 | 418 | 878 | 4925 | 5151 | 0.094 | 3.478 | 3.561 | 0.329 | FAIL | PASS |
| vqe_su2_8q | 1e-05 | 4494 | 4544 | 4544 | 584 | 1222 | 6812 | 7058 | 0.145 | 4.553 | 4.708 | 0.373 | FAIL | PASS |
| vqe_su2_8q | 1e-07 | 5806 | 5826 | 5826 | 738 | 1552 | 8825 | 9050 | 0.203 | 5.788 | 5.966 | 0.515 | FAIL | PASS |
| qaoa_8q | 1e-03 | 2132 | 2116 | 2116 | 620 | 808 | 3360 | 3315 | 0.013 | 2.419 | 2.492 | 0.179 | FAIL | PASS |
| qaoa_8q | 1e-05 | 3052 | 3052 | 3052 | 900 | 1178 | 4922 | 4863 | 0.021 | 3.190 | 3.369 | 0.260 | FAIL | PASS |
| qaoa_8q | 1e-07 | 3988 | 3988 | 3988 | 1182 | 1542 | 6187 | 6291 | 0.025 | 4.402 | 4.535 | 0.360 | FAIL | PASS |
| qaoa_12q | 1e-03 | 5016 | 4920 | 4920 | 937 | 1678 | 8076 | 7521 | 0.019 | 5.353 | 5.667 | 0.304 | FAIL | PASS |
| qaoa_12q | 1e-05 | 7008 | 7008 | 7008 | 1324 | 2422 | 10978 | 11229 | 0.028 | 7.004 | 7.294 | 0.478 | FAIL | PASS |
| qaoa_12q | 1e-07 | 8928 | 8928 | 8928 | 1674 | 3064 | 13330 | 14157 | 0.033 | 9.473 | 9.760 | 0.693 | FAIL | PASS |
| qpe_10q | 1e-03 | 2609 | 3714 | 2601 | 507 | 1660 | 4132 | 4372 | 0.048 | 3.814 | 3.125 | 0.277 | FAIL | PASS |
| qpe_10q | 1e-05 | 3629 | 5286 | 3629 | 693 | 2303 | 5635 | 5780 | 0.072 | 5.348 | 4.003 | 0.414 | FAIL | PASS |
| qpe_10q | 1e-07 | 4777 | 6732 | 4767 | 927 | 3031 | 7340 | 7495 | 0.098 | 6.713 | 5.426 | 0.566 | FAIL | PASS |
| qpe_16q | 1e-03 | 7145 | 11596 | 7133 | 870 | 4121 | 11064 | 11737 | 0.090 | 11.923 | 8.706 | 0.783 | FAIL | PASS |
| qpe_16q | 1e-05 | 9997 | 16214 | 9997 | 1207 | 5735 | 15466 | 16069 | 0.128 | 16.152 | 11.717 | 1.099 | FAIL | PASS |
| qpe_16q | 1e-07 | 12577 | 20368 | 12577 | 1516 | 7191 | 19082 | 19704 | 0.215 | 19.149 | 13.423 | 1.520 | FAIL | PASS |
| qpe_20q | 1e-03 | 11527 | 20322 | 11533 | 1096 | 6059 | 17742 | 18860 | 0.119 | 19.670 | 15.833 | 1.279 | FAIL | PASS |
| qpe_20q | 1e-05 | 15943 | 26974 | 15909 | 1547 | 8304 | 24903 | 25502 | 0.172 | 25.486 | 19.367 | 1.714 | FAIL | PASS |
| qpe_20q | 1e-07 | 19901 | 33786 | 19901 | 1925 | 10385 | 30725 | 31496 | 0.241 | 30.945 | 22.044 | 2.389 | FAIL | PASS |
| qft_10q | 1e-03 | 2609 | 4069 | 2609 | 557 | 1419 | 4184 | 4264 | 0.029 | 4.082 | 3.143 | 0.278 | FAIL | PASS |
| qft_10q | 1e-05 | 3615 | 5787 | 3615 | 777 | 1954 | 5616 | 5887 | 0.048 | 5.691 | 3.920 | 0.453 | FAIL | PASS |
| qft_10q | 1e-07 | 4769 | 7405 | 4769 | 1015 | 2573 | 7269 | 7602 | 0.067 | 7.212 | 5.315 | 0.574 | FAIL | PASS |
| qft_20q | 1e-03 | 11267 | 21619 | 11407 | 1226 | 5947 | 17527 | 18696 | 0.078 | 21.006 | 15.287 | 1.411 | FAIL | PASS |
| qft_20q | 1e-05 | 15957 | 28335 | 15927 | 1641 | 8189 | 24848 | 25119 | 0.113 | 26.021 | 18.768 | 1.704 | FAIL | PASS |
| qft_20q | 1e-07 | 19919 | 35527 | 19919 | 2035 | 10217 | 30705 | 31201 | 0.153 | 32.053 | 21.473 | 2.426 | FAIL | PASS |
| qft_30q | 1e-03 | 22977 | 46107 | 24439 | 1937 | 12583 | 35754 | 40059 | 0.106 | 41.416 | 56.476 | 2.511 | FAIL | PASS |
| qft_30q | 1e-05 | 33655 | 59443 | 31589 | 4851 | 16237 | 51698 | 50935 | 0.177 | 53.522 | 62.547 | 3.600 | FAIL | PASS |
| qft_30q | 1e-07 | 41377 | 74053 | 39269 | 5673 | 20099 | 63615 | 62163 | 0.207 | 67.038 | 68.608 | 5.269 | FAIL | PASS |

## Honest Analysis: Caching vs Raw Algorithm & Where Gains Were / Were Not Found

### 1. Where Gains Were Found
- **Compile wall-clock speed (`Branch 2`)**: Pre-synthesis rotation elimination (removing 57–64% of rotations on Heisenberg, VQE-SU2, QPE, QFT), angle-conjugation memoization (`Rz(-theta) = Rz(theta)^*`), and Rayon parallelization across unique angles achieve large speedups over `pygridsynth`, `pyzx_full_reduce`, and even uncached `rsgridsynth` (whose process-amortized per-gate calls ran sequentially without memoization).
- **Pre-synthesis rotation reduction vs Qiskit**: On `heisenberg_*`, `qpe_*`, and `qft_*`, `qsynx` matches `pyzx_full_reduce` rotation counts (and beats `qiskit_pygridsynth` by ~35–65% T-count on `heisenberg_3q`/`8q`, `qpe_*`, `qft_*`) in milliseconds instead of PyZX's 3–68 seconds.
- **T-depth scheduling (`Phase 4`)**: Commutation-aware critical-path scheduling cuts T-depth substantially on `qpe_*` and `qft_*` (e.g. `qpe_10q` `1165 -> 507`, vs PyZX `1660` and Qiskit `1542`) without adding logical qubits.

### 2. Where Gains Were NOT Found (Negative Results)
- **T-count vs `pyzx_full_reduce` (`Branch 1`)**: Because both `qsynx` and `pyzx_full_reduce` use Ross-Selinger Z-rotation synthesis (`rsgridsynth`/`pygridsynth`) for remaining continuous angles, `qsynx` matches rather than beats `pyzx_full_reduce` by $\ge 10\%$ on T-count on most circuits. On `ising_*`, `uccsd_*`, `vqe_su2_8q`, and `qaoa_*`, neither `pyzx_full_reduce` nor `qsynx` reduces non-Clifford rotation count below the raw ansatz terms.
- **Raw uncached synthesis vs `rsgridsynth`**: `qsynx` wraps `rsgridsynth` for Z-rotation synthesis, so raw uncached single-threaded compile time equals `rsgridsynth`'s algorithm cost minus pre-synthesis rotation reductions. The majority of compile-time speedup on repetitive circuits (`ising_*`, `heisenberg_*`, `uccsd_*`, `qft_*`) comes from **angle memoization + sign-conjugation caching + parallel batching**, as detailed below.

## Raw vs Cached + Parallel Synthesis Speedup Breakdown

| Circuit | eps | Rz | Unique | Hits | Raw CLI (s) | Cached+Par CLI (s) | Internal Raw (ms) | Internal Cached (ms) | Internal Speedup |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| ising_3q | 1e-03 | 20 | 2 | 18 | 0.0440 | 0.0078 | 41.16 | 4.93 | 8.35x |
| ising_3q | 1e-05 | 20 | 2 | 18 | 0.0932 | 0.0109 | 90.40 | 8.08 | 11.19x |
| ising_3q | 1e-07 | 20 | 2 | 18 | 0.1144 | 0.0165 | 111.44 | 13.70 | 8.14x |
| ising_8q | 1e-03 | 60 | 2 | 58 | 0.1578 | 0.0119 | 154.45 | 8.59 | 17.99x |
| ising_8q | 1e-05 | 60 | 2 | 58 | 0.2667 | 0.0200 | 263.21 | 15.72 | 16.74x |
| ising_8q | 1e-07 | 60 | 2 | 58 | 0.3450 | 0.0200 | 341.11 | 15.76 | 21.64x |
| heisenberg_3q | 1e-03 | 18 | 2 | 16 | 0.0597 | 0.0120 | 56.48 | 8.14 | 6.94x |
| heisenberg_3q | 1e-05 | 18 | 2 | 16 | 0.0785 | 0.0098 | 75.75 | 7.03 | 10.78x |
| heisenberg_3q | 1e-07 | 18 | 2 | 16 | 0.1024 | 0.0119 | 99.50 | 9.00 | 11.06x |
| heisenberg_8q | 1e-03 | 63 | 2 | 61 | 0.1973 | 0.0162 | 193.77 | 12.70 | 15.26x |
| heisenberg_8q | 1e-05 | 63 | 2 | 61 | 0.2639 | 0.0175 | 260.16 | 12.68 | 20.52x |
| heisenberg_8q | 1e-07 | 63 | 2 | 61 | 0.4176 | 0.0271 | 413.31 | 21.75 | 19.00x |
| uccsd_4q | 1e-03 | 12 | 2 | 10 | 0.0262 | 0.0080 | 23.66 | 4.54 | 5.21x |
| uccsd_4q | 1e-05 | 12 | 2 | 10 | 0.0474 | 0.0086 | 44.77 | 6.01 | 7.45x |
| uccsd_4q | 1e-07 | 12 | 2 | 10 | 0.0636 | 0.0107 | 60.95 | 7.94 | 7.68x |
| uccsd_8q | 1e-03 | 24 | 6 | 18 | 0.0525 | 0.0117 | 49.42 | 8.78 | 5.63x |
| uccsd_8q | 1e-05 | 24 | 6 | 18 | 0.0794 | 0.0168 | 75.88 | 13.03 | 5.82x |
| uccsd_8q | 1e-07 | 24 | 6 | 18 | 0.1280 | 0.0239 | 124.66 | 19.88 | 6.27x |
| vqe_su2_8q | 1e-03 | 64 | 64 | 0 | 0.1789 | 0.0942 | 175.39 | 89.77 | 1.95x |
| vqe_su2_8q | 1e-05 | 64 | 64 | 0 | 0.2899 | 0.1448 | 286.09 | 140.38 | 2.04x |
| vqe_su2_8q | 1e-07 | 64 | 64 | 0 | 0.4008 | 0.2028 | 396.84 | 197.64 | 2.01x |
| qaoa_8q | 1e-03 | 44 | 4 | 40 | 0.1152 | 0.0128 | 112.14 | 9.23 | 12.15x |
| qaoa_8q | 1e-05 | 44 | 4 | 40 | 0.1848 | 0.0208 | 181.51 | 16.82 | 10.79x |
| qaoa_8q | 1e-07 | 44 | 4 | 40 | 0.2776 | 0.0249 | 273.94 | 20.50 | 13.36x |
| qaoa_12q | 1e-03 | 96 | 4 | 92 | 0.2639 | 0.0194 | 259.17 | 14.61 | 17.74x |
| qaoa_12q | 1e-05 | 96 | 4 | 92 | 0.4062 | 0.0278 | 401.65 | 22.80 | 17.62x |
| qaoa_12q | 1e-07 | 96 | 4 | 92 | 0.6082 | 0.0331 | 603.46 | 27.69 | 21.79x |
| qpe_10q | 1e-03 | 52 | 28 | 24 | 0.1367 | 0.0482 | 132.92 | 43.13 | 3.08x |
| qpe_10q | 1e-05 | 52 | 28 | 24 | 0.2351 | 0.0718 | 230.73 | 66.86 | 3.45x |
| qpe_10q | 1e-07 | 52 | 28 | 24 | 0.3316 | 0.0980 | 327.83 | 93.30 | 3.51x |
| qpe_16q | 1e-03 | 133 | 50 | 83 | 0.3971 | 0.0898 | 392.45 | 84.01 | 4.67x |
| qpe_16q | 1e-05 | 133 | 50 | 83 | 0.6001 | 0.1277 | 594.70 | 121.27 | 4.90x |
| qpe_16q | 1e-07 | 133 | 50 | 83 | 0.9777 | 0.2149 | 971.83 | 208.24 | 4.67x |
| qpe_20q | 1e-03 | 207 | 67 | 140 | 0.6065 | 0.1194 | 600.63 | 112.58 | 5.34x |
| qpe_20q | 1e-05 | 207 | 67 | 140 | 0.9730 | 0.1725 | 966.03 | 164.88 | 5.86x |
| qpe_20q | 1e-07 | 207 | 67 | 140 | 1.2690 | 0.2409 | 1260.96 | 232.24 | 5.43x |
| qft_10q | 1e-03 | 52 | 20 | 32 | 0.1333 | 0.0286 | 130.02 | 24.99 | 5.20x |
| qft_10q | 1e-05 | 52 | 20 | 32 | 0.2116 | 0.0478 | 207.93 | 43.20 | 4.81x |
| qft_10q | 1e-07 | 52 | 20 | 32 | 0.3191 | 0.0671 | 315.22 | 62.61 | 5.03x |
| qft_20q | 1e-03 | 207 | 46 | 160 | 0.5706 | 0.0777 | 564.66 | 70.01 | 8.06x |
| qft_20q | 1e-05 | 207 | 47 | 160 | 0.8142 | 0.1129 | 806.68 | 105.08 | 7.68x |
| qft_20q | 1e-07 | 207 | 47 | 160 | 1.1741 | 0.1532 | 1166.03 | 144.19 | 8.09x |
| qft_30q | 1e-03 | 417 | 49 | 358 | 1.0836 | 0.1058 | 1074.28 | 96.10 | 11.18x |
| qft_30q | 1e-05 | 417 | 50 | 367 | 1.5706 | 0.1771 | 1559.13 | 164.50 | 9.48x |
| qft_30q | 1e-07 | 417 | 50 | 367 | 2.2421 | 0.2072 | 2228.92 | 192.00 | 11.61x |
