# qsynx Phase 0 Baseline Benchmark Results

Generated strictly from measured runs (no fabricated or estimated metrics).

## Environment & Pinned Versions
- Command: `bench/run_baselines.py (qft_30q timeout=180s)`
- Python: `3.10.12` on `Linux-6.8.0-1073-azure-x86_64-with-glibc2.35`
- `qiskit`: `2.6.2` (Apache-2.0)
- `pygridsynth`: `2.0.0` (MIT)
- `rsgridsynth`: `0.2.2` (MIT)
- `pyzx`: `0.10.7` (Apache-2.0)
- `trasyn`: `0.3.0` (MIT)

## Benchmark Table

| Circuit | Qubits | eps | Tool | T-count | T-depth | Clifford | Time (s) | Error | Error Kind | Status | Notes |
|---|---:|---:|---|---:|---:|---:|---:|---:|---|---|---|
| ising_3q | 3 | 1e-03 | qiskit_sk | 53124 | 32156 | 42388 | 0.124 | 2.848e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=20 |
| ising_3q | 3 | 1e-03 | qiskit_pygridsynth | 920 | 552 | 1512 | 0.882 | 1.928e-04 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-05 |
| ising_3q | 3 | 1e-03 | rsgridsynth | 920 | 552 | 1500 | 0.061 | 2.116e-04 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-05 |
| ising_3q | 3 | 1e-03 | pyzx_full_reduce | 920 | 690 | 1441 | 0.902 | 3.039e-04 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-05 |
| ising_3q | 3 | 1e-03 | trasyn | 388 | 236 | 576 | 6.820 | 1.133e-01 | exact_unitary | PRECISION_NOT_REACHED | budget=[10, 10],uniq_u3=2 |
| ising_3q | 3 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| ising_3q | 3 | 1e-05 | qiskit_sk | 256068 | 150972 | 207676 | 0.491 | 1.207e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=20 |
| ising_3q | 3 | 1e-05 | qiskit_pygridsynth | 1344 | 800 | 2088 | 1.607 | 2.643e-06 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-07 |
| ising_3q | 3 | 1e-05 | rsgridsynth | 1344 | 800 | 2084 | 0.113 | 2.321e-06 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-07 |
| ising_3q | 3 | 1e-05 | pyzx_full_reduce | 1344 | 1010 | 2109 | 1.675 | 1.165e-06 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-07 |
| ising_3q | 3 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| ising_3q | 3 | 1e-07 | qiskit_sk | 1281116 | 755364 | 1046780 | 2.715 | 8.797e-07 | exact_unitary | PRECISION_NOT_REACHED | deg=6,n_u3=20 |
| ising_3q | 3 | 1e-07 | qiskit_pygridsynth | 1720 | 1032 | 2516 | 1.738 | 2.856e-08 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-09 |
| ising_3q | 3 | 1e-07 | rsgridsynth | 1720 | 1032 | 2668 | 0.138 | 3.162e-08 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-09 |
| ising_3q | 3 | 1e-07 | pyzx_full_reduce | 1720 | 1290 | 2709 | 1.721 | 2.178e-08 | exact_unitary | OK | n_rz=20,eps_gate=5.00e-09 |
| ising_8q | 8 | 1e-03 | qiskit_sk | 159724 | 45701 | 127888 | 0.349 | 7.432e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=60 |
| ising_8q | 8 | 1e-03 | qiskit_pygridsynth | 2992 | 868 | 4928 | 3.246 | 2.885e-04 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-05 |
| ising_8q | 8 | 1e-03 | rsgridsynth | 2992 | 868 | 4792 | 0.225 | 2.128e-04 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-05 |
| ising_8q | 8 | 1e-03 | pyzx_full_reduce | 2992 | 1632 | 4974 | 3.512 | 1.862e-04 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-05 |
| ising_8q | 8 | 1e-03 | trasyn | 1168 | 336 | 1640 | 6.641 | 3.046e-01 | exact_unitary | PRECISION_NOT_REACHED | budget=[10, 10],uniq_u3=2 |
| ising_8q | 8 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| ising_8q | 8 | 1e-05 | qiskit_sk | 764868 | 212487 | 620256 | 1.553 | 2.882e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=60 |
| ising_8q | 8 | 1e-05 | qiskit_pygridsynth | 4320 | 1224 | 6728 | 4.452 | 2.160e-06 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-07 |
| ising_8q | 8 | 1e-05 | rsgridsynth | 4320 | 1224 | 6728 | 0.350 | 2.101e-06 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-07 |
| ising_8q | 8 | 1e-05 | pyzx_full_reduce | 4320 | 2304 | 6590 | 4.641 | 2.632e-06 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-07 |
| ising_8q | 8 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| ising_8q | 8 | 1e-07 | qiskit_sk | 3826716 | 1063169 | 3128680 | 8.454 | 2.296e-06 | exact_unitary | PRECISION_NOT_REACHED | deg=6,n_u3=60 |
| ising_8q | 8 | 1e-07 | qiskit_pygridsynth | 5456 | 1556 | 8404 | 5.472 | 1.888e-08 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-09 |
| ising_8q | 8 | 1e-07 | rsgridsynth | 5456 | 1556 | 8348 | 0.436 | 1.421e-08 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-09 |
| ising_8q | 8 | 1e-07 | pyzx_full_reduce | 5456 | 2928 | 9182 | 5.556 | 7.491e-09 | exact_unitary | OK | n_rz=60,eps_gate=1.67e-09 |
| heisenberg_3q | 3 | 1e-03 | qiskit_sk | 67496 | 40843 | 54995 | 0.184 | 4.650e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=38 |
| heisenberg_3q | 3 | 1e-03 | qiskit_pygridsynth | 2728 | 1910 | 4422 | 2.983 | 1.087e-04 | exact_unitary | OK | n_rz=55,eps_gate=1.82e-05 |
| heisenberg_3q | 3 | 1e-03 | rsgridsynth | 2728 | 1910 | 4279 | 0.190 | 7.167e-05 | exact_unitary | OK | n_rz=55,eps_gate=1.82e-05 |
| heisenberg_3q | 3 | 1e-03 | pyzx_full_reduce | 828 | 736 | 1365 | 0.976 | 1.172e-04 | exact_unitary | OK | n_rz=18,eps_gate=5.56e-05 |
| heisenberg_3q | 3 | 1e-03 | trasyn | 492 | 298 | 795 | 54.559 | 6.590e-02 | exact_unitary | PRECISION_NOT_REACHED | budget=[10, 10],uniq_u3=16 |
| heisenberg_3q | 3 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| heisenberg_3q | 3 | 1e-05 | qiskit_sk | 335274 | 205527 | 274355 | 0.659 | 1.426e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=38 |
| heisenberg_3q | 3 | 1e-05 | qiskit_pygridsynth | 3922 | 2782 | 6156 | 4.197 | 8.805e-07 | exact_unitary | OK | n_rz=55,eps_gate=1.82e-07 |
| heisenberg_3q | 3 | 1e-05 | rsgridsynth | 3924 | 2782 | 6062 | 0.303 | 8.981e-07 | exact_unitary | OK | n_rz=55,eps_gate=1.82e-07 |
| heisenberg_3q | 3 | 1e-05 | pyzx_full_reduce | 1176 | 1048 | 1902 | 1.287 | 1.732e-06 | exact_unitary | OK | n_rz=18,eps_gate=5.56e-07 |
| heisenberg_3q | 3 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| heisenberg_3q | 3 | 1e-07 | qiskit_sk | 1621788 | 982109 | 1320139 | 3.514 | 7.445e-07 | exact_unitary | PRECISION_NOT_REACHED | deg=6,n_u3=38 |
| heisenberg_3q | 3 | 1e-07 | qiskit_pygridsynth | 5006 | 3532 | 7736 | 5.195 | 9.711e-09 | exact_unitary | OK | n_rz=55,eps_gate=1.82e-09 |
| heisenberg_3q | 3 | 1e-07 | rsgridsynth | 5006 | 3532 | 7832 | 0.398 | 6.458e-09 | exact_unitary | OK | n_rz=55,eps_gate=1.82e-09 |
| heisenberg_3q | 3 | 1e-07 | pyzx_full_reduce | 1524 | 1356 | 2400 | 1.691 | 1.573e-08 | exact_unitary | OK | n_rz=18,eps_gate=5.56e-09 |
| heisenberg_8q | 8 | 1e-03 | qiskit_sk | 218306 | 70350 | 178658 | 0.461 | 1.372e-02 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=133 |
| heisenberg_8q | 8 | 1e-03 | qiskit_pygridsynth | 10324 | 3835 | 16066 | 11.711 | 8.461e-05 | exact_unitary | OK | n_rz=185,eps_gate=5.41e-06 |
| heisenberg_8q | 8 | 1e-03 | rsgridsynth | 10324 | 3835 | 15927 | 0.903 | 1.015e-04 | exact_unitary | OK | n_rz=185,eps_gate=5.41e-06 |
| heisenberg_8q | 8 | 1e-03 | pyzx_full_reduce | 3276 | 2028 | 5282 | 4.350 | 1.516e-04 | exact_unitary | OK | n_rz=63,eps_gate=1.59e-05 |
| heisenberg_8q | 8 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| heisenberg_8q | 8 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| heisenberg_8q | 8 | 1e-05 | qiskit_sk | 1090814 | 356862 | 891662 | 2.163 | 4.347e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=133 |
| heisenberg_8q | 8 | 1e-05 | qiskit_pygridsynth | 13870 | 5123 | 21284 | 14.211 | 6.964e-07 | exact_unitary | OK | n_rz=185,eps_gate=5.41e-08 |
| heisenberg_8q | 8 | 1e-05 | rsgridsynth | 13870 | 5123 | 21784 | 1.142 | 8.188e-07 | exact_unitary | OK | n_rz=185,eps_gate=5.41e-08 |
| heisenberg_8q | 8 | 1e-05 | pyzx_full_reduce | 4494 | 2784 | 7043 | 4.592 | 1.271e-06 | exact_unitary | OK | n_rz=63,eps_gate=1.59e-07 |
| heisenberg_8q | 8 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| heisenberg_8q | 8 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=133,est_gates=41562500 |
| heisenberg_8q | 8 | 1e-07 | qiskit_pygridsynth | 17666 | 6545 | 27242 | 18.589 | 7.164e-09 | exact_unitary | OK | n_rz=185,eps_gate=5.41e-10 |
| heisenberg_8q | 8 | 1e-07 | rsgridsynth | 17666 | 6545 | 27660 | 1.581 | 1.008e-08 | exact_unitary | OK | n_rz=185,eps_gate=5.41e-10 |
| heisenberg_8q | 8 | 1e-07 | pyzx_full_reduce | 5880 | 3642 | 8903 | 7.390 | 1.163e-08 | exact_unitary | OK | n_rz=63,eps_gate=1.59e-09 |
| uccsd_4q | 4 | 1e-03 | qiskit_sk | 62164 | 46338 | 50391 | 0.170 | 4.555e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=62 |
| uccsd_4q | 4 | 1e-03 | qiskit_pygridsynth | 538 | 538 | 981 | 0.559 | 2.579e-04 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-05 |
| uccsd_4q | 4 | 1e-03 | rsgridsynth | 538 | 538 | 1017 | 0.045 | 2.674e-04 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-05 |
| uccsd_4q | 4 | 1e-03 | pyzx_full_reduce | 536 | 448 | 881 | 0.593 | 2.561e-04 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-05 |
| uccsd_4q | 4 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| uccsd_4q | 4 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| uccsd_4q | 4 | 1e-05 | qiskit_sk | 305106 | 225646 | 248367 | 0.605 | 1.413e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=62 |
| uccsd_4q | 4 | 1e-05 | qiskit_pygridsynth | 778 | 778 | 1355 | 0.810 | 1.928e-06 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-07 |
| uccsd_4q | 4 | 1e-05 | rsgridsynth | 778 | 778 | 1359 | 0.065 | 1.995e-06 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-07 |
| uccsd_4q | 4 | 1e-05 | pyzx_full_reduce | 776 | 648 | 1268 | 0.879 | 1.341e-06 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-07 |
| uccsd_4q | 4 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| uccsd_4q | 4 | 1e-07 | qiskit_sk | 1484782 | 1102894 | 1208805 | 3.038 | 7.774e-07 | exact_unitary | PRECISION_NOT_REACHED | deg=6,n_u3=62 |
| uccsd_4q | 4 | 1e-07 | qiskit_pygridsynth | 1002 | 1002 | 1705 | 0.945 | 1.946e-08 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-09 |
| uccsd_4q | 4 | 1e-07 | rsgridsynth | 1002 | 1002 | 1701 | 0.082 | 1.864e-08 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-09 |
| uccsd_4q | 4 | 1e-07 | pyzx_full_reduce | 1000 | 832 | 1614 | 0.984 | 1.936e-08 | exact_unitary | OK | n_rz=12,eps_gate=8.33e-09 |
| uccsd_8q | 8 | 1e-03 | qiskit_sk | 124640 | 57789 | 100601 | 0.282 | 7.518e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=118 |
| uccsd_8q | 8 | 1e-03 | qiskit_pygridsynth | 1112 | 742 | 2117 | 1.275 | 2.250e-04 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-05 |
| uccsd_8q | 8 | 1e-03 | rsgridsynth | 1112 | 742 | 2134 | 0.118 | 2.085e-04 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-05 |
| uccsd_8q | 8 | 1e-03 | pyzx_full_reduce | 1108 | 692 | 1900 | 1.347 | 1.979e-04 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-05 |
| uccsd_8q | 8 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| uccsd_8q | 8 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| uccsd_8q | 8 | 1e-05 | qiskit_sk | 601078 | 274517 | 490083 | 1.206 | 2.701e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=118 |
| uccsd_8q | 8 | 1e-05 | qiskit_pygridsynth | 1580 | 1066 | 2834 | 1.415 | 2.478e-06 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-07 |
| uccsd_8q | 8 | 1e-05 | rsgridsynth | 1580 | 1066 | 2870 | 0.146 | 2.475e-06 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-07 |
| uccsd_8q | 8 | 1e-05 | pyzx_full_reduce | 1576 | 986 | 2605 | 1.629 | 2.324e-06 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-07 |
| uccsd_8q | 8 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| uccsd_8q | 8 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=118,est_gates=36875000 |
| uccsd_8q | 8 | 1e-07 | qiskit_pygridsynth | 2096 | 1406 | 3595 | 2.114 | 2.479e-08 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-09 |
| uccsd_8q | 8 | 1e-07 | rsgridsynth | 2096 | 1406 | 3577 | 0.198 | 2.357e-08 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-09 |
| uccsd_8q | 8 | 1e-07 | pyzx_full_reduce | 2092 | 1302 | 3333 | 2.285 | 1.898e-08 | exact_unitary | OK | n_rz=24,eps_gate=4.17e-09 |
| vqe_su2_8q | 8 | 1e-03 | qiskit_sk | 105632 | 30876 | 86343 | 0.250 | 6.885e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=45 |
| vqe_su2_8q | 8 | 1e-03 | qiskit_pygridsynth | 3252 | 422 | 5218 | 3.478 | 1.337e-04 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-05 |
| vqe_su2_8q | 8 | 1e-03 | rsgridsynth | 3258 | 424 | 5237 | 0.329 | 1.205e-04 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-05 |
| vqe_su2_8q | 8 | 1e-03 | pyzx_full_reduce | 3252 | 878 | 5151 | 3.561 | 1.262e-04 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-05 |
| vqe_su2_8q | 8 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| vqe_su2_8q | 8 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| vqe_su2_8q | 8 | 1e-05 | qiskit_sk | 530196 | 155710 | 431473 | 1.057 | 2.132e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=45 |
| vqe_su2_8q | 8 | 1e-05 | qiskit_pygridsynth | 4544 | 582 | 7203 | 4.553 | 1.210e-06 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-07 |
| vqe_su2_8q | 8 | 1e-05 | rsgridsynth | 4544 | 582 | 7244 | 0.373 | 1.190e-06 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-07 |
| vqe_su2_8q | 8 | 1e-05 | pyzx_full_reduce | 4544 | 1222 | 7058 | 4.708 | 1.031e-06 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-07 |
| vqe_su2_8q | 8 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| vqe_su2_8q | 8 | 1e-07 | qiskit_sk | 2630410 | 769704 | 2139119 | 5.505 | 1.300e-06 | exact_unitary | PRECISION_NOT_REACHED | deg=6,n_u3=45 |
| vqe_su2_8q | 8 | 1e-07 | qiskit_pygridsynth | 5826 | 738 | 9174 | 5.788 | 1.066e-08 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-09 |
| vqe_su2_8q | 8 | 1e-07 | rsgridsynth | 5840 | 740 | 9107 | 0.515 | 1.336e-08 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-09 |
| vqe_su2_8q | 8 | 1e-07 | pyzx_full_reduce | 5826 | 1552 | 9050 | 5.966 | 1.203e-08 | exact_unitary | OK | n_rz=64,eps_gate=1.56e-09 |
| qaoa_8q | 8 | 1e-03 | qiskit_sk | 114416 | 48847 | 94058 | 0.266 | 8.518e-03 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=52 |
| qaoa_8q | 8 | 1e-03 | qiskit_pygridsynth | 2116 | 900 | 3384 | 2.419 | 1.323e-04 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-05 |
| qaoa_8q | 8 | 1e-03 | rsgridsynth | 2132 | 902 | 3318 | 0.179 | 1.316e-04 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-05 |
| qaoa_8q | 8 | 1e-03 | pyzx_full_reduce | 2116 | 808 | 3315 | 2.492 | 1.157e-04 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-05 |
| qaoa_8q | 8 | 1e-03 | trasyn | 852 | 364 | 1294 | 16.935 | 7.916e-02 | exact_unitary | PRECISION_NOT_REACHED | budget=[10, 10],uniq_u3=5 |
| qaoa_8q | 8 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qaoa_8q | 8 | 1e-05 | qiskit_sk | 585900 | 254257 | 474278 | 1.210 | 2.575e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=52 |
| qaoa_8q | 8 | 1e-05 | qiskit_pygridsynth | 3052 | 1314 | 4762 | 3.190 | 1.509e-06 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-07 |
| qaoa_8q | 8 | 1e-05 | rsgridsynth | 3052 | 1314 | 4894 | 0.260 | 1.448e-06 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-07 |
| qaoa_8q | 8 | 1e-05 | pyzx_full_reduce | 3052 | 1178 | 4863 | 3.369 | 1.158e-06 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-07 |
| qaoa_8q | 8 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qaoa_8q | 8 | 1e-07 | qiskit_sk | 2821452 | 1228781 | 2289346 | 6.051 | 1.150e-06 | exact_unitary | PRECISION_NOT_REACHED | deg=6,n_u3=52 |
| qaoa_8q | 8 | 1e-07 | qiskit_pygridsynth | 3988 | 1728 | 6198 | 4.402 | 1.554e-08 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-09 |
| qaoa_8q | 8 | 1e-07 | rsgridsynth | 4004 | 1730 | 6186 | 0.360 | 1.668e-08 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-09 |
| qaoa_8q | 8 | 1e-07 | pyzx_full_reduce | 3988 | 1542 | 6291 | 4.535 | 1.656e-08 | exact_unitary | OK | n_rz=44,eps_gate=2.27e-09 |
| qaoa_12q | 12 | 1e-03 | qiskit_sk | 248304 | 76924 | 204552 | 0.543 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=4,n_u3=108 |
| qaoa_12q | 12 | 1e-03 | qiskit_pygridsynth | 4920 | 1544 | 7344 | 5.353 | 4.457e-04 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-05 |
| qaoa_12q | 12 | 1e-03 | rsgridsynth | 4920 | 1544 | 7236 | 0.304 | 4.457e-04 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-05 |
| qaoa_12q | 12 | 1e-03 | pyzx_full_reduce | 4920 | 1678 | 7521 | 5.667 | 4.457e-04 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-05 |
| qaoa_12q | 12 | 1e-03 | trasyn | 1848 | 576 | 2964 | 16.812 | 4.875e-01 | gate_sum_bound | PRECISION_NOT_REACHED | budget=[10, 10],uniq_u3=5 |
| qaoa_12q | 12 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qaoa_12q | 12 | 1e-05 | qiskit_sk | 1279920 | 402930 | 1035432 | 2.649 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=5,n_u3=108 |
| qaoa_12q | 12 | 1e-05 | qiskit_pygridsynth | 7008 | 2212 | 10656 | 7.004 | 3.929e-06 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-07 |
| qaoa_12q | 12 | 1e-05 | rsgridsynth | 7008 | 2212 | 10716 | 0.478 | 3.929e-06 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-07 |
| qaoa_12q | 12 | 1e-05 | pyzx_full_reduce | 7008 | 2422 | 11229 | 7.294 | 3.701e-06 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-07 |
| qaoa_12q | 12 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qaoa_12q | 12 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=108,est_gates=33750000 |
| qaoa_12q | 12 | 1e-07 | qiskit_pygridsynth | 8928 | 2794 | 13920 | 9.473 | 4.128e-08 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-09 |
| qaoa_12q | 12 | 1e-07 | rsgridsynth | 8928 | 2794 | 13836 | 0.693 | 4.128e-08 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-09 |
| qaoa_12q | 12 | 1e-07 | pyzx_full_reduce | 8928 | 3064 | 14157 | 9.760 | 4.373e-08 | gate_sum_bound | OK | n_rz=96,eps_gate=1.04e-09 |
| qpe_10q | 10 | 1e-03 | qiskit_sk | 193626 | 82046 | 157607 | 0.464 | 1.534e-02 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=108 |
| qpe_10q | 10 | 1e-03 | qiskit_pygridsynth | 3714 | 1542 | 5846 | 3.814 | 1.082e-04 | exact_unitary | OK | n_rz=73,eps_gate=1.37e-05 |
| qpe_10q | 10 | 1e-03 | rsgridsynth | 3746 | 1554 | 5819 | 0.277 | 1.778e-04 | exact_unitary | OK | n_rz=73,eps_gate=1.37e-05 |
| qpe_10q | 10 | 1e-03 | pyzx_full_reduce | 2601 | 1660 | 4372 | 3.125 | 1.402e-04 | exact_unitary | OK | n_rz=52,eps_gate=1.92e-05 |
| qpe_10q | 10 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| qpe_10q | 10 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qpe_10q | 10 | 1e-05 | qiskit_sk | 945068 | 392994 | 771903 | 1.916 | 3.181e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=108 |
| qpe_10q | 10 | 1e-05 | qiskit_pygridsynth | 5286 | 2182 | 8192 | 5.348 | 1.369e-06 | exact_unitary | OK | n_rz=73,eps_gate=1.37e-07 |
| qpe_10q | 10 | 1e-05 | rsgridsynth | 5286 | 2182 | 8179 | 0.414 | 1.722e-06 | exact_unitary | OK | n_rz=73,eps_gate=1.37e-07 |
| qpe_10q | 10 | 1e-05 | pyzx_full_reduce | 3629 | 2303 | 5780 | 4.003 | 1.572e-06 | exact_unitary | OK | n_rz=52,eps_gate=1.92e-07 |
| qpe_10q | 10 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qpe_10q | 10 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=108,est_gates=33750000 |
| qpe_10q | 10 | 1e-07 | qiskit_pygridsynth | 6732 | 2782 | 10336 | 6.713 | 1.723e-08 | exact_unitary | OK | n_rz=73,eps_gate=1.37e-09 |
| qpe_10q | 10 | 1e-07 | rsgridsynth | 6732 | 2782 | 10427 | 0.566 | 1.414e-08 | exact_unitary | OK | n_rz=73,eps_gate=1.37e-09 |
| qpe_10q | 10 | 1e-07 | pyzx_full_reduce | 4767 | 3031 | 7495 | 5.426 | 1.291e-08 | exact_unitary | OK | n_rz=52,eps_gate=1.92e-09 |
| qpe_16q | 16 | 1e-03 | qiskit_sk | 541987 | 148151 | 440554 | 1.113 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=4,n_u3=270 |
| qpe_16q | 16 | 1e-03 | qiskit_pygridsynth | 11596 | 3064 | 18051 | 11.923 | 3.927e-04 | gate_sum_bound | OK | n_rz=211,eps_gate=4.74e-06 |
| qpe_16q | 16 | 1e-03 | rsgridsynth | 11596 | 3064 | 17917 | 0.783 | 3.927e-04 | gate_sum_bound | OK | n_rz=211,eps_gate=4.74e-06 |
| qpe_16q | 16 | 1e-03 | pyzx_full_reduce | 7133 | 4121 | 11737 | 8.706 | 3.855e-04 | gate_sum_bound | OK | n_rz=133,eps_gate=7.52e-06 |
| qpe_16q | 16 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| qpe_16q | 16 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qpe_16q | 16 | 1e-05 | qiskit_sk | 2722339 | 713231 | 2220062 | 5.750 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=5,n_u3=270 |
| qpe_16q | 16 | 1e-05 | qiskit_pygridsynth | 16214 | 4176 | 25210 | 16.152 | 3.652e-06 | gate_sum_bound | OK | n_rz=211,eps_gate=4.74e-08 |
| qpe_16q | 16 | 1e-05 | rsgridsynth | 16214 | 4176 | 24803 | 1.099 | 3.638e-06 | gate_sum_bound | OK | n_rz=211,eps_gate=4.74e-08 |
| qpe_16q | 16 | 1e-05 | pyzx_full_reduce | 9997 | 5735 | 16069 | 11.717 | 4.123e-06 | gate_sum_bound | OK | n_rz=133,eps_gate=7.52e-08 |
| qpe_16q | 16 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qpe_16q | 16 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=270,est_gates=84375000 |
| qpe_16q | 16 | 1e-07 | qiskit_pygridsynth | 20368 | 5258 | 31139 | 19.149 | 3.661e-08 | gate_sum_bound | OK | n_rz=211,eps_gate=4.74e-10 |
| qpe_16q | 16 | 1e-07 | rsgridsynth | 20368 | 5258 | 31451 | 1.520 | 3.661e-08 | gate_sum_bound | OK | n_rz=211,eps_gate=4.74e-10 |
| qpe_16q | 16 | 1e-07 | pyzx_full_reduce | 12577 | 7191 | 19704 | 13.423 | 3.471e-08 | gate_sum_bound | OK | n_rz=133,eps_gate=7.52e-10 |
| qpe_20q | 20 | 1e-03 | qiskit_sk | 821119 | 191712 | 667496 | 1.638 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=4,n_u3=398 |
| qpe_20q | 20 | 1e-03 | qiskit_pygridsynth | 20322 | 4174 | 31929 | 19.670 | 3.676e-04 | gate_sum_bound | OK | n_rz=343,eps_gate=2.92e-06 |
| qpe_20q | 20 | 1e-03 | rsgridsynth | 20370 | 4180 | 31592 | 1.279 | 3.541e-04 | gate_sum_bound | OK | n_rz=343,eps_gate=2.92e-06 |
| qpe_20q | 20 | 1e-03 | pyzx_full_reduce | 11533 | 6059 | 18860 | 15.833 | 4.036e-04 | gate_sum_bound | OK | n_rz=207,eps_gate=4.83e-06 |
| qpe_20q | 20 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| qpe_20q | 20 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qpe_20q | 20 | 1e-05 | qiskit_sk | 4161935 | 923150 | 3392204 | 8.968 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=5,n_u3=398 |
| qpe_20q | 20 | 1e-05 | qiskit_pygridsynth | 26974 | 5578 | 41774 | 25.486 | 3.706e-06 | gate_sum_bound | OK | n_rz=343,eps_gate=2.92e-08 |
| qpe_20q | 20 | 1e-05 | rsgridsynth | 27034 | 5582 | 41557 | 1.714 | 3.631e-06 | gate_sum_bound | OK | n_rz=343,eps_gate=2.92e-08 |
| qpe_20q | 20 | 1e-05 | pyzx_full_reduce | 15909 | 8304 | 25502 | 19.367 | 3.699e-06 | gate_sum_bound | OK | n_rz=207,eps_gate=4.83e-08 |
| qpe_20q | 20 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qpe_20q | 20 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=398,est_gates=124375000 |
| qpe_20q | 20 | 1e-07 | qiskit_pygridsynth | 33786 | 6928 | 51735 | 30.945 | 3.289e-08 | gate_sum_bound | OK | n_rz=343,eps_gate=2.92e-10 |
| qpe_20q | 20 | 1e-07 | rsgridsynth | 33786 | 6928 | 52214 | 2.389 | 3.456e-08 | gate_sum_bound | OK | n_rz=343,eps_gate=2.92e-10 |
| qpe_20q | 20 | 1e-07 | pyzx_full_reduce | 19901 | 10385 | 31496 | 22.044 | 3.986e-08 | gate_sum_bound | OK | n_rz=207,eps_gate=4.83e-10 |
| qft_10q | 10 | 1e-03 | qiskit_sk | 208411 | 66257 | 169484 | 0.446 | 1.786e-02 | exact_unitary | PRECISION_NOT_REACHED | deg=4,n_u3=91 |
| qft_10q | 10 | 1e-03 | qiskit_pygridsynth | 4069 | 1239 | 6426 | 4.082 | 1.012e-04 | exact_unitary | OK | n_rz=80,eps_gate=1.25e-05 |
| qft_10q | 10 | 1e-03 | rsgridsynth | 4103 | 1245 | 6379 | 0.278 | 2.081e-04 | exact_unitary | OK | n_rz=80,eps_gate=1.25e-05 |
| qft_10q | 10 | 1e-03 | pyzx_full_reduce | 2609 | 1419 | 4264 | 3.143 | 1.283e-04 | exact_unitary | OK | n_rz=52,eps_gate=1.92e-05 |
| qft_10q | 10 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| qft_10q | 10 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qft_10q | 10 | 1e-05 | qiskit_sk | 1028317 | 310587 | 839330 | 2.179 | 2.719e-04 | exact_unitary | PRECISION_NOT_REACHED | deg=5,n_u3=91 |
| qft_10q | 10 | 1e-05 | qiskit_pygridsynth | 5787 | 1759 | 8984 | 5.691 | 1.313e-06 | exact_unitary | OK | n_rz=80,eps_gate=1.25e-07 |
| qft_10q | 10 | 1e-05 | rsgridsynth | 5787 | 1759 | 8984 | 0.453 | 2.037e-06 | exact_unitary | OK | n_rz=80,eps_gate=1.25e-07 |
| qft_10q | 10 | 1e-05 | pyzx_full_reduce | 3615 | 1954 | 5887 | 3.920 | 1.567e-06 | exact_unitary | OK | n_rz=52,eps_gate=1.92e-07 |
| qft_10q | 10 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qft_10q | 10 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=91,est_gates=28437500 |
| qft_10q | 10 | 1e-07 | qiskit_pygridsynth | 7405 | 2247 | 11339 | 7.212 | 1.195e-08 | exact_unitary | OK | n_rz=80,eps_gate=1.25e-09 |
| qft_10q | 10 | 1e-07 | rsgridsynth | 7405 | 2247 | 11468 | 0.574 | 1.192e-08 | exact_unitary | OK | n_rz=80,eps_gate=1.25e-09 |
| qft_10q | 10 | 1e-07 | pyzx_full_reduce | 4769 | 2573 | 7602 | 5.315 | 1.377e-08 | exact_unitary | OK | n_rz=52,eps_gate=1.92e-09 |
| qft_20q | 20 | 1e-03 | qiskit_sk | 832931 | 148385 | 676682 | 1.730 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=4,n_u3=356 |
| qft_20q | 20 | 1e-03 | qiskit_pygridsynth | 21619 | 3339 | 33670 | 21.006 | 3.672e-04 | gate_sum_bound | OK | n_rz=360,eps_gate=2.78e-06 |
| qft_20q | 20 | 1e-03 | rsgridsynth | 21673 | 3345 | 33580 | 1.411 | 3.549e-04 | gate_sum_bound | OK | n_rz=360,eps_gate=2.78e-06 |
| qft_20q | 20 | 1e-03 | pyzx_full_reduce | 11407 | 5947 | 18696 | 15.287 | 3.964e-04 | gate_sum_bound | OK | n_rz=207,eps_gate=4.83e-06 |
| qft_20q | 20 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| qft_20q | 20 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qft_20q | 20 | 1e-05 | qiskit_sk | 4284621 | 698597 | 3492372 | 9.261 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=5,n_u3=356 |
| qft_20q | 20 | 1e-05 | qiskit_pygridsynth | 28335 | 4331 | 43805 | 26.021 | 3.766e-06 | gate_sum_bound | OK | n_rz=360,eps_gate=2.78e-08 |
| qft_20q | 20 | 1e-05 | rsgridsynth | 28397 | 4331 | 43770 | 1.704 | 3.686e-06 | gate_sum_bound | OK | n_rz=360,eps_gate=2.78e-08 |
| qft_20q | 20 | 1e-05 | pyzx_full_reduce | 15927 | 8189 | 25119 | 18.768 | 3.604e-06 | gate_sum_bound | OK | n_rz=207,eps_gate=4.83e-08 |
| qft_20q | 20 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qft_20q | 20 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=356,est_gates=111250000 |
| qft_20q | 20 | 1e-07 | qiskit_pygridsynth | 35527 | 5403 | 54209 | 32.053 | 3.205e-08 | gate_sum_bound | OK | n_rz=360,eps_gate=2.78e-10 |
| qft_20q | 20 | 1e-07 | rsgridsynth | 35527 | 5403 | 54565 | 2.426 | 3.389e-08 | gate_sum_bound | OK | n_rz=360,eps_gate=2.78e-10 |
| qft_20q | 20 | 1e-07 | pyzx_full_reduce | 19919 | 10217 | 31201 | 21.473 | 4.007e-08 | gate_sum_bound | OK | n_rz=207,eps_gate=4.83e-10 |
| qft_30q | 30 | 1e-03 | qiskit_sk | 1510011 | 231825 | 1226352 | 3.167 | - | gate_sum_bound | UNVERIFIED_BOUND | deg=4,n_u3=646 |
| qft_30q | 30 | 1e-03 | qiskit_pygridsynth | 46107 | 5667 | 71546 | 41.416 | 3.630e-04 | gate_sum_bound | OK | n_rz=730,eps_gate=1.37e-06 |
| qft_30q | 30 | 1e-03 | rsgridsynth | 46107 | 5667 | 70909 | 2.511 | 3.630e-04 | gate_sum_bound | OK | n_rz=730,eps_gate=1.37e-06 |
| qft_30q | 30 | 1e-03 | pyzx_full_reduce | 24439 | 12583 | 40059 | 56.476 | 3.483e-04 | gate_sum_bound | OK | n_rz=397,eps_gate=2.52e-06 |
| qft_30q | 30 | 1e-03 | trasyn | - | - | - | 60.000 | - | timeout | TIMEOUT | exceeded 60s |
| qft_30q | 30 | 1e-05 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qft_30q | 30 | 1e-05 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=5,n_u3=646,est_gates=40375000 |
| qft_30q | 30 | 1e-05 | qiskit_pygridsynth | 59443 | 7067 | 91254 | 53.522 | 4.097e-06 | gate_sum_bound | OK | n_rz=730,eps_gate=1.37e-08 |
| qft_30q | 30 | 1e-05 | rsgridsynth | 59443 | 7067 | 91064 | 3.600 | 4.097e-06 | gate_sum_bound | OK | n_rz=730,eps_gate=1.37e-08 |
| qft_30q | 30 | 1e-05 | pyzx_full_reduce | 31589 | 16237 | 50935 | 62.547 | 3.793e-06 | gate_sum_bound | OK | n_rz=397,eps_gate=2.52e-08 |
| qft_30q | 30 | 1e-07 | trasyn | - | - | - | - | - | skipped | UNSUPPORTED_EPS | trasyn MPS budget cannot achieve eps<=1e-5 on CPU |
| qft_30q | 30 | 1e-07 | qiskit_sk | - | - | - | - | - | skipped | SKIPPED_OOM | deg=6,n_u3=646,est_gates=201875000 |
| qft_30q | 30 | 1e-07 | qiskit_pygridsynth | 74053 | 8649 | 113786 | 67.038 | 3.906e-08 | gate_sum_bound | OK | n_rz=730,eps_gate=1.37e-10 |
| qft_30q | 30 | 1e-07 | rsgridsynth | 74053 | 8649 | 113117 | 5.269 | 3.916e-08 | gate_sum_bound | OK | n_rz=730,eps_gate=1.37e-10 |
| qft_30q | 30 | 1e-07 | pyzx_full_reduce | 39269 | 20099 | 62163 | 68.608 | 3.461e-08 | gate_sum_bound | OK | n_rz=397,eps_gate=2.52e-10 |
