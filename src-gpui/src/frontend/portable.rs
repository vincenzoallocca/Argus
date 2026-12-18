//! Identifies whether this build is the standalone portable executable.
use super::*;

impl Desktop {
    /// This is the standalone exe, not the installation.
    pub(in crate::frontend) fn portable(&self) -> bool {
        self.held.info.portable
    }
}
