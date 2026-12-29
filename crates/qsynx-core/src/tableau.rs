use crate::error::QsynxError;
use crate::ir::{Circuit, Clifford1q, Gate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pauli1q {
    I,
    X,
    Y,
    Z,
}

impl Pauli1q {
    pub(crate) fn conj_1q(self, gate: Clifford1q) -> (bool, Self) {
        // Computes G P G^\dagger = (-1)^sign * P'
        match (gate, self) {
            (_, Self::I) => (false, Self::I),
            // X P X
            (Clifford1q::X, Self::X) => (false, Self::X),
            (Clifford1q::X, Self::Y) => (true, Self::Y),
            (Clifford1q::X, Self::Z) => (true, Self::Z),
            // Y P Y
            (Clifford1q::Y, Self::X) => (true, Self::X),
            (Clifford1q::Y, Self::Y) => (false, Self::Y),
            (Clifford1q::Y, Self::Z) => (true, Self::Z),
            // Z P Z
            (Clifford1q::Z, Self::X) => (true, Self::X),
            (Clifford1q::Z, Self::Y) => (true, Self::Y),
            (Clifford1q::Z, Self::Z) => (false, Self::Z),
            // H P H
            (Clifford1q::H, Self::X) => (false, Self::Z),
            (Clifford1q::H, Self::Y) => (true, Self::Y),
            (Clifford1q::H, Self::Z) => (false, Self::X),
            // S P S^\dagger
            (Clifford1q::S, Self::X) => (false, Self::Y),
            (Clifford1q::S, Self::Y) => (true, Self::X),
            (Clifford1q::S, Self::Z) => (false, Self::Z),
            // S^\dagger P S
            (Clifford1q::Sdg, Self::X) => (true, Self::Y),
            (Clifford1q::Sdg, Self::Y) => (false, Self::X),
            (Clifford1q::Sdg, Self::Z) => (false, Self::Z),
        }
    }

    pub(crate) fn conj_cnot(pc: Self, pt: Self) -> (bool, Self, Self) {
        // Computes CNOT(c, t) (Pc \otimes Pt) CNOT(c, t)^\dagger
        match (pc, pt) {
            (Self::I, Self::I) => (false, Self::I, Self::I),
            (Self::I, Self::X) => (false, Self::I, Self::X),
            (Self::I, Self::Y) => (false, Self::Z, Self::Y),
            (Self::I, Self::Z) => (false, Self::Z, Self::Z),
            (Self::X, Self::I) => (false, Self::X, Self::X),
            (Self::X, Self::X) => (false, Self::X, Self::I),
            (Self::X, Self::Y) => (false, Self::Y, Self::Z),
            (Self::X, Self::Z) => (true, Self::Y, Self::Y),
            (Self::Y, Self::I) => (false, Self::Y, Self::X),
            (Self::Y, Self::X) => (false, Self::Y, Self::I),
            (Self::Y, Self::Y) => (true, Self::X, Self::Z),
            (Self::Y, Self::Z) => (false, Self::X, Self::Y),
            (Self::Z, Self::I) => (false, Self::Z, Self::I),
            (Self::Z, Self::X) => (false, Self::Z, Self::X),
            (Self::Z, Self::Y) => (false, Self::I, Self::Y),
            (Self::Z, Self::Z) => (false, Self::I, Self::Z),
        }
    }
}

/// Signed n-qubit Pauli operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PauliString {
    pub sign_neg: bool,
    pub ops: Vec<Pauli1q>,
}

/// Heisenberg-picture Clifford tableau tracking conjugation of `{X_0..X_{n-1}, Z_0..Z_{n-1}}`.
///
/// Two Clifford circuits have identical tableaux if and only if they represent
/// the same unitary operator up to a global phase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliffordTableau {
    pub num_qubits: usize,
    pub images: Vec<PauliString>,
}

impl CliffordTableau {
    /// Identity tableau for `num_qubits` qubits.
    #[must_use]
    pub fn identity(num_qubits: usize) -> Self {
        let mut images = Vec::with_capacity(2 * num_qubits);
        for q in 0..num_qubits {
            let mut ops = vec![Pauli1q::I; num_qubits];
            ops[q] = Pauli1q::X;
            images.push(PauliString {
                sign_neg: false,
                ops,
            });
        }
        for q in 0..num_qubits {
            let mut ops = vec![Pauli1q::I; num_qubits];
            ops[q] = Pauli1q::Z;
            images.push(PauliString {
                sign_neg: false,
                ops,
            });
        }
        Self { num_qubits, images }
    }

    /// Applies a single Clifford gate in circuit order (`U_new = G * U_old`).
    pub fn apply_gate(&mut self, gate: Gate) -> Result<(), QsynxError> {
        gate.validate(self.num_qubits)?;
        match gate {
            Gate::Clifford1q { gate: g1, target } => {
                for p in &mut self.images {
                    let (flip, np) = p.ops[target].conj_1q(g1);
                    p.sign_neg ^= flip;
                    p.ops[target] = np;
                }
                Ok(())
            }
            Gate::Cnot { control, target } => {
                for p in &mut self.images {
                    let (flip, nc, nt) = Pauli1q::conj_cnot(p.ops[control], p.ops[target]);
                    p.sign_neg ^= flip;
                    p.ops[control] = nc;
                    p.ops[target] = nt;
                }
                Ok(())
            }
            Gate::T { .. } => Err(QsynxError::NonCliffordInTableau {
                gate: "t".to_string(),
            }),
            Gate::Tdg { .. } => Err(QsynxError::NonCliffordInTableau {
                gate: "tdg".to_string(),
            }),
            Gate::Rz { .. } => Err(QsynxError::NonCliffordInTableau {
                gate: "rz".to_string(),
            }),
        }
    }

    /// Builds the tableau of a Clifford-only circuit.
    pub fn from_circuit(circuit: &Circuit) -> Result<Self, QsynxError> {
        let mut tab = Self::identity(circuit.num_qubits);
        for &g in &circuit.gates {
            tab.apply_gate(g)?;
        }
        Ok(tab)
    }
}
