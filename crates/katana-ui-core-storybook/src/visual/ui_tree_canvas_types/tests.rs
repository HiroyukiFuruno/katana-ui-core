use super::{
    UiTreeHitRect, UiTreeHostActionHit, UiTreeHostActionHitQuery, UiTreeInteractionTarget,
};
use katana_ui_core::render_model::{UiCursor, UiHostActionPlan, UiHostActionSpec, UiNodeId};

#[test]
fn hit_rect_contains_point_uses_rendered_bounds_contract() {
    let rect = UiTreeHitRect {
        x: 10,
        y: 20,
        width: 30,
        height: 40,
    };

    assert!(rect.contains_point(10.0, 20.0));
    assert!(rect.contains_point(39.9, 59.9));
    assert!(!rect.contains_point(9.9, 20.0));
    assert!(!rect.contains_point(40.0, 60.0));
}

#[test]
fn hit_rect_center_point_uses_rendered_bounds_contract() {
    let rect = UiTreeHitRect {
        x: 10,
        y: 20,
        width: 30,
        height: 40,
    };

    assert_eq!((25.0, 40.0), rect.center_point());
}

#[test]
fn host_action_query_filters_hits_by_rendered_bounds_contract() {
    let hits = vec![
        host_action_hit("outside", 0, 0, 10, 10),
        host_action_hit("inside", 20, 20, 10, 10),
    ];

    let ids = UiTreeHostActionHitQuery::new(&hits)
        .hits_at(25.0, 25.0)
        .map(|hit| hit.action.target.as_str())
        .collect::<Vec<_>>();

    assert_eq!(vec!["inside"], ids);
}

#[test]
fn host_action_query_prioritizes_specific_nested_hit_rect() {
    let hits = vec![
        host_action_hit("row", 0, 0, 200, 32),
        host_action_hit("checkbox", 8, 8, 16, 16),
    ];

    let ids = UiTreeHostActionHitQuery::new(&hits)
        .hits_at(12.0, 12.0)
        .map(|hit| hit.action.target.as_str())
        .collect::<Vec<_>>();

    assert_eq!(vec!["checkbox", "row"], ids);
}

#[test]
fn settings_row_action_precedes_nested_control_and_target_contains_point() {
    let rect = UiTreeHitRect {
        x: 0,
        y: 0,
        width: 120,
        height: 32,
    };
    let row = UiTreeHostActionHit {
        action: UiHostActionPlan::new(
            UiNodeId::new("settings-field:theme"),
            UiHostActionSpec::settings_field_control("Theme", "theme"),
        ),
        rect,
        cursor: UiCursor::Pointer,
    };
    let control = UiTreeHostActionHit {
        action: UiHostActionPlan::new(
            UiNodeId::new("settings-control:theme"),
            UiHostActionSpec::settings_field_control("Theme", "theme"),
        ),
        rect,
        cursor: UiCursor::Pointer,
    };
    let hits = [control, row.clone()];

    let ordered = UiTreeHostActionHitQuery::new(&hits)
        .cloned_hits_at(10.0, 10.0)
        .collect::<Vec<_>>();
    assert_eq!("settings-field:theme", ordered[0].action.target.as_str());

    let target = UiTreeInteractionTarget::from_action_hit(row);
    assert!(target.contains_point(10.0, 10.0));
    assert!(!target.contains_point(120.0, 10.0));
}

fn host_action_hit(
    target: &str,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> UiTreeHostActionHit {
    UiTreeHostActionHit {
        action: UiHostActionPlan::new(
            UiNodeId::new(target),
            UiHostActionSpec::command("test", "Test"),
        ),
        rect: UiTreeHitRect {
            x,
            y,
            width,
            height,
        },
        cursor: UiCursor::Pointer,
    }
}
