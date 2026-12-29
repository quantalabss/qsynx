# QSynx — Sources, Licenses & Patent Audit

**Status**: Step 1 Audit (awaiting user approval before Step 2 implementation).  
**Workspace**: `/home/azureuser/dev/qsynx` (`qsynx-core`, `qsynx-io`, `qsynx-synth`, `qsynx-cli`, `qsynx-py` — currently `LicenseRef-Proprietary-TBD`, `LICENSE` unchanged per instructions).

---

## 1. Audit Rules Applied

- **MIT, BSD (2-Clause / 3-Clause), Apache-2.0, Zlib, ISC, Unlicense, PSF-2.0**: **use** (may use or adapt; keep copyright/license notices; for Apache-2.0, mark any modified files and preserve any `NOTICE` files).
- **MPL-2.0**: **use** (modifications to MPL-licensed files stay under MPL-2.0).
- **LGPL**: **ask** first, unless a permissive dual-license (e.g., `MIT OR Apache-2.0`) is offered.
- **GPL / AGPL**: **don't use** (do not copy, adapt, or link without explicit approval).
- **No license or unclear**: **don't use**.
- **Clean-room / attribution**: Do not rewrite code to hide provenance; cite papers and preserve notices.

---

## 2. Executive Summary & Decisions

| Category | Finding | Decision |
|---|---|---|
| **Rust direct & transitive crates (`Cargo.lock`, 161 external crates)** | All 161 crates are permissive (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `Zlib`, `Unlicense`, `Unicode-3.0`, `Apache-2.0 WITH LLVM-exception`). Two versions of `r-efi` (`5.3.0`, `6.0.0`) are `MIT OR Apache-2.0 OR LGPL-2.1-or-later` (permissive dual-license offered). No GPL/AGPL/sole-LGPL crates found. | **use** (elect MIT/Apache-2.0 for `r-efi`; preserve `NOTICE.md` / `NOTICES.md` for `dashu-int` and `cfg_aliases` if distributing binaries) |
| **`rsgridsynth` (`0.2.2`)** | `MIT` license (`Copyright (c) 2024-2025 Shun Yamamoto, Nobuyuki Yoshioka, and IBM`), verified in Cargo cache `LICENSE`. | **use** |
| **`nalgebra` (`0.34.2`, already in `Cargo.lock`)** | `Apache-2.0`, verified in Cargo cache `LICENSE`. Already pulled in by `rsgridsynth`; available for 2-qubit unitary / KAK linear algebra in `qsynx-core` if needed. | **use** (optional; or implement 4x4 KAK directly with `num-complex`) |
| **Python test & benchmark dependencies (`.venv` & `/tmp/tket_venv`)** | All test/benchmark tools (`pytest`, `qiskit`, `pyzx`, `pytket`, `pygridsynth`, `trasyn`, `mqt.bench`, etc.) are permissive (`MIT`, `Apache-2.0`, `BSD`, `ISC`, `PSF-2.0`, `MPL-2.0 AND MIT` for `tqdm`). Used strictly for testing/benchmarking, not linked into `qsynx` Rust crates or Python wheel. | **use (test/bench only)** |
| **Benchmark circuits (`bench/circuits/`)** | Generated deterministically by `bench/generate_circuits.py` using `qiskit` (Apache-2.0), `mqt.bench` (MIT), and original Python builders (`build_tfim`, `build_heisenberg`, `build_uccsd_4q`, `build_uccsd_8q`). | **use** |
| **Published papers for Step 2 algorithms** | Standard academic algorithms (Ross–Selinger 2014, Kraus–Cirac 2001, Vidal–Dawson 2004, Vatan–Williams 2004, Tucci 2005, Cross et al. 2019, Cowtan et al. 2020, Kissinger–van de Wetering 2020, Amy et al. 2014, Nam et al. 2018). Clean-room implementation from papers + citations. | **use (with patent flags noted in §7)** |
| **Third-party code copying (Qiskit / PyZX / TKET KAK/phase-gadget code)** | Not needed; we will implement clean-room from published papers (and optionally use `nalgebra` Apache-2.0 for matrix ops). If any Apache-2.0 code were ever adapted, we would mark changes and retain `NOTICE`. | **don't use** (prefer clean-room from papers) |

---

## 3. Direct Rust Workspace Dependencies (`Cargo.toml`)

| Crate | Version | License | Exact LICENSE File Path | Source | Decision |
|---|---|---|---|---|---|
| `thiserror` | `2.0.20` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-2.0.20/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/dtolnay/thiserror | **use** |
| `serde` | `1.0.229` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/serde-rs/serde | **use** |
| `serde_json` | `1.0.154` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/serde-rs/json | **use** |
| `num-complex` | `0.4.6` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-complex-0.4.6/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/rust-num/num-complex | **use** |
| `rayon` | `1.12.0` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-1.12.0/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/rayon-rs/rayon | **use** |
| `clap` | `4.6.7` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/clap-4.6.7/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/clap-rs/clap | **use** |
| `proptest` (dev) | `1.12.0` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proptest-1.12.0/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/proptest-rs/proptest | **use** |
| `rsgridsynth` | `0.2.2` | `MIT` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rsgridsynth-0.2.2/LICENSE` | https://github.com/qiskit-community/rsgridsynth | **use** |
| `pyo3` | `0.21.2` | `MIT OR Apache-2.0` | `/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-0.21.2/LICENSE-MIT`, `LICENSE-APACHE` | https://github.com/pyo3/pyo3 | **use** |

### 3.1 Notable Notices & Dual-Licensed Transitive Crates

1. **`cfg_aliases` `0.2.2`** (`MIT`, transitive): includes `NOTICES.md` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cfg_aliases-0.2.2/NOTICES.md`) crediting `tectonic_cfg_support` (`MIT`).
2. **`dashu-int` `0.4.3`** (`MIT OR Apache-2.0`, transitive via `rsgridsynth`): includes `NOTICE.md` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-int-0.4.3/NOTICE.md`) reproducing the `MIT` license of `ibig-rs` (`Copyright (c) 2020 Tomek Czajka`). Note: `dashu`, `dashu-base`, `dashu-float`, `dashu-macros`, `dashu-ratio` do not include a separate `LICENSE` file in their crate tarballs, only `license = "MIT OR Apache-2.0"` in `Cargo.toml` pointing to the `dashu` workspace.
3. **`r-efi` `5.3.0` & `6.0.0`** (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`, transitive target-conditional crate): offers permissive dual-licensing (`MIT` or `Apache-2.0`), so **use** under `MIT OR Apache-2.0`. Crate tarball has SPDX in `Cargo.toml` without a standalone `LICENSE` file.
4. **`bench/rsgridsynth_runner/Cargo.lock`**: Contains no additional third-party crates beyond the root `Cargo.lock` (only `rsgridsynth_runner` `0.1.0` local).

---

## 4. Full `Cargo.lock` Audit (161 External Crates)

