# qsynx Benchmarks

## Reproducing Phase 0 Baselines

1. Generate the pinned OpenQASM 2.0 circuits:
   ```bash
   .venv/bin/python bench/generate_circuits.py
   ```
2. Build the Rust `rsgridsynth` baseline runner:
   ```bash
   cargo build --release --manifest-path bench/rsgridsynth_runner/Cargo.toml
   ```
3. Run all baselines across `eps in {1e-3, 1e-5, 1e-7}`:
   ```bash
   .venv/bin/python bench/run_baselines.py
   ```
   Outputs are written to `bench/baselines.csv` and `bench/BASELINES.md`.
