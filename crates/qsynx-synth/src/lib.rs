pub mod unitary1q;

use qsynx_core::{
    gate_1q_matrix, normalize_angle, optimize_pre_synthesis, phase_invariant_op_error_2x2,
    CancelInversesPass, Circuit, Clifford1q, Gate, Pass, PassReport, QsynxError,
    TDepthSchedulerPass,
};
use rayon::prelude::*;
use rsgridsynth::config::config_from_theta_epsilon;
use rsgridsynth::gridsynth::gridsynth_gates;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::Mutex;
use std::time::Instant;

pub use unitary1q::{compress_1q_blocks, try_exact_small_t_1q, zyz_euler_decompose};

/// Trait for single-qubit Z-rotation synthesis (`Rz(theta)` -> Clifford+T gates).
pub trait RotSynthesizer: Send + Sync {
    fn synthesize_rz(&self, theta: f64, eps: f64) -> Result<Vec<CliffordOrT>, QsynxError>;
}

/// Gate emitted by single-qubit Clifford+T synthesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CliffordOrT {
    Clifford(Clifford1q),
    T,
    Tdg,
}

impl CliffordOrT {
    #[must_use]
    pub fn into_gate(self, target: usize) -> Gate {
        match self {
            Self::Clifford(gate) => Gate::Clifford1q { gate, target },
            Self::T => Gate::T { target },
            Self::Tdg => Gate::Tdg { target },
        }
    }

    /// Entrywise complex conjugation (`S <-> Sdg`, `T <-> Tdg`, `H/X/Y/Z` unchanged up to global `-1`),
    /// which transforms `Rz(theta)` into `Rz(-theta)` with identical T-count and approximation error.
    #[must_use]
    pub fn conjugate(self) -> Self {
        match self {
            Self::Clifford(Clifford1q::S) => Self::Clifford(Clifford1q::Sdg),
            Self::Clifford(Clifford1q::Sdg) => Self::Clifford(Clifford1q::S),
            Self::T => Self::Tdg,
            Self::Tdg => Self::T,
            other => other,
        }
    }
}

/// Conjugates a Clifford+T gate sequence implementing `Rz(theta)` into one implementing `Rz(-theta)`.
#[must_use]
pub fn conjugate_sequence(seq: &[CliffordOrT]) -> Vec<CliffordOrT> {
    seq.iter().copied().map(CliffordOrT::conjugate).collect()
}

/// If `theta` is an integer multiple of `pi/4` within `tol`, returns exact Clifford+T gates.
#[must_use]
pub fn exact_pi4_rz(theta: f64, tol: f64) -> Option<Vec<CliffordOrT>> {
    let norm = normalize_angle(theta);
    let step = PI / 4.0;
    let k_f = norm / step;
    let k = k_f.round();
    if (norm - k * step).abs() > tol {
        return None;
    }
    let m = ((k as i64).rem_euclid(8)) as u8;
    let gates = match m {
        0 => vec![],
        1 => vec![CliffordOrT::T],
        2 => vec![CliffordOrT::Clifford(Clifford1q::S)],
        3 => vec![
            CliffordOrT::Clifford(Clifford1q::S),
            CliffordOrT::T,
        ],
        4 => vec![CliffordOrT::Clifford(Clifford1q::Z)],
        5 => vec![
            CliffordOrT::Clifford(Clifford1q::Z),
            CliffordOrT::T,
        ],
        6 => vec![CliffordOrT::Clifford(Clifford1q::Sdg)],
        7 => vec![CliffordOrT::Tdg],
        _ => unreachable!(),
    };
    Some(gates)
}