| Crate | Version | License | License / Notice Files in Cache | Source | Decision |
|---|---|---|---|---|---|
| `aho-corasick` | `1.1.5` | `Unlicense OR MIT` | `COPYING`, `LICENSE-MIT`, `UNLICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/aho-corasick-1.1.5`) | https://github.com/BurntSushi/aho-corasick | use |
| `anstream` | `1.0.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/anstream-1.0.0`) | https://github.com/rust-cli/anstyle.git | use |
| `anstyle` | `1.0.14` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/anstyle-1.0.14`) | https://github.com/rust-cli/anstyle.git | use |
| `anstyle-parse` | `1.0.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/anstyle-parse-1.0.0`) | https://github.com/rust-cli/anstyle.git | use |
| `anstyle-query` | `1.1.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/anstyle-query-1.1.5`) | https://github.com/rust-cli/anstyle.git | use |
| `anstyle-wincon` | `3.0.11` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/anstyle-wincon-3.0.11`) | https://github.com/rust-cli/anstyle.git | use |
| `approx` | `0.5.1` | `Apache-2.0` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/approx-0.5.1`) | https://github.com/brendanzab/approx | use |
| `autocfg` | `1.5.1` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/autocfg-1.5.1`) | https://github.com/cuviper/autocfg | use |
| `bit-set` | `0.11.1` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bit-set-0.11.1`) | https://github.com/contain-rs/bit-vec | use |
| `bit-vec` | `0.10.2` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bit-vec-0.10.2`) | https://github.com/contain-rs/bit-vec | use |
| `bitflags` | `2.13.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bitflags-2.13.2`) | https://github.com/bitflags/bitflags | use |
| `borsh` | `1.8.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/borsh-1.8.1`) | https://github.com/near/borsh-rs | use |
| `borsh-derive` | `1.8.1` | `Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/borsh-derive-1.8.1`) | https://github.com/near/borsh-rs | use |
| `bytemuck` | `1.25.2` | `Zlib OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-ZLIB` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bytemuck-1.25.2`) | https://github.com/Lokathor/bytemuck | use |
| `bytes` | `1.12.2` | `MIT` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/bytes-1.12.2`) | https://github.com/tokio-rs/bytes | use |
| `cfg-if` | `1.0.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cfg-if-1.0.5`) | https://github.com/rust-lang/cfg-if | use |
| `cfg_aliases` | `0.2.2` | `MIT` | `LICENSE`, `NOTICES.md` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cfg_aliases-0.2.2`) | https://github.com/katharostech/cfg_aliases | use |
| `chacha20` | `0.10.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/chacha20-0.10.2`) | https://github.com/RustCrypto/stream-ciphers | use |
| `clap` | `4.6.7` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/clap-4.6.7`) | https://github.com/clap-rs/clap | use |
| `clap_builder` | `4.6.7` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/clap_builder-4.6.7`) | https://github.com/clap-rs/clap | use |
| `clap_derive` | `4.6.7` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/clap_derive-4.6.7`) | https://github.com/clap-rs/clap | use |
| `clap_lex` | `1.1.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/clap_lex-1.1.1`) | https://github.com/clap-rs/clap | use |
| `colorchoice` | `1.0.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/colorchoice-1.0.5`) | https://github.com/rust-cli/anstyle.git | use |
| `core_detect` | `1.0.0` | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/core_detect-1.0.0`) | https://github.com/thomcc/core_detect | use |
| `cpufeatures` | `0.3.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cpufeatures-0.3.1`) | https://github.com/RustCrypto/utils | use |
| `crossbeam-deque` | `0.8.8` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-deque-0.8.8`) | https://github.com/crossbeam-rs/crossbeam | use |
| `crossbeam-epoch` | `0.9.21` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-epoch-0.9.21`) | https://github.com/crossbeam-rs/crossbeam | use |
| `crossbeam-utils` | `0.8.23` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/crossbeam-utils-0.8.23`) | https://github.com/crossbeam-rs/crossbeam | use |
| `dashu` | `0.4.4` | `MIT OR Apache-2.0` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-0.4.4`) | https://github.com/cmpute/dashu | use |
| `dashu-base` | `0.4.3` | `MIT OR Apache-2.0` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-base-0.4.3`) | https://github.com/cmpute/dashu | use |
| `dashu-float` | `0.4.5` | `MIT OR Apache-2.0` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-float-0.4.5`) | https://github.com/cmpute/dashu | use |
| `dashu-int` | `0.4.3` | `MIT OR Apache-2.0` | `NOTICE.md` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-int-0.4.3`) | https://github.com/cmpute/dashu | use |
| `dashu-macros` | `0.4.2` | `MIT OR Apache-2.0` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-macros-0.4.2`) | https://github.com/cmpute/dashu | use |
| `dashu-ratio` | `0.4.4` | `MIT OR Apache-2.0` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dashu-ratio-0.4.4`) | https://github.com/cmpute/dashu | use |
| `either` | `1.19.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/either-1.19.0`) | https://github.com/rayon-rs/either | use |
| `env_filter` | `2.1.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/env_filter-2.1.0`) | https://github.com/rust-cli/env_logger | use |
| `env_logger` | `0.11.12` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/env_logger-0.11.12`) | https://github.com/rust-cli/env_logger | use |
| `equivalent` | `1.0.3` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/equivalent-1.0.3`) | https://github.com/indexmap-rs/equivalent | use |
| `errno` | `0.3.15` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/errno-0.3.15`) | https://github.com/lambda-fairy/rust-errno | use |
| `fastrand` | `2.5.0` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/fastrand-2.5.0`) | https://github.com/smol-rs/fastrand | use |
| `fnv` | `1.0.7` | `Apache-2.0 / MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/fnv-1.0.7`) | https://github.com/servo/rust-fnv | use |
| `getrandom` | `0.3.4` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.3.4`) | https://github.com/rust-random/getrandom | use |
| `getrandom` | `0.4.3` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/getrandom-0.4.3`) | https://github.com/rust-random/getrandom | use |
| `glam` | `0.14.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.14.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.15.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.15.2`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.16.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.16.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.17.3` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.17.3`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.18.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.18.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.19.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.19.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.20.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.20.5`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.21.3` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.21.3`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.22.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.22.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.23.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.23.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.24.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.24.2`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.25.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.25.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.27.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.27.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.28.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.28.0`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.29.3` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.29.3`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.30.10` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.30.10`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.31.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.31.1`) | https://github.com/bitshifter/glam-rs | use |
| `glam` | `0.32.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/glam-0.32.1`) | https://github.com/bitshifter/glam-rs | use |
| `hashbrown` | `0.17.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/hashbrown-0.17.2`) | https://github.com/rust-lang/hashbrown | use |
| `heck` | `0.4.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/heck-0.4.1`) | https://github.com/withoutboats/heck | use |
| `heck` | `0.5.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/heck-0.5.0`) | https://github.com/withoutboats/heck | use |
| `indexmap` | `2.14.2` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/indexmap-2.14.2`) | https://github.com/indexmap-rs/indexmap | use |
| `indoc` | `2.0.7` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/indoc-2.0.7`) | https://github.com/dtolnay/indoc | use |
| `is_terminal_polyfill` | `1.70.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/is_terminal_polyfill-1.70.2`) | https://github.com/polyfill-rs/is_terminal_polyfill | use |
| `itoa` | `1.0.19` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/itoa-1.0.19`) | https://github.com/dtolnay/itoa | use |
| `jiff` | `1.1.0` | `Unlicense OR MIT` | `COPYING`, `LICENSE-MIT`, `UNLICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/jiff-1.1.0`) | https://github.com/BurntSushi/jiff | use |
| `jiff-core` | `1.1.0` | `Unlicense OR MIT` | `COPYING`, `LICENSE-MIT`, `UNLICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/jiff-core-1.1.0`) | https://github.com/BurntSushi/jiff | use |
| `jiff-static` | `1.1.0` | `Unlicense OR MIT` | `COPYING`, `LICENSE-MIT`, `UNLICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/jiff-static-1.1.0`) | https://github.com/BurntSushi/jiff | use |
| `libc` | `0.2.191` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/libc-0.2.191`) | https://github.com/rust-lang/libc | use |
| `linux-raw-sys` | `0.12.1` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/linux-raw-sys-0.12.1`) | https://github.com/sunfishcode/linux-raw-sys | use |
| `lock_api` | `0.4.14` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/lock_api-0.4.14`) | https://github.com/Amanieu/parking_lot | use |
| `log` | `0.4.35` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/log-0.4.35`) | https://github.com/rust-lang/log | use |
| `matrixmultiply` | `0.3.11` | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/matrixmultiply-0.3.11`) | https://github.com/bluss/matrixmultiply/ | use |
| `memchr` | `2.8.3` | `Unlicense OR MIT` | `COPYING`, `LICENSE-MIT`, `UNLICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/memchr-2.8.3`) | https://github.com/BurntSushi/memchr | use |
| `memoffset` | `0.9.1` | `MIT` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/memoffset-0.9.1`) | https://github.com/Gilnaa/memoffset | use |
| `nalgebra` | `0.34.2` | `Apache-2.0` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/nalgebra-0.34.2`) | https://github.com/dimforge/nalgebra | use |
| `nalgebra-macros` | `0.3.0` | `Apache-2.0` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/nalgebra-macros-0.3.0`) | https://github.com/dimforge/nalgebra | use |
| `num` | `0.4.3` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-0.4.3`) | https://github.com/rust-num/num | use |
| `num-bigint` | `0.4.8` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-bigint-0.4.8`) | https://github.com/rust-num/num-bigint | use |
| `num-complex` | `0.4.6` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-complex-0.4.6`) | https://github.com/rust-num/num-complex | use |
| `num-integer` | `0.1.47` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-integer-0.1.47`) | https://github.com/rust-num/num-integer | use |
| `num-iter` | `0.1.46` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-iter-0.1.46`) | https://github.com/rust-num/num-iter | use |
| `num-modular` | `0.6.5` | `Apache-2.0` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-modular-0.6.5`) | https://github.com/cmpute/num-modular | use |
| `num-order` | `1.2.0` | `Apache-2.0` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-order-1.2.0`) | https://github.com/cmpute/num-order | use |
| `num-rational` | `0.4.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-rational-0.4.2`) | https://github.com/rust-num/num-rational | use |
| `num-traits` | `0.2.19` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/num-traits-0.2.19`) | https://github.com/rust-num/num-traits | use |
| `once_cell` | `1.21.4` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/once_cell-1.21.4`) | https://github.com/matklad/once_cell | use |
| `once_cell_polyfill` | `1.70.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/once_cell_polyfill-1.70.2`) | https://github.com/polyfill-rs/once_cell_polyfill | use |
| `parking_lot` | `0.12.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/parking_lot-0.12.5`) | https://github.com/Amanieu/parking_lot | use |
| `parking_lot_core` | `0.9.12` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/parking_lot_core-0.9.12`) | https://github.com/Amanieu/parking_lot | use |
| `paste` | `1.0.15` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/paste-1.0.15`) | https://github.com/dtolnay/paste | use |
| `pastey` | `0.2.3` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pastey-0.2.3`) | https://github.com/as1100k/pastey | use |
| `portable-atomic` | `1.15.0` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/portable-atomic-1.15.0`) | https://github.com/taiki-e/portable-atomic | use |
| `portable-atomic-util` | `0.2.8` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/portable-atomic-util-0.2.8`) | https://github.com/taiki-e/portable-atomic-util | use |
| `ppv-lite86` | `0.2.21` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ppv-lite86-0.2.21`) | https://github.com/cryptocorrosion/cryptocorrosion | use |
| `proc-macro-crate` | `3.5.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proc-macro-crate-3.5.0`) | https://github.com/bkchr/proc-macro-crate | use |
| `proc-macro2` | `1.0.107` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proc-macro2-1.0.107`) | https://github.com/dtolnay/proc-macro2 | use |
| `proptest` | `1.12.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/proptest-1.12.0`) | https://github.com/proptest-rs/proptest | use |
| `pyo3` | `0.21.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-0.21.2`) | https://github.com/pyo3/pyo3 | use |
| `pyo3-build-config` | `0.21.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-build-config-0.21.2`) | https://github.com/pyo3/pyo3 | use |
| `pyo3-ffi` | `0.21.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-ffi-0.21.2`) | https://github.com/pyo3/pyo3 | use |
| `pyo3-macros` | `0.21.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-macros-0.21.2`) | https://github.com/pyo3/pyo3 | use |
| `pyo3-macros-backend` | `0.21.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/pyo3-macros-backend-0.21.2`) | https://github.com/pyo3/pyo3 | use |
| `quick-error` | `1.2.3` | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/quick-error-1.2.3`) | http://github.com/tailhook/quick-error | use |
| `quote` | `1.0.47` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/quote-1.0.47`) | https://github.com/dtolnay/quote | use |
| `r-efi` | `5.3.0` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/r-efi-5.3.0`) | https://github.com/r-efi/r-efi | use (under MIT or Apache-2.0 dual-license) |
| `r-efi` | `6.0.0` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | _None in crate tarball (SPDX in Cargo.toml)_ (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/r-efi-6.0.0`) | https://github.com/r-efi/r-efi | use (under MIT or Apache-2.0 dual-license) |
| `rand` | `0.9.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand-0.9.5`) | https://github.com/rust-random/rand | use |
| `rand` | `0.10.4` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand-0.10.4`) | https://github.com/rust-random/rand | use |
| `rand_chacha` | `0.9.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_chacha-0.9.0`) | https://github.com/rust-random/rand | use |
| `rand_core` | `0.9.5` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_core-0.9.5`) | https://github.com/rust-random/rand | use |
| `rand_core` | `0.10.1` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_core-0.10.1`) | https://github.com/rust-random/rand_core | use |
| `rand_xorshift` | `0.5.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rand_xorshift-0.5.0`) | https://github.com/rust-random/rngs | use |
| `rawpointer` | `0.2.1` | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rawpointer-0.2.1`) | https://github.com/bluss/rawpointer/ | use |
| `rayon` | `1.12.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-1.12.0`) | https://github.com/rayon-rs/rayon | use |
| `rayon-core` | `1.13.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rayon-core-1.13.0`) | https://github.com/rayon-rs/rayon | use |
| `redox_syscall` | `0.5.18` | `MIT` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/redox_syscall-0.5.18`) | https://gitlab.redox-os.org/redox-os/syscall | use |
| `regex` | `1.13.2` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/regex-1.13.2`) | https://github.com/rust-lang/regex | use |
| `regex-automata` | `0.4.19` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/regex-automata-0.4.19`) | https://github.com/rust-lang/regex | use |
| `regex-syntax` | `0.8.12` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/regex-syntax-0.8.12`) | https://github.com/rust-lang/regex | use |
| `rsgridsynth` | `0.2.2` | `MIT` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rsgridsynth-0.2.2`) | https://github.com/qiskit-community/rsgridsynth | use |
| `rustix` | `1.1.6` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rustix-1.1.6`) | https://github.com/bytecodealliance/rustix | use |
| `rustversion` | `1.0.23` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rustversion-1.0.23`) | https://github.com/dtolnay/rustversion | use |
| `rusty-fork` | `0.3.1` | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/rusty-fork-0.3.1`) | https://github.com/altsysrq/rusty-fork | use |
| `safe_arch` | `0.7.4` | `Zlib OR Apache-2.0 OR MIT` | `LICENSE-APACHE.md`, `LICENSE-MIT.md`, `LICENSE-ZLIB.md` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/safe_arch-0.7.4`) | https://github.com/Lokathor/safe_arch | use |
| `scopeguard` | `1.2.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/scopeguard-1.2.0`) | https://github.com/bluss/scopeguard | use |
| `serde` | `1.0.229` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229`) | https://github.com/serde-rs/serde | use |
| `serde_core` | `1.0.229` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde_core-1.0.229`) | https://github.com/serde-rs/serde | use |
| `serde_derive` | `1.0.229` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde_derive-1.0.229`) | https://github.com/serde-rs/serde | use |
| `serde_json` | `1.0.154` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde_json-1.0.154`) | https://github.com/serde-rs/json | use |
| `simba` | `0.9.1` | `Apache-2.0` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/simba-0.9.1`) | https://github.com/dimforge/simba | use |
| `smallvec` | `1.16.4` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/smallvec-1.16.4`) | https://github.com/servo/rust-smallvec | use |
| `static_assertions` | `1.1.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/static_assertions-1.1.0`) | https://github.com/nvzqz/static-assertions-rs | use |
| `strsim` | `0.11.1` | `MIT` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/strsim-0.11.1`) | https://github.com/rapidfuzz/strsim-rs | use |
| `syn` | `2.0.119` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/syn-2.0.119`) | https://github.com/dtolnay/syn | use |
| `syn` | `3.0.10` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/syn-3.0.10`) | https://github.com/dtolnay/syn | use |
| `target-lexicon` | `0.12.16` | `Apache-2.0 WITH LLVM-exception` | `LICENSE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/target-lexicon-0.12.16`) | https://github.com/bytecodealliance/target-lexicon | use |
| `tempfile` | `3.27.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tempfile-3.27.0`) | https://github.com/Stebalien/tempfile | use |
| `thiserror` | `2.0.20` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-2.0.20`) | https://github.com/dtolnay/thiserror | use |
| `thiserror-impl` | `2.0.20` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/thiserror-impl-2.0.20`) | https://github.com/dtolnay/thiserror | use |
| `toml_datetime` | `1.1.3+spec-1.1.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/toml_datetime-1.1.3+spec-1.1.0`) | https://github.com/toml-rs/toml | use |
| `toml_edit` | `0.25.21+spec-1.1.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/toml_edit-0.25.21+spec-1.1.0`) | https://github.com/toml-rs/toml | use |
| `toml_parser` | `1.1.7+spec-1.1.0` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/toml_parser-1.1.7+spec-1.1.0`) | https://github.com/toml-rs/toml | use |
| `typenum` | `1.20.1` | `MIT OR Apache-2.0` | `LICENSE`, `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/typenum-1.20.1`) | https://github.com/paholg/typenum | use |
| `unarray` | `0.1.4` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/unarray-0.1.4`) | https://github.com/cameron1024/unarray | use |
| `unicode-ident` | `1.0.27` | `(MIT OR Apache-2.0) AND Unicode-3.0` | `LICENSE-APACHE`, `LICENSE-MIT`, `LICENSE-UNICODE` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/unicode-ident-1.0.27`) | https://github.com/dtolnay/unicode-ident | use |
| `unindent` | `0.2.4` | `MIT OR Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/unindent-0.2.4`) | https://github.com/dtolnay/indoc | use |
| `utf8parse` | `0.2.2` | `Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/utf8parse-0.2.2`) | https://github.com/alacritty/vte | use |
| `wait-timeout` | `0.2.1` | `MIT/Apache-2.0` | `LICENSE-APACHE`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/wait-timeout-0.2.1`) | https://github.com/alexcrichton/wait-timeout | use |
| `wasip2` | `1.0.4+wasi-0.2.12` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/wasip2-1.0.4+wasi-0.2.12`) | https://github.com/bytecodealliance/wasi-rs | use |
| `wide` | `0.7.33` | `Zlib OR Apache-2.0 OR MIT` | `LICENSE-ZLIB.md` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/wide-0.7.33`) | https://github.com/Lokathor/wide | use |
| `windows-link` | `0.2.1` | `MIT OR Apache-2.0` | `license-apache-2.0`, `license-mit` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/windows-link-0.2.1`) | https://github.com/microsoft/windows-rs | use |
| `windows-sys` | `0.61.2` | `MIT OR Apache-2.0` | `license-apache-2.0`, `license-mit` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/windows-sys-0.61.2`) | https://github.com/microsoft/windows-rs | use |
| `winnow` | `1.0.5` | `MIT` | `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/winnow-1.0.5`) | https://github.com/winnow-rs/winnow | use |
| `wit-bindgen` | `0.57.1` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-Apache-2.0_WITH_LLVM-exception`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/wit-bindgen-0.57.1`) | https://github.com/bytecodealliance/wit-bindgen | use |
| `zerocopy` | `0.8.66` | `BSD-2-Clause OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-BSD`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-0.8.66`) | https://github.com/google/zerocopy | use |
| `zerocopy-derive` | `0.8.66` | `BSD-2-Clause OR Apache-2.0 OR MIT` | `LICENSE-APACHE`, `LICENSE-BSD`, `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/zerocopy-derive-0.8.66`) | https://github.com/google/zerocopy | use |
| `zmij` | `1.0.23` | `MIT` | `LICENSE-MIT` (`/home/azureuser/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/zmij-1.0.23`) | https://github.com/dtolnay/zmij | use |

