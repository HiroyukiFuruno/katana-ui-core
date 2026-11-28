use super::StorybookWindowState;

pub(super) fn assert_diagnostics_list_runtime(setting: &str, state: &StorybookWindowState) {
    let diagnostics = &state.screen_state.live.diagnostics_list;
    let options = diagnostics.option_state();
    match setting {
        "diagnostics.group_by" => {
            assert!(options.group_by_source);
            assert_eq!("diagnostic_group_by_source", diagnostics.callback_action());
        }
        "diagnostics.sort_by" => {
            assert!(options.sort_by_location);
            assert_eq!("diagnostic_sort_by_location", diagnostics.callback_action());
        }
        "diagnostics.severity_filter" => {
            assert!(options.severity_filter_error_only);
            assert!(diagnostics.has_error_filter());
            assert_eq!("diagnostic_filter_error", diagnostics.callback_action());
        }
        "diagnostics.wrap_error_navigation" => {
            assert!(options.wrap_error_navigation_disabled);
            assert_eq!(
                "diagnostic_wrap_navigation_disabled",
                diagnostics.callback_action()
            );
        }
        "diagnostics.virtualization" => {
            assert!(options.virtualization_windowed);
            assert_eq!(
                "diagnostic_virtualization_windowed",
                diagnostics.callback_action()
            );
        }
        "diagnostics.bulk_action" => {
            assert!(options.bulk_action_apply);
            assert!(diagnostics.has_bulk_applied());
            assert_eq!("diagnostic_bulk_apply", diagnostics.callback_action());
        }
        "diagnostics.fix_preview" => {
            assert!(options.fix_preview_collapsed);
            assert!(!diagnostics.has_fix_preview());
            assert_eq!("diagnostic_fix_preview", diagnostics.callback_action());
        }
        _ => {}
    }
}
