use crate::ir::{Circuit, Gate};
use serde::{Deserialize, Serialize};

/// Resource metrics for a circuit (typically post-synthesis Clifford+T).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceStats {
    pub logical_qubits: usize,
    pub t_count: usize,
    pub t_depth: usize,
    pub clifford_count: usize,
    pub cnot_count: usize,
    pub rz_count: usize,
    pub total_gates: usize,
}

impl Circuit {
    /// Computes T-count, DAG T-depth, Clifford count, CNOT count, and Rz count.
    #[must_use]
    pub fn stats(&self) -> ResourceStats {
        let mut t_count = 0usize;
        let mut clifford_count = 0usize;
        let mut cnot_count = 0usize;
        let mut rz_count = 0usize;
        let mut t_layer = vec![0usize; self.num_qubits];

        for &gate in &self.gates {
            match gate {
                Gate::T { target } | Gate::Tdg { target } => {
                    t_count += 1;
                    t_layer[target] += 1;
                }
                Gate::Clifford1q { .. } => {
                    clifford_count += 1;
                }
                Gate::Cnot { control, target } => {
                    clifford_count += 1;
                    cnot_count += 1;
                    let m = t_layer[control].max(t_layer[target]);
                    t_layer[control] = m;
                    t_layer[target] = m;
                }
                Gate::Rz { .. } => {
                    rz_count += 1;
                }
            }
        }

        let t_depth = t_layer.into_iter().max().unwrap_or(0);
        ResourceStats {
            logical_qubits: self.num_qubits,
            t_count,
            t_depth,
            clifford_count,
            cnot_count,
            rz_count,
            total_gates: self.gates.len(),
        }
    }
}