---

## 5. Python Test & Benchmark Dependencies

These packages are installed in `.venv` (testing & baseline benchmarks) and `/tmp/tket_venv` (4-tool comparison benchmark). None are bundled into or linked by the `qsynx` Rust library or `qsynx` Python extension wheel.

Key benchmark & test tools verified directly from `dist-info/licenses/`:
- **`qiskit`** (`2.6.2` in `.venv`, `2.6.3` in `/tmp/tket_venv`): `Apache-2.0` (`Copyright 2017 IBM and its contributors`), `LICENSE.txt` verified.
- **`pyzx`** (`0.10.7` in both): `Apache-2.0`, `LICENSE` verified.
- **`pytket`** (`2.18.6` in `/tmp/tket_venv`): `Apache-2.0` (`License: Apache 2`, `Classifier: License :: OSI Approved :: Apache Software License` in `METADATA`; Source: `https://github.com/quantinuum/tket`; wheel does not bundle a `LICENSE` file).
- **`pygridsynth`** (`2.0.0` in `.venv`): `MIT` (`Copyright (c) 2024-2025 Shun Yamamoto and Nobuyuki Yoshioka`), `LICENSE` verified.
- **`trasyn`** (`0.3.0` in `.venv`): `MIT` (`Copyright (c) 2025 Tianyi Hao`), `LICENSE` verified.
- **`mqt.bench`** (`2.2.3` in `.venv`): `MIT` (`Copyright (c) 2023 - 2026 Chair for Design Automation, TUM` / `Munich Quantum Software Company GmbH`), `LICENSE` verified.
- **`pytest`** (`9.2.0` in `.venv`): `MIT` (`Copyright (c) 2004 Holger Krekel and others`), `LICENSE` verified.
- **`tqdm`** (`4.70.1` / `4.70.2`): `MPL-2.0 AND MIT`, `LICENCE` verified.
- **`llvmlite`** (`0.50.0`): `BSD-2-Clause AND Apache-2.0 WITH LLVM-exception`, `LICENSE` verified.
- **`antlr4-python3-runtime`** (`4.13.2` in `.venv`, transitive via `openqasm3`): `BSD` in `METADATA` (no `LICENSE` file bundled in wheel).

