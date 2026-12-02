use qsynx_core::{normalize_angle, Clifford1q, Gate, QsynxError};
use rsgridsynth::config::config_from_theta_epsilon;
use rsgridsynth::gridsynth::gridsynth_gates;
use std::f64::consts::PI;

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

/// Fallback synthesizer wrapping `rsgridsynth` behind `RotSynthesizer`.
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
        if norm.abs() <= eps {
            return Ok(Vec::new());
        }
        let mut cfg = config_from_theta_epsilon(norm, eps, 0, false, false);
        let res = gridsynth_gates(&mut cfg);
        parse_gridsynth_gates(&res.gates)
    }
}
