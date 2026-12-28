//! Which build this is: its version and kind, and whether it is the
//! standalone portable executable.
use super::*;

impl Desktop {
    /// This is the standalone exe, not the installation.
    pub(in crate::frontend) fn portable(&self) -> bool {
        self.held.info.portable
    }

    /// The version shown for this build: a test build's names its commit
    /// (`0.3.4+583.g4c638d7`); comparisons use `info.version`.
    pub(in crate::frontend) fn shown_version(&self) -> &str {
        &self.held.info.build
    }

    pub(in crate::frontend) fn build_label(&self) -> String {
        label(self.held.info.build_kind.label_key())
    }
}
