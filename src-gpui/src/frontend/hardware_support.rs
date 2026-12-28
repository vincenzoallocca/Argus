//! Hardware that Argus does not decode yet: what the pages say of it in
//! place.
use super::*;
use argus_core::hardware::DiskStats;
use argus_core::hardware::disk_details::DiskDetails;
use argus_core::hardware::{
    SupportGap, UnsupportedCpu, UnsupportedSmuTable, disk_gap, support_gaps,
};

/// What is missing for `gap`, in the interface's language.
pub(in crate::frontend) fn gap_text(gap: &SupportGap) -> String {
    match gap {
        SupportGap::Processor { .. } if !gap.reportable() => {
            label("settings.hardwareSupport.module")
        }
        SupportGap::Processor { reason, .. } => label(match reason {
            UnsupportedCpu::Vendor => "settings.hardwareSupport.vendor",
            UnsupportedCpu::Family => "settings.hardwareSupport.family",
            UnsupportedCpu::Sockets => "settings.hardwareSupport.sockets",
        }),
        SupportGap::SmuTable {
            reason, version, ..
        } => {
            let version = format!("0x{version:08X}");
            match reason {
                UnsupportedSmuTable::Version => {
                    tr!("settings.hardwareSupport.table", version = version)
                }
                UnsupportedSmuTable::Processor => {
                    tr!("settings.hardwareSupport.tableModel", version = version)
                }
            }
        }
        SupportGap::BoardChip { id, .. } => {
            tr!(
                "settings.hardwareSupport.boardChip",
                id = format!("0x{id:04X}")
            )
        }
        SupportGap::Memory { kind, .. } => {
            tr!("settings.hardwareSupport.memory", kind = kind)
        }
        SupportGap::Disk { model, .. } => {
            tr!("settings.hardwareSupport.disk", model = model)
        }
        SupportGap::UsbBridge { id, .. } => {
            tr!("settings.hardwareSupport.usbBridge", id = id)
        }
    }
}

/// The part of the computer that a page's hint is about.
#[derive(Clone, Copy)]
pub(in crate::frontend) enum SupportScope {
    All,
    /// With the motherboard, whose readings the processor's page shows.
    Processor,
    Memory,
    /// By the disk's number.
    Disk(u32),
}

impl SupportScope {
    /// Whether a gap that the snapshot tells belongs here.
    fn holds(self, gap: &SupportGap) -> bool {
        match self {
            Self::All => true,
            Self::Processor => matches!(
                gap,
                SupportGap::Processor { .. }
                    | SupportGap::SmuTable { .. }
                    | SupportGap::BoardChip { .. }
            ),
            Self::Memory => matches!(gap, SupportGap::Memory { .. }),
            Self::Disk(_) => false,
        }
    }
}

fn same_disk(previous: &[DiskStats], current: &[DiskStats], index: u64) -> bool {
    let at = |disk: &&DiskStats| u64::from(disk.info.index) == index;
    previous
        .iter()
        .find(at)
        .zip(current.iter().find(at))
        .is_some_and(|(old, new)| {
            std::sync::Arc::ptr_eq(&old.info, &new.info) || old.info.same_device(&new.info)
        })
}

impl Desktop {
    /// Drop a pending request along with its cached answer. Completion uses
    /// the request ID, so a late reply cannot fill a replacement disk's slot.
    pub(in crate::frontend) fn reconcile_disks(&mut self, current: &[DiskStats]) {
        let Some(previous) = self.snapshot.as_deref() else {
            return;
        };
        let previous = &previous.hardware.disks;
        let keep = |index| same_disk(previous, current, index);
        self.held.disk_details.retain(|&index, _| keep(index));
        self.pending.retain(|_, request| match request.cache {
            Some(Answer::DiskDetails(index)) => keep(index),
            _ => true,
        });
        if self
            .perf
            .disk_details_open
            .is_some_and(|open| !keep(open.disk))
        {
            self.perf.disk_details_open = None;
        }
    }

    pub(in crate::frontend) fn support_gaps(&self, scope: SupportScope) -> Vec<SupportGap> {
        let mut gaps: Vec<_> = self
            .snapshot
            .as_deref()
            .map(|snapshot| support_gaps(&snapshot.hardware))
            .unwrap_or_default();
        gaps.retain(|gap| scope.holds(gap));
        for gap in self
            .unsupported_disks(scope)
            .into_iter()
            .filter_map(disk_gap)
        {
            // Two disks of one model are one gap.
            if !gaps.contains(&gap) {
                gaps.push(gap);
            }
        }
        gaps
    }

    /// The present disks that a gap is known of, by their number: those whose
    /// details page has been opened. Nothing else reads them.
    fn unsupported_disks(&self, scope: SupportScope) -> Vec<&DiskDetails> {
        let Some(snapshot) = self.snapshot.as_deref() else {
            return Vec::new();
        };
        let mut disks: Vec<_> = snapshot
            .hardware
            .disks
            .iter()
            .map(|disk| disk.info.index)
            .filter(|index| match scope {
                SupportScope::All => true,
                SupportScope::Disk(shown) => shown == *index,
                SupportScope::Processor | SupportScope::Memory => false,
            })
            .filter_map(|index| self.held.disk_details.get(&u64::from(index)))
            .filter(|details| disk_gap(details).is_some())
            .collect();
        disks.sort_by_key(|details| details.index);
        disks
    }

    /// The lines on a page that say which readings are missing and why. None
    /// where nothing is missing.
    pub(in crate::frontend) fn support_hint(&self, scope: SupportScope) -> Option<AnyElement> {
        let gaps = self.support_gaps(scope);
        if gaps.is_empty() {
            return None;
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .text_size(theme::font(12.))
                .text_color(self.nav.palette.muted)
                .children(gaps.iter().map(|gap| div().child(gap_text(gap))))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::same_disk;
    use serde_json::json;

    #[test]
    fn removed_or_replaced_drives_lose_their_details() {
        let disk = |model| {
            serde_json::from_value::<argus_core::hardware::DiskStats>(
                json!({"info":{"index":1,"model":model}}),
            )
            .unwrap()
        };
        let old = [disk("Contoso SSD")];
        assert!(same_disk(&old, &[disk("Contoso SSD")], 1));
        assert!(!same_disk(&old, &[], 1));
        assert!(!same_disk(&old, &[disk("Contoso HDD")], 1));
    }
}
