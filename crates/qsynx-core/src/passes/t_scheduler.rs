use crate::error::QsynxError;
use crate::ir::{Circuit, Clifford1q, Gate};
use crate::pass::{Pass, PassReport};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Commutation-aware ASAP T-layer scheduler.
///
/// Builds the exact non-commutativity DAG over gates (exploiting CNOT-control / Z-diagonal
/// commutation, CNOT-target / X commutation, and shared-control / shared-target CNOT commutation)
/// and schedules gates using a min-heap keyed by `(effective_t_layer, gate_class, orig_idx)`
/// so `T`/`Tdg` gates execute as early as possible before synchronizing `CNOT`s raise qubit layers.
#[derive(Debug, Default, Clone, Copy)]
pub struct TDepthSchedulerPass;

impl Pass for TDepthSchedulerPass {
    fn name(&self) -> &'static str {
        "t_depth_scheduler"
    }

    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rz_before = circuit.rz_count();
        let gates_before = circuit.gates.len();
        let m = circuit.gates.len();

        if m <= 1 {
            return Ok((
                circuit.clone(),
                PassReport {
                    pass_name: self.name(),
                    rz_before,
                    rz_after: rz_before,
                    gates_before,
                    gates_after: gates_before,
                },
            ));
        }

        let n = circuit.num_qubits;
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); m];
        let mut indeg: Vec<usize> = vec![0; m];
        let mut history: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut fence_gate: Vec<Option<usize>> = vec![None; n];

        for (i, &g_i) in circuit.gates.iter().enumerate() {
            let qubits_i = gate_qubits(g_i);
            let mut candidates: Vec<usize> = Vec::new();
            for &q in &qubits_i {
                if let Some(f) = fence_gate[q] {
                    candidates.push(f);
                }
                candidates.extend_from_slice(&history[q]);
            }
            candidates.sort_unstable();
            candidates.dedup();

            // Check if this gate acts as a full reset barrier on its qubits (e.g. H or Y)
            let is_full_barrier = matches!(
                g_i,
                Gate::Clifford1q {
                    gate: Clifford1q::H | Clifford1q::Y,
                    ..
                }
            );

            for &prev in &candidates {
                let is_fence = qubits_i.iter().any(|&q| fence_gate[q] == Some(prev));
                if is_full_barrier || is_fence || !gates_commute(circuit.gates[prev], g_i) {
                    adj[prev].push(i);
                    indeg[i] += 1;
                }
            }

            for &q in &qubits_i {
                if is_full_barrier {
                    history[q].clear();
                    fence_gate[q] = None;
                } else if history[q].len() >= 256 {
                    for &prev in &history[q] {
                        if !adj[prev].contains(&i) {
                            adj[prev].push(i);
                            indeg[i] += 1;
                        }
                    }
                    history[q].clear();
                    fence_gate[q] = Some(i);
                }
                history[q].push(i);
            }
        }

        // Compute remaining T-depth after each node bottom-up (critical-path length of strict dependents).
        let mut rem_t_after = vec![0usize; m];
        for i in (0..m).rev() {
            let mut max_child = 0usize;
            for &succ in &adj[i] {
                let succ_cost = usize::from(circuit.gates[succ].is_t_gate()) + rem_t_after[succ];
                if succ_cost > max_child {
                    max_child = succ_cost;
                }
            }
            rem_t_after[i] = max_child;
        }

        // Priority queue keyed by (effective_t_layer, Reverse(rem_t_after), kind_rank, orig_idx)
        type SchedKey = (usize, Reverse<usize>, u8, usize);
        let mut t_layer = vec![0usize; n];
        let mut ready: BinaryHeap<Reverse<SchedKey>> = BinaryHeap::new();
        let mut scheduled = vec![false; m];

        for (i, &deg) in indeg.iter().enumerate() {
            if deg == 0 {
                let key = schedule_key(circuit.gates[i], &t_layer, rem_t_after[i], i);
                ready.push(Reverse(key));
            }
        }

        let mut scheduled_gates = Vec::with_capacity(m);
        while let Some(Reverse((est_layer, rev_rem, kind_rank, idx))) = ready.pop() {
            if scheduled[idx] {
                continue;
            }
            let g = circuit.gates[idx];
            // Re-evaluate current key because another CNOT may have raised t_layer since insertion
            let cur_key = schedule_key(g, &t_layer, rem_t_after[idx], idx);
            if cur_key.0 > est_layer || cur_key.1 != rev_rem || cur_key.2 != kind_rank {
                ready.push(Reverse(cur_key));
                continue;
            }

            scheduled[idx] = true;
            scheduled_gates.push(g);
            match g {
                Gate::T { target } | Gate::Tdg { target } => {
                    t_layer[target] += 1;
                }
                Gate::Cnot { control, target } => {
                    let mx = t_layer[control].max(t_layer[target]);
                    t_layer[control] = mx;
                    t_layer[target] = mx;
                }
                Gate::Clifford1q { .. } | Gate::Rz { .. } => {}
            }

            for &succ in &adj[idx] {
                indeg[succ] -= 1;
                if indeg[succ] == 0 {
                    ready.push(Reverse(schedule_key(
                        circuit.gates[succ],
                        &t_layer,
                        rem_t_after[succ],
                        succ,
                    )));
                }
            }
        }

        debug_assert_eq!(scheduled_gates.len(), m, "DAG must schedule all gates");

        let mut out = Circuit::new(n);
        out.qreg_name = circuit.qreg_name.clone();
        for g in scheduled_gates {
            out.push_gate(g)?;
        }

        // Guarantee monotonicity: never increase T-depth over input circuit.
        if out.stats().t_depth > circuit.stats().t_depth {
            out = circuit.clone();
        }

        let rep = PassReport {
            pass_name: self.name(),
            rz_before,
            rz_after: out.rz_count(),
            gates_before,
            gates_after: out.gates.len(),
        };
        Ok((out, rep))
    }
}

