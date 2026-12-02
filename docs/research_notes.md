# Phase 0 Research Notes & Baseline License Audit

## 1. Literature Summary

### Ross & Selinger — *Optimal ancilla-free Clifford+T approximation of z-rotations* (`arXiv:1403.2975`)
- **Problem**: Approximate a single-qubit $R_z(\theta) = \exp(-i\theta Z / 2)$ up to operator-norm / diamond-norm / trace-distance error $\epsilon$ using ancilla-free Clifford+T sequences.
- **Ring Formulation**: Exact Clifford+T single-qubit unitaries correspond to matrices over $\mathbb{D}[\omega] = \mathbb{Z}[1/\sqrt{2}, i]$ where $\omega = e^{i\pi/4}$.
  - A unitary $U = \frac{1}{\sqrt{2}^k} \begin{pmatrix} u & -t^\dagger \\ t & u^\dagger \end{pmatrix}$ with $u, t \in \mathbb{Z}[\omega]$ and $|u|^2 + |t|^2 = 2^k$.
  - The T-count is directly governed by the least denominator exponent (LDE) $k$ (specifically $2k - 2$ or $2k$ depending on normal form).
- **2D Grid Problem & Uprightness**:
  - Proximity to $R_z(\theta)$ defines a bounded convex region $A$ in $\mathbb{C} \cong \mathbb{R}^2$ (a circular cap/ellipse) and its Galois conjugate $(\cdot)^\bullet$ defines a unit-disk constraint region $B$ ($|u^\bullet|^2 \le 2^k$).
  - Skewed regions are normalized via discrete lattice automorphisms (grid operators $R, A, B, X, K, Z$) to reach $M$-uprightness ($\text{area}(A)/\text{area}(\text{BBox}(A)) \ge M$) in $O(\log(1/M))$ steps.
  - Once upright, candidate $u \in \mathbb{Z}[\omega]$ are enumerated in $O(\log(1/\epsilon))$ expected time, solved for $t$ via norm equation $t^\dagger t = 2^k - |u|^2$ (exact with factoring oracle, near-optimal without), and converted to Clifford+T via exact synthesis.
- **Asymptotic T-count**: $3\log_2(1/\epsilon) + O(\log\log(1/\epsilon))$ (vs. Solovay-Kitaev $O(\log^{3.97}(1/\epsilon))$).

### Hao, Xu, & Tannu — *Reducing T Gates with Unitary Synthesis* (`trasyn`, `arXiv:2503.15843`)
- **Problem**: Synthesizing arbitrary single-qubit unitaries ($U_3$ / Euler decomposition $R_z(\phi) R_x(\theta) R_z(\lambda)$) by decomposing each rotation separately with `gridsynth` incurs roughly $3\times$ T-count overhead compared to synthesizing the full $2\times 2$ unitary directly.
- **Method**: Tensor-network (MPS) guided search over Clifford+T gate sequences directly approximating the target $2\times 2$ unitary $U \in SU(2)$ up to global phase.
- **Reported Gains**: Up to $3.5\times$ T-count reduction, $7\times$ Clifford reduction, and lower infidelity vs. per-rotation Euler + gridsynth decomposition.

### Kissinger & van de Wetering — *Reducing T-count with the ZX-calculus* (`arXiv:1903.10477`)
- **Problem**: Reduce T-count across multi-qubit circuits beyond local peephole rules.
- **Method**:
  1. Convert circuit to a graph-like ZX-diagram (Z-spiders connected by Hadamard edges).
  2. Apply **spider fusion**, **local complementation** (eliminating $\pm\pi/2$ Clifford spiders), and **pivoting** (eliminating Clifford pairs).
  3. **Phase teleportation**: Non-Clifford phases propagate non-locally through the graph structure, allowing phase gadgets with identical parity support to fuse and cancel without changing the CNOT backbone.
  4. Circuit extraction (or phase-gadget-only teleportation keeping original Clifford skeleton).

---

## 2. Third-Party Licenses & Baseline Isolation

Per Ground Rule 3, third-party tools are used strictly as external baselines or vetted dependencies (no code copied into `qsynx` crates):
- `qiskit`: Apache-2.0
- `pygridsynth`: MIT
- `rsgridsynth`: MIT (`crates.io` v0.2.2)
- `pyzx`: Apache-2.0
- `trasyn`: MIT
- `mqt-bench`: MIT

Exact installed versions will be pinned in `bench/requirements-baselines.txt` and `bench/rsgridsynth_runner/Cargo.toml` / `Cargo.lock`.
