use super::*;
use crate::render_model::{UiHostActionPlan, UiHostActionSpec};

#[test]
fn form_field_defaults_to_no_host_action() {
    let node = UiNode::from(FormField::new("Dark"));

    assert!(UiHostActionPlan::collect_from_root(&node).is_empty());
}

#[test]
fn form_field_accepts_explicit_host_action() {
    let node = UiNode::from(
        FormField::new("Dark")
            .host_action(UiHostActionSpec::settings_field_control("Dark", "dark")),
    );
    let plan = UiHostActionPlan::collect_from_root(&node)
        .into_iter()
        .find_map(|plan| plan.settings_field_control_target());

    assert_eq!(
        Some("dark"),
        plan.as_ref().map(|target| target.field_id.as_str())
    );
}
