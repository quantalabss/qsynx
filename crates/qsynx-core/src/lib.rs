pub mod error;
pub mod ir;
pub mod metrics;
pub mod pass;
pub mod passes;
pub mod tableau;
pub mod verify;

pub use error::QsynxError;
pub use ir::{normalize_angle, Circuit, Clifford1q, Gate};
pub use metrics::ResourceStats;
pub use pass::{Pass, PassReport};
pub use passes::{
    optimize_pre_synthesis, CancelInversesPass, CommuteCliffordsPass, FusePhaseGadgetsPass,
    MergeSamePauliPass, TDepthSchedulerPass,
};
pub use tableau::{CliffordTableau, Pauli1q, PauliString};
pub use verify::{
    apply_circuit_to_statevector, gate_1q_matrix, phase_invariant_op_error_2x2, simulate_unitary,
    verify_circuit, verify_clifford_region, verify_sampled_statevector, SampledVerifyReport,
    VerifyReport, MAX_EXACT_UNITARY_QUBITS, MAX_STATEVECTOR_QUBITS,
};