/// Parses a gridsynth gate string (matrix multiplication order) into circuit-order gates.
pub fn parse_gridsynth_gates(s: &str) -> Result<Vec<CliffordOrT>, QsynxError> {
    let mut out = Vec::new();
    let mut s_acc: i32 = 0;

    let flush_s = |s_acc: &mut i32, out: &mut Vec<CliffordOrT>| {
        match s_acc.rem_euclid(4) {
            1 => out.push(CliffordOrT::Clifford(Clifford1q::S)),
            2 => out.push(CliffordOrT::Clifford(Clifford1q::Z)),
            3 => out.push(CliffordOrT::Clifford(Clifford1q::Sdg)),
            _ => {}
        }
        *s_acc = 0;
    };

    for ch in s.trim().chars().rev() {
        match ch {
            'W' | 'I' | ' ' | '\n' | '\r' | '\t' => {}
            'S' => s_acc += 1,
            'H' => {
                flush_s(&mut s_acc, &mut out);
                out.push(CliffordOrT::Clifford(Clifford1q::H));
            }
            'T' => {
                flush_s(&mut s_acc, &mut out);
                out.push(CliffordOrT::T);
            }
            'X' => {
                flush_s(&mut s_acc, &mut out);
                out.push(CliffordOrT::Clifford(Clifford1q::X));
            }
            'Y' => {
                flush_s(&mut s_acc, &mut out);
                out.push(CliffordOrT::Clifford(Clifford1q::Y));
            }
            'Z' => {
                flush_s(&mut s_acc, &mut out);
                out.push(CliffordOrT::Clifford(Clifford1q::Z));
            }
            other => {
                return Err(QsynxError::SynthesisError {
                    message: format!("unexpected character `{other}` in gridsynth output"),
                });
            }
        }
    }
    flush_s(&mut s_acc, &mut out);
    Ok(out)
}

/// Ross-Selinger Z-rotation synthesis via `rsgridsynth` wrapped behind `RotSynthesizer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct RsGridsynthSynthesizer;

impl RotSynthesizer for RsGridsynthSynthesizer {
    fn synthesize_rz(&self, theta: f64, eps: f64) -> Result<Vec<CliffordOrT>, QsynxError> {
        if !theta.is_finite() {
            return Err(QsynxError::NonFiniteAngle { angle: theta });
        }
        if !eps.is_finite() || eps <= 0.0 {
            return Err(QsynxError::InvalidEpsilon { eps });
        }
        if let Some(exact) = exact_pi4_rz(theta, (eps * 1e-4).min(1e-12)) {
            return Ok(exact);
        }
        let norm = normalize_angle(theta);
        if 2.0 * (norm.abs() * 0.25).sin() <= eps {
            return Ok(Vec::new());
        }
        let mut cfg = config_from_theta_epsilon(norm, eps, 0, false, false);
        let res = gridsynth_gates(&mut cfg);
        parse_gridsynth_gates(&res.gates)
    }
}

/// Thread-safe memoizing wrapper around any `RotSynthesizer`.
/// Keys on `(abs(normalize(theta)), eps)` using `Rz(-theta) = Rz(theta)^*` symmetry.
pub struct MemoizedSynthesizer<S: RotSynthesizer> {
    inner: S,
    cache: Mutex<HashMap<(u64, u64), Vec<CliffordOrT>>>,
    hits: Mutex<usize>,
    misses: Mutex<usize>,
}

impl<S: RotSynthesizer> MemoizedSynthesizer<S> {
    #[must_use]
    pub fn new(inner: S) -> Self {
        Self {
            inner,
            cache: Mutex::new(HashMap::new()),
            hits: Mutex::new(0),
            misses: Mutex::new(0),
        }
    }

    #[must_use]
    pub fn cache_stats(&self) -> (usize, usize) {
        let h = *self.hits.lock().unwrap();
        let m = *self.misses.lock().unwrap();
        (h, m)
    }
}

impl<S: RotSynthesizer> RotSynthesizer for MemoizedSynthesizer<S> {
    fn synthesize_rz(&self, theta: f64, eps: f64) -> Result<Vec<CliffordOrT>, QsynxError> {
        if !theta.is_finite() {
            return Err(QsynxError::NonFiniteAngle { angle: theta });
        }
        if !eps.is_finite() || eps <= 0.0 {
            return Err(QsynxError::InvalidEpsilon { eps });
        }
        if let Some(exact) = exact_pi4_rz(theta, (eps * 1e-4).min(1e-12)) {
            return Ok(exact);
        }
        let norm = normalize_angle(theta);
        let abs_norm = norm.abs();
        let key = (abs_norm.to_bits(), eps.to_bits());
        if let Some(seq) = self.cache.lock().unwrap().get(&key).cloned() {
            *self.hits.lock().unwrap() += 1;
            return Ok(if norm < 0.0 {
                conjugate_sequence(&seq)
            } else {
                seq
            });
        }
        *self.misses.lock().unwrap() += 1;
        let seq = self.inner.synthesize_rz(abs_norm, eps)?;
        self.cache.lock().unwrap().insert(key, seq.clone());
        Ok(if norm < 0.0 {
            conjugate_sequence(&seq)
        } else {
            seq
        })
    }
}

