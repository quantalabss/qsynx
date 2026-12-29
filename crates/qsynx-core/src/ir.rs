use crate::error::QsynxError;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Single-qubit Clifford gates in canonical basis `{X, Y, Z, H, S, Sdg}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Clifford1q {
    X,
    Y,
    Z,
    H,
    S,
    Sdg,
}

impl Clifford1q {
    /// Returns the inverse 1-qubit Clifford gate.
    #[must_use]
    pub fn inverse(self) -> Self {
        match self {
            Self::X => Self::X,
            Self::Y => Self::Y,
            Self::Z => Self::Z,
            Self::H => Self::H,
            Self::S => Self::Sdg,
            Self::Sdg => Self::S,
        }
    }

    /// Returns the OpenQASM gate name.
    #[must_use]
    pub fn qasm_name(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
            Self::H => "h",
            Self::S => "s",
            Self::Sdg => "sdg",
        }
    }
}

/// Typed quantum gate in the `qsynx` IR.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Gate {
    Clifford1q { gate: Clifford1q, target: usize },
    Cnot { control: usize, target: usize },
    T { target: usize },
    Tdg { target: usize },
    Rz { angle: f64, target: usize },
}

impl Gate {
    /// Returns true if the gate is Clifford (contains no `T`, `Tdg`, or continuous `Rz`).
    #[must_use]
    pub fn is_clifford(&self) -> bool {
        matches!(self, Self::Clifford1q { .. } | Self::Cnot { .. })
    }

    /// Returns true if the gate is a `T` or `Tdg`.
    #[must_use]
    pub fn is_t_gate(&self) -> bool {
        matches!(self, Self::T { .. } | Self::Tdg { .. })
    }

    /// Returns the inverse gate.
    #[must_use]
    pub fn inverse(&self) -> Self {
        match *self {
            Self::Clifford1q { gate, target } => Self::Clifford1q {
                gate: gate.inverse(),
                target,
            },
            Self::Cnot { control, target } => Self::Cnot { control, target },
            Self::T { target } => Self::Tdg { target },
            Self::Tdg { target } => Self::T { target },
            Self::Rz { angle, target } => Self::Rz {
                angle: -angle,
                target,
            },
        }
    }

    /// Validates qubit bounds, distinctness for 2q gates, and finite angles.
    pub fn validate(&self, num_qubits: usize) -> Result<(), QsynxError> {
        match *self {
            Self::Clifford1q { target, .. } | Self::T { target } | Self::Tdg { target } => {
                if target >= num_qubits {
                    return Err(QsynxError::InvalidQubit {
                        qubit: target,
                        num_qubits,
                    });
                }
            }
            Self::Rz { angle, target } => {
                if target >= num_qubits {
                    return Err(QsynxError::InvalidQubit {
                        qubit: target,
                        num_qubits,
                    });
                }
                if !angle.is_finite() {
                    return Err(QsynxError::NonFiniteAngle { angle });
                }
            }
            Self::Cnot { control, target } => {
                if control >= num_qubits {
                    return Err(QsynxError::InvalidQubit {
                        qubit: control,
                        num_qubits,
                    });
                }
                if target >= num_qubits {
                    return Err(QsynxError::InvalidQubit {
                        qubit: target,
                        num_qubits,
                    });
                }
                if control == target {
                    return Err(QsynxError::DuplicateQubitInTwoQubitGate { qubit: control });
                }
            }
        }
        Ok(())
    }
}

/// Normalize an angle into `(-PI, PI]`.
#[must_use]
pub fn normalize_angle(theta: f64) -> f64 {
    let two_pi = 2.0 * PI;
    let mut a = theta % two_pi;
    if a <= -PI {
        a += two_pi;
    } else if a > PI {
        a -= two_pi;
    }
    if a == -0.0 {
        0.0
    } else {
        a
    }
}

/// Typed quantum circuit over `{Clifford1q, Cnot, T, Tdg, Rz}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Circuit {
    pub num_qubits: usize,
    pub qreg_name: String,
    #[serde(default)]
    pub cregs: Vec<(String, usize)>,
    pub gates: Vec<Gate>,
    /// Terminal measurements as `(qubit_idx, creg_name, cbit_idx)`.
    #[serde(default)]
    pub measures: Vec<(usize, String, usize)>,
}

impl Circuit {
    /// Creates an empty circuit with `num_qubits` qubits.
    #[must_use]
    pub fn new(num_qubits: usize) -> Self {
        Self {
            num_qubits,
            qreg_name: "q".to_string(),
            cregs: Vec::new(),
            gates: Vec::new(),
            measures: Vec::new(),
        }
    }

    /// Creates an empty circuit preserving qubit count, register metadata, and terminal measurements.
    #[must_use]
    pub fn empty_like(other: &Self) -> Self {
        Self {
            num_qubits: other.num_qubits,
            qreg_name: other.qreg_name.clone(),
            cregs: other.cregs.clone(),
            gates: Vec::new(),
            measures: other.measures.clone(),
        }
    }

    /// Creates a circuit from a validated gate list.
    pub fn from_gates(num_qubits: usize, gates: Vec<Gate>) -> Result<Self, QsynxError> {
        let mut c = Self::new(num_qubits);
        for g in gates {
            c.push_gate(g)?;
        }
        Ok(c)
    }

    /// Appends a gate after validating qubit bounds and angle finiteness.
    pub fn push_gate(&mut self, gate: Gate) -> Result<(), QsynxError> {
        gate.validate(self.num_qubits)?;
        self.gates.push(gate);
        Ok(())
    }

    /// Returns true if all gates in the circuit are Clifford.
    #[must_use]
    pub fn is_clifford_only(&self) -> bool {
        self.gates.iter().all(Gate::is_clifford)
    }

    /// Returns true if the circuit contains no continuous `Rz` gates (only Clifford+T).
    #[must_use]
    pub fn is_clifford_t(&self) -> bool {
        self.gates.iter().all(|g| !matches!(g, Gate::Rz { .. }))
    }

    /// Counts continuous `Rz` rotations in the circuit.
    #[must_use]
    pub fn rz_count(&self) -> usize {
        self.gates
            .iter()
            .filter(|g| matches!(g, Gate::Rz { .. }))
            .count()
    }
}
