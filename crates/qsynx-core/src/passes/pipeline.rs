use crate::error::QsynxError;
use crate::ir::Circuit;
use crate::pass::{Pass, PassReport};
use crate::passes::{
    CancelInversesPass, CommuteCliffordsPass, FusePhaseGadgetsPass, Heisenberg3CnotPass,
    MergeSamePauliPass,
};

/// Runs the Phase 2 pre-synthesis rotation optimization pipeline to fixed point,
/// returning the optimized circuit and per-pass telemetry reports.
pub fn optimize_pre_synthesis(circuit: &Circuit) -> Result<(Circuit, Vec<PassReport>), QsynxError> {
    let (cur0, rep0) = CancelInversesPass.run(circuit)?;
    let (mut cur, rep1) = Heisenberg3CnotPass.run(&cur0)?;
    let mut reports = vec![rep0, rep1];

    let passes: [&dyn Pass; 4] = [
        &CancelInversesPass,
        &CommuteCliffordsPass,
        &FusePhaseGadgetsPass,
        &MergeSamePauliPass,
    ];

    for _round in 0..4 {
        let prev_rz = cur.rz_count();
        let prev_len = cur.gates.len();
        for pass in passes {
            let (next, rep) = pass.run(&cur)?;
            cur = next;
            reports.push(rep);
        }
        if cur.rz_count() == prev_rz && cur.gates.len() == prev_len {
            break;
        }
    }

    Ok((cur, reports))
}