/// Configuration for batch circuit synthesis.
#[derive(Debug, Clone, Copy)]
pub struct SynthConfig {
    pub use_cache: bool,
    pub parallel: bool,
    pub compress_1q: bool,
    pub post_cleanup: bool,
}

impl Default for SynthConfig {
    fn default() -> Self {
        Self {
            use_cache: true,
            parallel: true,
            compress_1q: true,
            post_cleanup: true,
        }
    }
}

/// Telemetry from circuit synthesis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SynthStats {
    pub total_rz: usize,
    pub exact_pi4_rz: usize,
    pub dropped_tiny_rz: usize,
    pub synthesized_rz: usize,
    pub unique_angles: usize,
    pub cache_hits: usize,
    pub synth_wall_ns: u64,
    pub error_bound: f64,
}

/// Computes exact 2x2 operator-norm error of a synthesized `CliffordOrT` sequence vs `Rz(theta)`.
#[must_use]
pub fn gate_seq_rz_error(theta: f64, seq: &[CliffordOrT]) -> f64 {
    let target = gate_1q_matrix(Gate::Rz {
        angle: theta,
        target: 0,
    })
    .unwrap();
    let mut cur = [
        [num_complex::Complex64::new(1.0, 0.0), num_complex::Complex64::new(0.0, 0.0)],
        [num_complex::Complex64::new(0.0, 0.0), num_complex::Complex64::new(1.0, 0.0)],
    ];
    for &g in seq {
        let gm = gate_1q_matrix(g.into_gate(0)).unwrap();
        cur = [
            [
                gm[0][0] * cur[0][0] + gm[0][1] * cur[1][0],
                gm[0][0] * cur[0][1] + gm[0][1] * cur[1][1],
            ],
            [
                gm[1][0] * cur[0][0] + gm[1][1] * cur[1][0],
                gm[1][0] * cur[0][1] + gm[1][1] * cur[1][1],
            ],
        ];
    }
    phase_invariant_op_error_2x2(target, cur)
}

