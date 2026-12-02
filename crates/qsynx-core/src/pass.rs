use crate::error::QsynxError;
use crate::ir::Circuit;
use serde::{Deserialize, Serialize};

/// Telemetry emitted by an optimization pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassReport {
    pub pass_name: &'static str,
    pub rz_before: usize,
    pub rz_after: usize,
    pub gates_before: usize,
    pub gates_after: usize,
}

impl PassReport {
    #[must_use]
    pub fn rz_removed(&self) -> isize {
        self.rz_before as isize - self.rz_after as isize
    }
}

/// Trait implemented by all circuit optimization passes.
pub trait Pass {
    fn name(&self) -> &'static str;
    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError>;
}
