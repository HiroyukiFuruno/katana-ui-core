use super::ChipSettingOption;

mod chip_options_attachment_chip;
mod chip_options_chip;
mod chip_options_chip_group;

pub(super) fn all_options() -> Vec<ChipSettingOption> {
    [
        chip_options_chip::OPTIONS.iter().copied(),
        chip_options_attachment_chip::OPTIONS.iter().copied(),
        chip_options_chip_group::OPTIONS.iter().copied(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