### 5.1 `.venv` (71 third-party packages)

| Package | Version | License (Metadata) | License File Path | Source URL | Decision |
|---|---|---|---|---|---|
| `antlr4-python3-runtime` | `4.13.2` | BSD | _None in wheel (see METADATA)_ | Homepage, http://www.antlr.org | use (test/bench only) |
| `asttokens` | `3.0.2` | Apache 2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/asttokens-3.0.2.dist-info/licenses/LICENSE` | https://github.com/gristlabs/asttokens | use (test/bench only) |
| `cffi` | `2.1.1` | MIT-0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/cffi-2.1.1.dist-info/licenses/LICENSE` | Download, https://github.com/python-cffi/cffi/releases | use (test/bench only) |
| `clarabel` | `0.11.1` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/clarabel-0.11.1.dist-info/licenses/LICENSE.md` | Source Code, https://github.com/oxfordcontrol/Clarabel.rs | use (test/bench only) |
| `cloudpickle` | `3.1.3` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/cloudpickle-3.1.3.dist-info/licenses/LICENSE` | Homepage, https://github.com/cloudpipe/cloudpickle | use (test/bench only) |
| `comm` | `0.2.3` | BSD 3-Clause License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/comm-0.2.3.dist-info/licenses/LICENSE` | Homepage, https://github.com/ipython/comm | use (test/bench only) |
| `contourpy` | `1.3.2` | BSD 3-Clause License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/contourpy-1.3.2.dist-info/LICENSE` | Homepage, https://github.com/contourpy/contourpy | use (test/bench only) |
| `cvxpy` | `1.7.5` | Apache License, Version 2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/cvxpy-1.7.5.dist-info/licenses/LICENSE` | Homepage, https://github.com/cvxpy/cvxpy | use (test/bench only) |
| `cycler` | `0.12.1` | Copyright (c) 2015, matplotlib project | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/cycler-0.12.1.dist-info/LICENSE` | homepage, https://matplotlib.org/cycler/ | use (test/bench only) |
| `decorator` | `5.3.2` | BSD-2-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/decorator-5.3.2.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/micheles/decorator | use (test/bench only) |
| `dill` | `0.4.1` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/dill-0.4.1.dist-info/LICENSE` | https://github.com/uqfoundation/dill | use (test/bench only) |
| `exceptiongroup` | `1.3.2` | License :: OSI Approved :: MIT License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/exceptiongroup-1.3.2.dist-info/licenses/LICENSE` | Changelog, https://github.com/agronholm/exceptiongroup/blob/main/CHANGES.rst | use (test/bench only) |
| `executing` | `2.3.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/executing-2.3.0.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/alexmojaki/executing | use (test/bench only) |
| `fonttools` | `4.65.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/fonttools-4.65.0.dist-info/licenses/LICENSE` | http://github.com/fonttools/fonttools | use (test/bench only) |
| `iniconfig` | `2.3.1` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/iniconfig-2.3.1.dist-info/licenses/LICENSE` | Homepage, https://github.com/pytest-dev/iniconfig | use (test/bench only) |
| `ipython` | `8.39.0` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/ipython-8.39.0.dist-info/licenses/COPYING.rst` | Homepage, https://ipython.org | use (test/bench only) |
| `ipywidgets` | `8.1.9` | BSD 3-Clause License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/ipywidgets-8.1.9.dist-info/licenses/LICENSE` | http://jupyter.org | use (test/bench only) |
| `jedi` | `0.20.1` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/jedi-0.20.1.dist-info/LICENSE.txt` | https://github.com/davidhalter/jedi | use (test/bench only) |
| `Jinja2` | `3.1.6` | License :: OSI Approved :: BSD License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/jinja2-3.1.6.dist-info/licenses/LICENSE.txt` | Source, https://github.com/pallets/jinja/ | use (test/bench only) |
| `joblib` | `1.6.0` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/joblib-1.6.0.dist-info/licenses/LICENSE.txt` | Homepage, https://joblib.readthedocs.io | use (test/bench only) |
| `jupyterlab_widgets` | `3.0.17` | Copyright (c) 2015 Project Jupyter Contributors | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/../../../share/jupyter/labextensions/@jupyter-widgets/jupyterlab-manager/static/third-party-licenses.json` | Homepage, https://github.com/jupyter-widgets/ipywidgets | use (test/bench only) |
| `kiwisolver` | `1.5.1` | ========================= | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/kiwisolver-1.5.1.dist-info/licenses/LICENSE` | homepage, https://github.com/nucleic/kiwi | use (test/bench only) |
| `lark` | `1.3.1` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/lark-1.3.1.dist-info/licenses/LICENSE` | Homepage, https://github.com/lark-parser/lark | use (test/bench only) |
| `llvmlite` | `0.50.0` | BSD-2-Clause AND Apache-2.0 WITH LLVM-exception | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/llvmlite-0.50.0.dist-info/licenses/LICENSE` | http://llvmlite.readthedocs.io | use (test/bench only) |
| `MarkupSafe` | `3.0.4` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/markupsafe-3.0.4.dist-info/licenses/LICENSE.txt` | Source, https://github.com/pallets/markupsafe/ | use (test/bench only) |
| `matplotlib` | `3.10.9` | License agreement for matplotlib versions 1.3.0 and later | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/matplotlib-3.10.9.dist-info/LICENSE` | Homepage, https://matplotlib.org | use (test/bench only) |
| `matplotlib-inline` | `0.2.2` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/matplotlib_inline-0.2.2.dist-info/licenses/LICENSE` | Homepage, https://github.com/ipython/matplotlib-inline | use (test/bench only) |
| `mpmath` | `1.4.1` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/mpmath-1.4.1.dist-info/licenses/LICENSE` | Homepage, https://mpmath.org/ | use (test/bench only) |
| `mqt.bench` | `2.2.3` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/mqt_bench-2.2.3.dist-info/licenses/LICENSE` | Homepage, https://github.com/munich-quantum-toolkit/bench | use (test/bench only) |
| `networkx` | `3.4.2` | License :: OSI Approved :: BSD License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/networkx-3.4.2.dist-info/LICENSE.txt` | Homepage, https://networkx.org/ | use (test/bench only) |
| `numba` | `0.68.1` | BSD | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/numba-0.68.1.dist-info/licenses/LICENSE` | https://numba.pydata.org | use (test/bench only) |
| `numpy` | `2.2.6` | Copyright (c) 2005-2024, NumPy Developers. | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/numpy-2.2.6.dist-info/LICENSE.txt` | homepage, https://numpy.org | use (test/bench only) |
| `openqasm3` | `1.0.2` | Apache 2.0 Software License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/openqasm3-1.0.2.dist-info/licenses/LICENSE.txt` | https://github.com/openqasm/openqasm | use (test/bench only) |
| `osqp` | `1.1.3` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/osqp-1.1.3.dist-info/licenses/LICENSE` | Homepage, https://osqp.org/ | use (test/bench only) |
| `packaging` | `26.4` | Apache-2.0 OR BSD-2-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/packaging-26.4.dist-info/licenses/LICENSE` | Source, https://github.com/pypa/packaging | use (test/bench only) |
| `parso` | `0.8.7` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/parso-0.8.7.dist-info/LICENSE.txt` | https://github.com/davidhalter/parso | use (test/bench only) |
| `pexpect` | `4.9.0` | ISC license | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pexpect-4.9.0.dist-info/LICENSE` | https://pexpect.readthedocs.io/ | use (test/bench only) |
| `pillow` | `12.3.0` | MIT-CMU | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pillow-12.3.0.dist-info/licenses/LICENSE` | Changelog, https://github.com/python-pillow/Pillow/releases | use (test/bench only) |
| `pip` | `22.0.2` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pip-22.0.2.dist-info/LICENSE.txt` | https://pip.pypa.io/ | use (test/bench only) |
| `pluggy` | `1.7.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pluggy-1.7.0.dist-info/licenses/LICENSE` | Homepage, https://github.com/pytest-dev/pluggy | use (test/bench only) |
| `prompt_toolkit` | `3.0.53` | License :: OSI Approved :: BSD License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/prompt_toolkit-3.0.53.dist-info/licenses/LICENSE` | Homepage, https://github.com/prompt-toolkit/python-prompt-toolkit | use (test/bench only) |
| `psutil` | `7.2.2` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/psutil-7.2.2.dist-info/LICENSE` | https://github.com/giampaolo/psutil | use (test/bench only) |
| `ptyprocess` | `0.7.0` | UNKNOWN | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/ptyprocess-0.7.0.dist-info/LICENSE` | https://github.com/pexpect/ptyprocess | use (test/bench only) |
| `pure_eval` | `0.2.4` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pure_eval-0.2.4.dist-info/licenses/LICENSE.txt` | http://github.com/alexmojaki/pure_eval | use (test/bench only) |
| `pycparser` | `3.11` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pycparser-3.11.dist-info/licenses/LICENSE` | Homepage, https://github.com/eliben/pycparser | use (test/bench only) |
| `Pygments` | `2.21.0` | BSD-2-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pygments-2.21.0.dist-info/licenses/LICENSE` | Homepage, https://pygments.org | use (test/bench only) |
| `pygridsynth` | `2.0.0` | MIT License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pygridsynth-2.0.0.dist-info/licenses/LICENSE` | Homepage, https://github.com/quantum-programming/pygridsynth | use (test/bench only) |
| `pyparsing` | `3.3.3` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pyparsing-3.3.3.dist-info/licenses/LICENSE` | Homepage, https://github.com/pyparsing/pyparsing/ | use (test/bench only) |
| `pyperclip` | `1.11.0` | BSD | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pyperclip-1.11.0.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/asweigart/pyperclip | use (test/bench only) |
| `pytest` | `9.2.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pytest-9.2.0.dist-info/licenses/LICENSE` | Homepage, https://docs.pytest.org/en/latest/ | use (test/bench only) |
| `python-dateutil` | `3.0.0` | Dual License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/python_dateutil-3.0.0.dist-info/licenses/LICENSE` | https://github.com/dateutil/dateutil | use (test/bench only) |
| `pyzx` | `0.10.7` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/pyzx-0.10.7.dist-info/licenses/LICENSE` | Homepage, https://github.com/zxcalc/pyzx | use (test/bench only) |
| `qiskit` | `2.6.2` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/qiskit-2.6.2.dist-info/licenses/LICENSE.txt` | Homepage, https://www.ibm.com/quantum/qiskit | use (test/bench only) |
| `qiskit-qasm3-import` | `0.6.0` | Apache 2.0 License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/qiskit_qasm3_import-0.6.0.dist-info/licenses/LICENSE` | https://github.com/Qiskit/qiskit-qasm3-import | use (test/bench only) |
| `rustworkx` | `0.18.1` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/rustworkx-0.18.1.dist-info/licenses/LICENSE` | issues, https://github.com/Qiskit/rustworkx/issues | use (test/bench only) |
| `scikit-learn` | `1.7.2` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/scikit_learn-1.7.2.dist-info/licenses/COPYING` | homepage, https://scikit-learn.org | use (test/bench only) |
| `scipy` | `1.15.3` | Copyright (c) 2001-2002 Enthought, Inc. 2003-2024, SciPy Developers. | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/scipy-1.15.3.dist-info/LICENSE.txt` | homepage, https://scipy.org/ | use (test/bench only) |
| `scs` | `3.3.2` | MIT License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/scs-3.3.2.dist-info/LICENSE` | _PyPI_ | use (test/bench only) |
| `setuptools` | `59.6.0` | UNKNOWN | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/setuptools-59.6.0.dist-info/LICENSE` | https://github.com/pypa/setuptools | use (test/bench only) |
| `six` | `1.17.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/six-1.17.0.dist-info/LICENSE` | https://github.com/benjaminp/six | use (test/bench only) |
| `stack-data` | `0.6.3` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/stack_data-0.6.3.dist-info/LICENSE.txt` | http://github.com/alexmojaki/stack_data | use (test/bench only) |
| `stevedore` | `5.8.0` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/stevedore-5.8.0.dist-info/licenses/LICENSE` | Homepage, https://docs.openstack.org/stevedore | use (test/bench only) |
| `threadpoolctl` | `3.8.0` | BSD-3-Clause | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/threadpoolctl-3.8.0.dist-info/licenses/LICENSE` | homepage, https://github.com/joblib/threadpoolctl | use (test/bench only) |
| `tomli` | `2.5.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/tomli-2.5.0.dist-info/licenses/LICENSE` | Changelog, https://github.com/hukkin/tomli/blob/master/CHANGELOG.md | use (test/bench only) |
| `tqdm` | `4.70.1` | MPL-2.0 AND MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/tqdm-4.70.1.dist-info/licenses/LICENCE` | homepage, https://tqdm.github.io | use (test/bench only) |
| `traitlets` | `5.16.1` | BSD 3-Clause License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/traitlets-5.16.1.dist-info/licenses/LICENSE` | Homepage, https://github.com/ipython/traitlets | use (test/bench only) |
| `trasyn` | `0.3.0` | MIT | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/trasyn-0.3.0.dist-info/licenses/LICENSE` | Repository, https://github.com/haoty/trasyn | use (test/bench only) |
| `typing_extensions` | `4.16.0` | PSF-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/typing_extensions-4.16.0.dist-info/licenses/LICENSE` | Bug Tracker, https://github.com/python/typing_extensions/issues | use (test/bench only) |
| `tzdata` | `2026.6` | Apache-2.0 | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/tzdata-2026.6.dist-info/licenses/LICENSE` | https://github.com/python/tzdata | use (test/bench only) |
| `wcwidth` | `0.9.5` | License :: OSI Approved :: MIT License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/wcwidth-0.9.5.dist-info/licenses/LICENSE` | Homepage, https://github.com/jquast/wcwidth | use (test/bench only) |
| `widgetsnbextension` | `4.0.16` | BSD 3-Clause License | `/home/azureuser/dev/qsynx/.venv/lib/python3.10/site-packages/../../../share/jupyter/nbextensions/jupyter-js-widgets/extension.js.LICENSE.txt` | http://jupyter.org | use (test/bench only) |