/// Synthesizes all `Rz(theta)` gates in `circuit` into Clifford+T gates with total error `<= eps`.
pub fn synthesize_circuit_with<S: RotSynthesizer>(
    circuit: &Circuit,
    eps: f64,
    synth: &S,
    config: SynthConfig,
) -> Result<(Circuit, SynthStats), QsynxError> {
    if !eps.is_finite() || eps <= 0.0 {
        return Err(QsynxError::InvalidEpsilon { eps });
    }

    let work_circuit = if config.compress_1q {
        compress_1q_blocks(circuit)?
    } else {
        circuit.clone()
    };

    let t0 = Instant::now();
    let exact_tol = (eps * 1e-6).min(1e-12);

    // Classify every Rz gate upfront: exact pi/4, tiny droppable, or needs synthesis
    enum RzPlan {
        Exact(Vec<CliffordOrT>),
        Drop(f64),
        Synth { norm: f64 },
    }

    let mut rz_indices = Vec::new();
    let mut raw_angles = Vec::new();
    for (idx, &gate) in work_circuit.gates.iter().enumerate() {
        if let Gate::Rz { angle, .. } = gate {
            rz_indices.push(idx);
            raw_angles.push(normalize_angle(angle));
        }
    }

    let total_rz = raw_angles.len();
    let tentative_eps_gate = eps / (total_rz.max(1) as f64);

    let mut plans = Vec::with_capacity(total_rz);
    let mut exact_pi4_count = 0usize;
    let mut dropped_tiny_rz = 0usize;
    let mut dropped_err_sum = 0.0f64;
    let mut synth_count = 0usize;

    for &norm in &raw_angles {
        if let Some(exact) = exact_pi4_rz(norm, exact_tol) {
            exact_pi4_count += 1;
            plans.push(RzPlan::Exact(exact));
        } else {
            let drop_err = 2.0 * (norm.abs() * 0.25).sin();
            if drop_err <= 0.5 * tentative_eps_gate {
                dropped_tiny_rz += 1;
                dropped_err_sum += drop_err;
                plans.push(RzPlan::Drop(drop_err));
            } else {
                synth_count += 1;
                plans.push(RzPlan::Synth { norm });
            }
        }
    }

    let remaining_eps = (eps - dropped_err_sum).max(eps * 0.5);
    let eps_gate = remaining_eps / (synth_count.max(1) as f64);

    // Synthesize needed rotations (deduplicated + parallel when enabled, or raw per-instance)
    let mut unique_map: HashMap<u64, (Vec<CliffordOrT>, f64)> = HashMap::new();
    let mut synthesized_seqs: Vec<(Vec<CliffordOrT>, f64)> = Vec::new();
    let mut cache_hits = 0usize;

    if config.use_cache {
        let mut unique_abs: Vec<u64> = Vec::new();
        for p in &plans {
            if let RzPlan::Synth { norm } = p {
                let abs_bits = norm.abs().to_bits();
                if unique_map
                    .insert(abs_bits, (Vec::new(), 0.0))
                    .is_none()
                {
                    unique_abs.push(abs_bits);
                } else {
                    cache_hits += 1;
                }
            }
        }
        let synth_results: Vec<Result<(u64, Vec<CliffordOrT>, f64), QsynxError>> =
            if config.parallel {
                unique_abs
                    .par_iter()
                    .map(|&bits| {
                        let a = f64::from_bits(bits);
                        let seq = synth.synthesize_rz(a, eps_gate)?;
                        let err = gate_seq_rz_error(a, &seq);
                        Ok((bits, seq, err))
                    })
                    .collect()
            } else {
                unique_abs
                    .iter()
                    .map(|&bits| {
                        let a = f64::from_bits(bits);
                        let seq = synth.synthesize_rz(a, eps_gate)?;
                        let err = gate_seq_rz_error(a, &seq);
                        Ok((bits, seq, err))
                    })
                    .collect()
            };
        for item in synth_results {
            let (bits, seq, err) = item?;
            unique_map.insert(bits, (seq, err));
        }
    } else {
        let to_synth: Vec<f64> = plans
            .iter()
            .filter_map(|p| match *p {
                RzPlan::Synth { norm } => Some(norm),
                _ => None,
            })
            .collect();
        let results: Vec<Result<(Vec<CliffordOrT>, f64), QsynxError>> = if config.parallel {
            to_synth
                .par_iter()
                .map(|&norm| {
                    let seq = synth.synthesize_rz(norm, eps_gate)?;
                    let err = gate_seq_rz_error(norm, &seq);
                    Ok((seq, err))
                })
                .collect()
        } else {
            to_synth
                .iter()
                .map(|&norm| {
                    let seq = synth.synthesize_rz(norm, eps_gate)?;
                    let err = gate_seq_rz_error(norm, &seq);
                    Ok((seq, err))
                })
                .collect()
        };
        for item in results {
            synthesized_seqs.push(item?);
        }
    }

    let mut error_bound = 0.0f64;
    let mut gate_seq_map: HashMap<usize, Vec<CliffordOrT>> = HashMap::with_capacity(total_rz);
    let mut raw_cursor = 0usize;
    for (&gate_idx, plan) in rz_indices.iter().zip(plans.iter()) {
        match plan {
            RzPlan::Exact(seq) => {
                gate_seq_map.insert(gate_idx, seq.clone());
            }
            RzPlan::Drop(d_err) => {
                error_bound += *d_err;
                gate_seq_map.insert(gate_idx, Vec::new());
            }
            RzPlan::Synth { norm } => {
                if config.use_cache {
                    let (base_seq, err) = &unique_map[&norm.abs().to_bits()];
                    error_bound += *err;
                    let seq = if *norm < 0.0 {
                        conjugate_sequence(base_seq)
                    } else {
                        base_seq.clone()
                    };
                    gate_seq_map.insert(gate_idx, seq);
                } else {
                    let (seq, err) = std::mem::take(&mut synthesized_seqs[raw_cursor]);
                    raw_cursor += 1;
                    error_bound += err;
                    gate_seq_map.insert(gate_idx, seq);
                }
            }
        }
    }

    let mut out = Circuit::new(work_circuit.num_qubits);
    out.qreg_name = work_circuit.qreg_name.clone();
    for (idx, &gate) in work_circuit.gates.iter().enumerate() {
        if let Gate::Rz { target, .. } = gate {
            if let Some(seq) = gate_seq_map.get(&idx) {
                for &cg in seq {
                    out.push_gate(cg.into_gate(target))?;
                }
            }
        } else {
            out.push_gate(gate)?;
        }
    }

    if config.post_cleanup {
        let (cleaned, _) = CancelInversesPass.run(&out)?;
        out = cleaned;
    }

    let unique_angles = if config.use_cache {
        unique_map.len()
    } else {
        synth_count
    };

    let stats = SynthStats {
        total_rz,
        exact_pi4_rz: exact_pi4_count,
        dropped_tiny_rz,
        synthesized_rz: synth_count,
        unique_angles,
        cache_hits,
        synth_wall_ns: t0.elapsed().as_nanos() as u64,
        error_bound,
    };

    Ok((out, stats))
}

