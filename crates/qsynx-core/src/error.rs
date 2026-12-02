use thiserror::Error;

/// Structured errors across all `qsynx` crates.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum QsynxError {
    #[error("invalid qubit index {qubit} for circuit with {num_qubits} qubits")]
    InvalidQubit { qubit: usize, num_qubits: usize },

    #[error("two-qubit gate requires distinct qubits, got duplicate qubit {qubit}")]
    DuplicateQubitInTwoQubitGate { qubit: usize },

    #[error("rotation angle must be finite, got {angle}")]
    NonFiniteAngle { angle: f64 },

    #[error("precision epsilon must be positive and finite, got {eps}")]
    InvalidEpsilon { eps: f64 },

    #[error("QASM parse error at line {line}, column {column}: {message}")]
    ParseError {
        line: usize,
        column: usize,
        message: String,
    },

    #[error("unsupported gate `{name}` at line {line}")]
    UnsupportedGate { name: String, line: usize },

    #[error("unsupported QASM feature at line {line}: {feature}")]
    UnsupportedFeature { line: usize, feature: String },

    #[error("circuit qubit count mismatch: expected {expected}, got {actual}")]
    QubitCountMismatch { expected: usize, actual: usize },

    #[error("non-Clifford gate `{gate}` encountered in Clifford-only tableau check")]
    NonCliffordInTableau { gate: String },

    #[error("verification failed: {reason}")]
    VerificationFailed { reason: String },

    #[error("exact unitary verification supports at most {max_qubits} qubits, got {num_qubits}")]
    TooManyQubitsForExactUnitary {
        num_qubits: usize,
        max_qubits: usize,
    },

    #[error("synthesis error: {message}")]
    SynthesisError { message: String },
}