### 5.2 `/tmp/tket_venv` (41 third-party packages)

| Package | Version | License (Metadata) | License File Path | Source URL | Decision |
|---|---|---|---|---|---|
| `asttokens` | `3.0.2` | Apache 2.0 | `/tmp/tket_venv/lib/python3.10/site-packages/asttokens-3.0.2.dist-info/licenses/LICENSE` | https://github.com/gristlabs/asttokens | use (test/bench only) |
| `comm` | `0.2.3` | BSD 3-Clause License | `/tmp/tket_venv/lib/python3.10/site-packages/comm-0.2.3.dist-info/licenses/LICENSE` | Homepage, https://github.com/ipython/comm | use (test/bench only) |
| `decorator` | `5.3.2` | BSD-2-Clause | `/tmp/tket_venv/lib/python3.10/site-packages/decorator-5.3.2.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/micheles/decorator | use (test/bench only) |
| `dill` | `0.4.1` | BSD-3-Clause | `/tmp/tket_venv/lib/python3.10/site-packages/dill-0.4.1.dist-info/LICENSE` | https://github.com/uqfoundation/dill | use (test/bench only) |
| `exceptiongroup` | `1.3.2` | License :: OSI Approved :: MIT License | `/tmp/tket_venv/lib/python3.10/site-packages/exceptiongroup-1.3.2.dist-info/licenses/LICENSE` | Changelog, https://github.com/agronholm/exceptiongroup/blob/main/CHANGES.rst | use (test/bench only) |
| `executing` | `2.3.0` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/executing-2.3.0.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/alexmojaki/executing | use (test/bench only) |
| `graphviz` | `0.21` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/graphviz-0.21.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/xflr6/graphviz | use (test/bench only) |
| `ipython` | `8.39.0` | BSD-3-Clause | `/tmp/tket_venv/lib/python3.10/site-packages/ipython-8.39.0.dist-info/licenses/COPYING.rst` | Homepage, https://ipython.org | use (test/bench only) |
| `ipywidgets` | `8.1.9` | BSD 3-Clause License | `/tmp/tket_venv/lib/python3.10/site-packages/ipywidgets-8.1.9.dist-info/licenses/LICENSE` | http://jupyter.org | use (test/bench only) |
| `jedi` | `0.20.2` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/jedi-0.20.2.dist-info/licenses/LICENSE.txt` | https://github.com/davidhalter/jedi | use (test/bench only) |
| `Jinja2` | `3.1.6` | License :: OSI Approved :: BSD License | `/tmp/tket_venv/lib/python3.10/site-packages/jinja2-3.1.6.dist-info/licenses/LICENSE.txt` | Source, https://github.com/pallets/jinja/ | use (test/bench only) |
| `jupyterlab_widgets` | `3.0.17` | Copyright (c) 2015 Project Jupyter Contributors | `/tmp/tket_venv/lib/python3.10/site-packages/../../../share/jupyter/labextensions/@jupyter-widgets/jupyterlab-manager/static/third-party-licenses.json` | Homepage, https://github.com/jupyter-widgets/ipywidgets | use (test/bench only) |
| `lark` | `1.3.1` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/lark-1.3.1.dist-info/licenses/LICENSE` | Homepage, https://github.com/lark-parser/lark | use (test/bench only) |
| `MarkupSafe` | `3.0.4` | BSD-3-Clause | `/tmp/tket_venv/lib/python3.10/site-packages/markupsafe-3.0.4.dist-info/licenses/LICENSE.txt` | Source, https://github.com/pallets/markupsafe/ | use (test/bench only) |
| `matplotlib-inline` | `0.2.2` | BSD-3-Clause | `/tmp/tket_venv/lib/python3.10/site-packages/matplotlib_inline-0.2.2.dist-info/licenses/LICENSE` | Homepage, https://github.com/ipython/matplotlib-inline | use (test/bench only) |
| `mpmath` | `1.3.0` | BSD | `/tmp/tket_venv/lib/python3.10/site-packages/mpmath-1.3.0.dist-info/LICENSE` | http://mpmath.org/ | use (test/bench only) |
| `networkx` | `3.4.2` | License :: OSI Approved :: BSD License | `/tmp/tket_venv/lib/python3.10/site-packages/networkx-3.4.2.dist-info/LICENSE.txt` | Homepage, https://networkx.org/ | use (test/bench only) |
| `numpy` | `2.2.6` | Copyright (c) 2005-2024, NumPy Developers. | `/tmp/tket_venv/lib/python3.10/site-packages/numpy-2.2.6.dist-info/LICENSE.txt` | homepage, https://numpy.org | use (test/bench only) |
| `parso` | `0.8.8` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/parso-0.8.8.dist-info/LICENSE.txt` | https://github.com/davidhalter/parso | use (test/bench only) |
| `pexpect` | `4.9.0` | ISC license | `/tmp/tket_venv/lib/python3.10/site-packages/pexpect-4.9.0.dist-info/LICENSE` | https://pexpect.readthedocs.io/ | use (test/bench only) |
| `pip` | `22.0.2` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/pip-22.0.2.dist-info/LICENSE.txt` | https://pip.pypa.io/ | use (test/bench only) |
| `prompt_toolkit` | `3.0.53` | License :: OSI Approved :: BSD License | `/tmp/tket_venv/lib/python3.10/site-packages/prompt_toolkit-3.0.53.dist-info/licenses/LICENSE` | Homepage, https://github.com/prompt-toolkit/python-prompt-toolkit | use (test/bench only) |
| `ptyprocess` | `0.7.0` | UNKNOWN | `/tmp/tket_venv/lib/python3.10/site-packages/ptyprocess-0.7.0.dist-info/LICENSE` | https://github.com/pexpect/ptyprocess | use (test/bench only) |
| `pure_eval` | `0.2.4` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/pure_eval-0.2.4.dist-info/licenses/LICENSE.txt` | http://github.com/alexmojaki/pure_eval | use (test/bench only) |
| `Pygments` | `2.21.1` | BSD-2-Clause | `/tmp/tket_venv/lib/python3.10/site-packages/pygments-2.21.1.dist-info/licenses/LICENSE` | Homepage, https://pygments.org | use (test/bench only) |
| `pyperclip` | `1.11.0` | BSD | `/tmp/tket_venv/lib/python3.10/site-packages/pyperclip-1.11.0.dist-info/licenses/LICENSE.txt` | Homepage, https://github.com/asweigart/pyperclip | use (test/bench only) |
| `pytket` | `2.18.6` | Apache 2 | _None in wheel (see METADATA)_ | Source, https://github.com/quantinuum/tket | use (test/bench only) |
| `pyzx` | `0.10.7` | Apache-2.0 | `/tmp/tket_venv/lib/python3.10/site-packages/pyzx-0.10.7.dist-info/licenses/LICENSE` | Homepage, https://github.com/zxcalc/pyzx | use (test/bench only) |
| `qiskit` | `2.6.3` | Apache-2.0 | `/tmp/tket_venv/lib/python3.10/site-packages/qiskit-2.6.3.dist-info/licenses/LICENSE.txt` | Homepage, https://www.ibm.com/quantum/qiskit | use (test/bench only) |
| `qwasm` | `1.0.1` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/qwasm-1.0.1.dist-info/LICENSE` | https://github.com/CQCL/qwasm | use (test/bench only) |
| `rustworkx` | `0.18.1` | Apache-2.0 | `/tmp/tket_venv/lib/python3.10/site-packages/rustworkx-0.18.1.dist-info/licenses/LICENSE` | issues, https://github.com/Qiskit/rustworkx/issues | use (test/bench only) |
| `scipy` | `1.15.3` | Copyright (c) 2001-2002 Enthought, Inc. 2003-2024, SciPy Developers. | `/tmp/tket_venv/lib/python3.10/site-packages/scipy-1.15.3.dist-info/LICENSE.txt` | homepage, https://scipy.org/ | use (test/bench only) |
| `setuptools` | `59.6.0` | UNKNOWN | `/tmp/tket_venv/lib/python3.10/site-packages/setuptools-59.6.0.dist-info/LICENSE` | https://github.com/pypa/setuptools | use (test/bench only) |
| `stack-data` | `0.6.3` | MIT | `/tmp/tket_venv/lib/python3.10/site-packages/stack_data-0.6.3.dist-info/LICENSE.txt` | http://github.com/alexmojaki/stack_data | use (test/bench only) |
| `stevedore` | `5.8.0` | Apache-2.0 | `/tmp/tket_venv/lib/python3.10/site-packages/stevedore-5.8.0.dist-info/licenses/LICENSE` | Homepage, https://docs.openstack.org/stevedore | use (test/bench only) |
| `sympy` | `1.14.0` | BSD | `/tmp/tket_venv/lib/python3.10/site-packages/sympy-1.14.0.dist-info/licenses/LICENSE` | https://sympy.org | use (test/bench only) |
| `tqdm` | `4.70.2` | MPL-2.0 AND MIT | `/tmp/tket_venv/lib/python3.10/site-packages/tqdm-4.70.2.dist-info/licenses/LICENCE` | homepage, https://tqdm.github.io | use (test/bench only) |
| `traitlets` | `5.16.1` | BSD 3-Clause License | `/tmp/tket_venv/lib/python3.10/site-packages/traitlets-5.16.1.dist-info/licenses/LICENSE` | Homepage, https://github.com/ipython/traitlets | use (test/bench only) |
| `typing_extensions` | `4.16.0` | PSF-2.0 | `/tmp/tket_venv/lib/python3.10/site-packages/typing_extensions-4.16.0.dist-info/licenses/LICENSE` | Bug Tracker, https://github.com/python/typing_extensions/issues | use (test/bench only) |
| `wcwidth` | `0.9.6` | License :: OSI Approved :: MIT License | `/tmp/tket_venv/lib/python3.10/site-packages/wcwidth-0.9.6.dist-info/licenses/LICENSE` | Homepage, https://github.com/jquast/wcwidth | use (test/bench only) |
| `widgetsnbextension` | `4.0.16` | BSD 3-Clause License | `/tmp/tket_venv/lib/python3.10/site-packages/../../../share/jupyter/nbextensions/jupyter-js-widgets/extension.js.LICENSE.txt` | http://jupyter.org | use (test/bench only) |

---

## 6. Benchmark Circuits (`bench/circuits/`)

All 15 circuits in `bench/circuits/` were generated deterministically by `bench/generate_circuits.py` (with `np.random.seed(42)`):
- `ising_3q`, `ising_8q`, `heisenberg_3q`, `heisenberg_8q`, `uccsd_4q`, `uccsd_8q`: Constructed directly in `bench/generate_circuits.py` using `qiskit` (`Apache-2.0`) `QuantumCircuit` and `transpile(..., optimization_level=0)`.
- `qpe_10q`, `qpe_16q`, `qpe_20q`, `qft_10q`, `qft_20q`, `qft_30q`, `qaoa_8q`, `qaoa_12q`, `vqe_su2_8q`: Generated via `mqt.bench` `2.2.3` (`MIT`) `get_benchmark(..., BenchmarkLevel.INDEP)` and lowered via `qiskit` (`Apache-2.0`).
- **Decision**: **use** (all generated from permissive `Apache-2.0` / `MIT` tooling and workspace code).

---

## 7. Planned Step 2 Sources, Papers & Patent Assessment

### 7.1 Libraries & Papers Planned for Step 2

| Item | Type | License / Status | Source / Citation | Decision |
|---|---|---|---|---|
| `nalgebra` `0.34.2` (optional) | Rust crate (already in `Cargo.lock`) | `Apache-2.0` | https://github.com/dimforge/nalgebra | **use** (or implement 4x4 KAK directly in `qsynx-core` using `num-complex`) |
| **Ross & Selinger (2014/2016)** — *Optimal ancilla-free Clifford+T approximation of z-rotations* | Academic paper (already used via `rsgridsynth`) | Published paper (`arXiv:1403.2975`, QIC 16:901–953) | https://arxiv.org/abs/1403.2975 | **use** |
| **Kraus & Cirac (2001)** — *Optimal creation of entanglement using a two-qubit gate* | Academic paper (Weyl chamber / Makhlin invariants) | Published paper (`arXiv:quant-ph/0011050`, PRA 63, 062309) | https://arxiv.org/abs/quant-ph/0011050 | **use** |
| **Vidal & Dawson (2004)** — *Universal quantum circuit for two-qubit transformations with three controlled-NOT gates* | Academic paper (3-CNOT KAK synthesis) | Published paper (`arXiv:quant-ph/0307177`, PRA 69, 010301) | https://arxiv.org/abs/quant-ph/0307177 | **use** |
| **Vatan & Williams (2004)** — *Optimal quantum circuits for general two-qubit gates* | Academic paper (0/1/2/3-CNOT KAK optimality) | Published paper (`arXiv:quant-ph/0308006`, PRA 69, 032315) | https://arxiv.org/abs/quant-ph/0308006 | **use** |
| **Tucci (2005)** — *An Introduction to Cartan's KAK Decomposition for QC Programmers* | Academic paper (numerical KAK algorithm via magic-basis SVD/eigendecomposition) | Published paper (`arXiv:quant-ph/0507171`) | https://arxiv.org/abs/quant-ph/0507171 | **use** |
| **Cross et al. (2019)** — *Validating quantum computers using randomized model circuits* | Academic paper (Weyl chamber coordinates & 0/1/2/3-CNOT conditions) | Published paper (`arXiv:1811.12926`, PRA 100, 032328) | https://arxiv.org/abs/1811.12926 | **use** |
| **Cowtan, Dilkes, Duncan, Simmons, Sivarajah (2020)** — *Phase Gadget Synthesis for Shallow Circuits* | Academic paper (Pauli-exponential / phase-gadget CNOT ladder cancellation & commuting term ordering) | Published paper (`arXiv:1906.01734`, EPTCS 318) | https://arxiv.org/abs/1906.01734 | **use** (clean-room implementation; see patent note below) |
| **Kissinger & van de Wetering (2020)** — *Reducing the number of non-Clifford gates in quantum circuits* | Academic paper (ZX phase teleportation / phase-gadget merging) | Published paper (`arXiv:1903.10477`, PRA 102, 022406) | https://arxiv.org/abs/1903.10477 | **use** (if needed; see patent note below) |
| **Amy, Maslov, Mosca (2014)** (`T-par`, `arXiv:1303.2042`) & **Nam, Ross, Su, Childs, Maslov (2018)** (`arXiv:1710.07345`) | Academic papers (phase-polynomial / rotation merging) | Published papers | https://arxiv.org/abs/1303.2042, https://arxiv.org/abs/1710.07345 | **use** (only if T-count needs it; see patent note below) |

### 7.2 Potential Patent Flags

For transparency and legal review before Step 2 implementation or commercial distribution:

1. **KAK / Cartan Decomposition for 2-Qubit Resynthesis**:
   - **Prior Art**: Cartan's KAK decomposition on $SU(4)$ is classical mathematics, and its quantum 2-qubit circuit synthesis (Kraus–Cirac 2001, Vidal–Dawson 2004, Vatan–Williams 2004, Tucci 2005) is >20-year-old public academic prior art (any patents filed in 2001–2005 would be expired by 2025–2026).
   - **Patent Flag**: Newer patents exist around *hardware-specific*, *approximate*, or *parametric/pulse-level* 2-qubit decompositions (e.g., IBM, Quantinuum, Rigetti filings on echo-cross-resonance / $\sqrt{\text{iSWAP}}$ / approximate Weyl-chamber synthesis). **Mitigation**: Implement strictly standard exact `{1q, CNOT}` KAK decomposition from Vatan & Williams (2004) / Vidal & Dawson (2004) / Tucci (2005).
2. **Phase-Gadget / Pauli-Exponential CNOT Cancellation (`arXiv:1906.01734`)**:
   - **Patent Flag**: Quantinuum / Cambridge Quantum Computing (Cowtan et al.) and major quantum vendors (IBM, Google, Microsoft) hold patents in Pauli-exponential / Trotter / UCCSD circuit synthesis and CNOT-tree / Gray-code parity-network optimization. Note that `tket` itself is Apache-2.0 (which includes a patent grant for `tket`'s code), whereas a clean-room implementation from `arXiv:1906.01734` does not automatically carry a patent license from third-party patent holders.
3. **Phase-Polynomial / Rotation Merging & ZX Phase Teleportation (`T-par`, Nam et al. 2018, `arXiv:1903.10477`)**:
   - **Patent Flag**: Various patents exist around T-count reduction, phase-polynomial synthesis, CNOT-dihedral optimization, and ZX-calculus circuit optimization (e.g., Microsoft, IBM, Univ. of Waterloo). Only planned if T-count needs it (currently T-count already passes the 10% par bar on all 15 benchmark circuits).
4. **Ross–Selinger `gridsynth` (`arXiv:1403.2975`)**:
   - **Status**: Published academic algorithm (2014), implemented in `rsgridsynth` (`MIT`, IBM/Yamamoto/Yoshioka). No known blocking patent asserted on `gridsynth` itself, though general fault-tolerant compilation/QEC patents exist across the industry.

---

## 8. Competitor Comparison & Licensing Analysis

### 8.1 Summary Table

| Competitor | Actual License Verified | Open vs. Proprietary | Parts That Close Our 2-Qubit (CNOT) Gap | Call Library vs. Port Method |
|---|---|---|---|---|
| **Qiskit** (IBM, v2.6.2 / v2.6.3) | `Apache-2.0` (verified in `.venv/.../qiskit-2.6.2.dist-info/licenses/LICENSE.txt` and `/tmp/tket_venv/.../qiskit-2.6.3.dist-info/licenses/LICENSE.txt`, Copyright 2017 IBM and its contributors) | **Open**: Full transpiler, Rust accelerator (`qiskit._accelerate`), KAK/2Q synthesis, Solovay-Kitaev, Clifford+T passes. **Proprietary**: IBM Quantum cloud runtime/backends (not part of `qiskit` OSS package). | `Collect2qBlocks` + `ConsolidateBlocks` + `TwoQubitBasisDecomposer` (KAK/Weyl decomposition of 2-qubit `{1q, CX}` blocks, closing `heisenberg_3q`, `heisenberg_8q`, `qft_30q`) and `CommutativeCancellation` / `OptimizeCliffords`. | **Port the method** (clean-room Rust KAK in `qsynx-core` from Vatan & Williams 2004 / Cross et al. 2019). Do not call Qiskit at compile time (would break QSynx's Rust-native, SDK-agnostic CLI/core). |
| **tket / pytket / tket2** (Quantinuum, v2.18.6) | `Apache-2.0` (verified in `/tmp/tket_venv/.../pytket-2.18.6.dist-info/METADATA` `License: Apache 2` and `Quantinuum/tket` `LICENCE.md` on GitHub) | **Open**: Core C++ `tket`, Python `pytket`, Rust `tket2`, all peephole & Pauli-gadget passes. **Proprietary**: Quantinuum hardware backends / Nexus cloud services. | `KAKDecomposition` / `PeepholeOptimise2Q` / `FullPeepholeOptimise` (2Q KAK resynthesis) and `PauliSimp` / `GreedyPauliSimp` / `GuidedPauliSimp` (Pauli-exponential / phase-gadget CNOT ladder cancellation & term ordering, closing `uccsd_4q`, `uccsd_8q`). | **Port the method** (clean-room Rust KAK + phase-gadget CNOT cancellation from Cowtan et al. 2020 `arXiv:1906.01734`). Calling `pytket` (C++/Python) would break Rust-native compilation. |
| **PyZX** (zxcalc, v0.10.7) | `Apache-2.0` (verified in `.venv/.../pyzx-0.10.7.dist-info/licenses/LICENSE`) | **Open**: Entire ZX-calculus optimizer, `full_reduce`, `teleport_reduce`, `phase_polynomial` / TODD, Clifford+T extraction. **Proprietary**: None. | `phase_teleport` / `full_reduce` + circuit extraction (can reduce T-count and some CNOTs, though ZX extraction can sometimes increase CNOTs on non-phase-poly circuits; `phase_gadget` / `teleport_reduce` preserves CNOT backbone). | **Port the method** (only if needed for T-count or phase-gadget merging, from Kissinger & van de Wetering 2020 `arXiv:1903.10477`). Keep PyZX strictly as a benchmark baseline. |
| **BQSKit** (LBNL / UC Regents & MIT) | `BSD-3-Clause` (verified via `BQSKit/bqskit` `LICENSE` on GitHub: Copyright (c) 2021, The Regents of the University of California, through LBNL, and MIT) | **Open**: Entire Python/Rust toolkit (`bqskit`, `bqskitrs`), partitioning, QSearch, LEAP, QFAST, KAK/2Q instantiation. **Proprietary**: None. | 2-qubit unitary synthesis & numerical/exact KAK instantiation on partitioned 2Q blocks; multi-qubit numerical synthesis (`QSearch`/`LEAP`) for small blocks. | **Port the method** (standard exact 2Q KAK is simpler, faster, and deterministic without numerical search overhead). Do not call BQSKit at runtime. |
| **Cirq** (Google / `quantumlib/Cirq`) | `Apache-2.0` (verified via `quantumlib/Cirq` `LICENSE` on GitHub) | **Open**: Entire Cirq framework, `kak_decomposition`, `two_qubit_matrix_to_ion_operations` / `two_qubit_matrix_to_cz_operations` / CX KAK, optimizers. **Proprietary**: Google Quantum AI hardware/cloud service. | `cirq.kak_decomposition` + 2Q CX resynthesis (2-qubit Cartan/KAK decomposition for `{1q, CX}` blocks). | **Port the method** (clean-room Rust KAK in `qsynx-core` from Tucci 2005 / Vatan & Williams 2004). Do not depend on Python Cirq. |
| **Classiq** (Classiq Technologies) | **Proprietary SaaS** for `classiq` Python SDK & cloud synthesis engine (verified on PyPI `Other/Proprietary License` and `classiq.io` Terms of Use); **`MIT`** only for `Classiq/classiq-library` (algorithm examples on GitHub) | **Open**: `Classiq/classiq-library` (MIT, high-level Qmod algorithm examples). **Proprietary**: `classiq` Python SDK (client) and the entire cloud-hosted synthesis/optimization engine (functional synthesis, fault-tolerance engine, circuit optimization). | High-level functional synthesis & resource-constrained compilation (performed server-side in Classiq's proprietary cloud engine; not open-source). | **Don't use / Don't call** (proprietary SaaS, prohibits reverse-engineering/redistribution, and incompatible with offline/open/SDK-agnostic QSynx). |

### 8.2 Architectural Takeaway for Step 2

- **Never call** any competitor library (`qiskit`, `pytket`, `pyzx`, `bqskit`, `cirq`, `classiq`) from `qsynx-core` / `qsynx-synth` / `qsynx-cli` / `qsynx-py`: QSynx must remain a standalone, SDK-agnostic, Rust-native compiler.
- **Clean-room port of published methods**:
  1. **2-Qubit KAK Resynthesis** (to close `heisenberg_3q`, `heisenberg_8q`, `qft_30q`): Implement exact `{1q, CNOT}` Cartan/KAK decomposition directly in `qsynx-core` from **Vatan & Williams (2004)**, **Vidal & Dawson (2004)**, **Tucci (2005)**, and **Cross et al. (2019)** (optionally using `nalgebra` `0.34.2` `Apache-2.0`, already in `Cargo.lock`, for 4×4 matrix/eigen operations).
  2. **Phase-Gadget / Pauli-Exponential CNOT Cancellation** (to close `uccsd_4q`, `uccsd_8q`): Implement Pauli-exponential grouping, commuting term ordering, and CNOT-ladder cancellation in `qsynx-core` from **Cowtan et al. (2020)** (`arXiv:1906.01734`).

---

**STOPPED FOR APPROVAL**: Please review `SOURCES_AND_LICENSES.md` and confirm approval to proceed to **Step 2: Build** (KAK 2-qubit resynthesis + phase-gadget CNOT cancellation if needed).