/// JSON resource report produced by the full compilation pipeline.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResourceReport {
    pub t_count: usize,
    pub t_depth: usize,
    pub logical_qubits: usize,
    pub clifford_count: usize,
    pub cnot_count: usize,
    pub total_gates: usize,
    pub eps: f64,
    pub error_bound: f64,
    pub t_depth_before_schedule: usize,
    pub compile_wall_ns: u64,
    pub synth_stats: SynthStats,
    pub pass_reports: Vec<PassReport>,
}

/// Full end-to-end compilation pipeline:
/// 1. Phase 2 pre-synthesis rotation optimization (`optimize_pre_synthesis`)
/// 2. Phase 3 batched/memoized synthesis (`synthesize_circuit_with`)
/// 3. Phase 4 commutation-aware T-layer scheduling (`TDepthSchedulerPass`)
pub fn compile_circuit(
    circuit: &Circuit,
    eps: f64,
    config: SynthConfig,
) -> Result<(Circuit, ResourceReport), QsynxError> {
    if !eps.is_finite() || eps <= 0.0 {
        return Err(QsynxError::InvalidEpsilon { eps });
    }
    let t0 = Instant::now();
    let (pre_opt, mut pass_reports) = optimize_pre_synthesis(circuit)?;
    let synth = RsGridsynthSynthesizer;
    let (synthed, synth_stats) = synthesize_circuit_with(&pre_opt, eps, &synth, config)?;
    let t_depth_before_schedule = synthed.stats().t_depth;
    let (scheduled, sched_rep) = TDepthSchedulerPass.run(&synthed)?;
    pass_reports.push(sched_rep);
    // Re-run light cleanup in case scheduling brought T/Tdg or inverse Cliffords adjacent
    let (final_circ, clean_rep) = CancelInversesPass.run(&scheduled)?;
    pass_reports.push(clean_rep);

    let final_stats = final_circ.stats();
    let report = ResourceReport {
        t_count: final_stats.t_count,
        t_depth: final_stats.t_depth,
        logical_qubits: final_stats.logical_qubits,
        clifford_count: final_stats.clifford_count,
        cnot_count: final_stats.cnot_count,
        total_gates: final_stats.total_gates,
        eps,
        error_bound: synth_stats.error_bound,
        t_depth_before_schedule,
        compile_wall_ns: t0.elapsed().as_nanos() as u64,
        synth_stats,
        pass_reports,
    };

    Ok((final_circ, report))
}