fn schedule_key(
    gate: Gate,
    t_layer: &[usize],
    rem_t_after: usize,
    idx: usize,
) -> (usize, Reverse<usize>, u8, usize) {
    match gate {
        Gate::T { target } | Gate::Tdg { target } => {
            (t_layer[target], Reverse(rem_t_after), 0, idx)
        }
        Gate::Rz { target, .. } => (t_layer[target], Reverse(rem_t_after), 0, idx),
        Gate::Clifford1q { target, .. } => (t_layer[target], Reverse(rem_t_after), 1, idx),
        Gate::Cnot { control, target } => (
            t_layer[control].max(t_layer[target]),
            Reverse(rem_t_after),
            2,
            idx,
        ),
    }
}

fn gate_qubits(gate: Gate) -> Vec<usize> {
    match gate {
        Gate::Clifford1q { target, .. }
        | Gate::T { target }
        | Gate::Tdg { target }
        | Gate::Rz { target, .. } => vec![target],
        Gate::Cnot { control, target } => vec![control, target],
    }
}

fn is_z_diag(g: Gate) -> bool {
    matches!(
        g,
        Gate::T { .. }
            | Gate::Tdg { .. }
            | Gate::Rz { .. }
            | Gate::Clifford1q {
                gate: Clifford1q::Z | Clifford1q::S | Clifford1q::Sdg,
                ..
            }
    )
}

#[must_use]
pub fn gates_commute(a: Gate, b: Gate) -> bool {
    match (a, b) {
        (
            Gate::Cnot {
                control: c1,
                target: t1,
            },
            Gate::Cnot {
                control: c2,
                target: t2,
            },
        ) => {
            if c1 != c2 && c1 != t2 && t1 != c2 && t1 != t2 {
                return true;
            }
            if c1 == c2 && t1 == t2 {
                return true;
            }
            if c1 == c2 && t1 != t2 {
                return true;
            }
            if t1 == t2 && c1 != c2 {
                return true;
            }
            false
        }
        (Gate::Cnot { control, target }, g1) | (g1, Gate::Cnot { control, target }) => {
            let q = match g1 {
                Gate::Clifford1q { target: q, .. }
                | Gate::T { target: q }
                | Gate::Tdg { target: q }
                | Gate::Rz { target: q, .. } => q,
                Gate::Cnot { .. } => unreachable!(),
            };
            if q != control && q != target {
                return true;
            }
            if q == control && is_z_diag(g1) {
                return true;
            }
            if q == target
                && matches!(
                    g1,
                    Gate::Clifford1q {
                        gate: Clifford1q::X,
                        ..
                    }
                )
            {
                return true;
            }
            false
        }
        (g1, g2) => {
            let q1 = gate_qubits(g1)[0];
            let q2 = gate_qubits(g2)[0];
            if q1 != q2 {
                return true;
            }
            if is_z_diag(g1) && is_z_diag(g2) {
                return true;
            }
            g1 == g2
        }
    }
}
