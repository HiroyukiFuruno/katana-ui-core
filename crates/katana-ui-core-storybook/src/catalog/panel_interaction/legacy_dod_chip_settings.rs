use super::{BeforeAfterReport, SettingsMutationReport, TypedOptionMutationReport};

use crate::catalog::StoryExample;

#[derive(Debug, Clone, Copy)]
struct ChipSettingOption {
    page: &'static str,
    name: &'static str,
    value_type: &'static str,
    before: &'static str,
    after: &'static str,
    event: &'static str,
    state_prefix: &'static str,
}

#[path = "legacy_dod_chip_settings/chip.rs"]
mod chip;
pub(super) use chip::settings_mutations;

#[path = "legacy_dod_chip_settings/chip_options.rs"]
mod chip_options;
