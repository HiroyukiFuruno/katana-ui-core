use super::*;

#[test]
fn progress_action_hit_uses_its_visible_control_bounds() {
    let root = UiNode::new(UiNodeKind::ProgressBar, "progress")
        .host_action(UiHostActionSpec::command("progress.activate", "Activate"));
    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 3,
            y: 5,
            width: 220,
            height: 120,
            scroll_y: 0.0,
        },
    );

    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].action.action_id, "progress.activate");
    assert_eq!((hits[0].rect.x, hits[0].rect.y), (3, 5));
    assert!(hits[0].rect.width > 0 && hits[0].rect.height > 0);
}

#[test]
fn unframed_image_hit_uses_natural_target_size_and_gap_advance() {
    let image: UiNode =
        ImageSurface::from_rgba("image", "hit-natural", 2, 2, [255, 0, 0, 255].repeat(4))
            .kuc_expect("valid image")
            .into();
    let image_common = image
        .props()
        .common
        .clone()
        .semantic_node_id("image-semantic");
    let image = image.common(image_common);
    let root = UiNode::new(UiNodeKind::Column, "").child(image).child(
        UiNode::from(Button::new("after"))
            .host_action(UiHostActionSpec::command("after", "After image")),
    );

    let area = UiTreeRenderArea {
        x: 7,
        y: 11,
        width: 80,
        height: 80,
        scroll_y: 0.0,
    };
    let hits = UiTreeHostActionHitCollector::collect(&root, area);
    let node_hits = UiTreeHostActionHitCollector::collect_node_hits_with_renderers(
        &root,
        area,
        &TextRenderer::load(&UiCoreFacade::default(), "body"),
        &TextRenderer::load(&UiCoreFacade::default(), "body"),
        &TextRenderer::load(&UiCoreFacade::default(), "code"),
        UiTreeDocumentTypography::default(),
    );
    let image_hit = node_hits
        .iter()
        .find(|hit| {
            hit.semantic_node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == "image-semantic")
        })
        .kuc_expect("image hit");
    let button_hit = hits
        .iter()
        .find(|hit| hit.action.action_id == "after")
        .kuc_expect("button hit");

    assert_eq!(7, image_hit.rect.x);
    assert_eq!(11, image_hit.rect.y);
    assert_eq!(2, image_hit.rect.width);
    assert_eq!(2, image_hit.rect.height);
    assert_eq!(11 + 2 + NODE_GAP, button_hit.rect.y);
}

#[test]
fn collects_checkbox_action_rect_with_kuc_cursor() {
    let root = UiNode::from(Checkbox::new("").value("[ ]"))
        .host_action(UiHostActionSpec::command("ui.task.toggle", "Toggle task").payload("list:0"));

    let hits = UiTreeHostActionHitCollector::collect(
        &root,
        UiTreeRenderArea {
            x: 9,
            y: 13,
            width: 160,
            height: 80,
            scroll_y: 0.0,
        },
    );

    assert_eq!(1, hits.len());
    assert_eq!("ui.task.toggle", hits[0].action.action_id);
    assert_eq!(UiCursor::Pointer, hits[0].cursor);
    assert_eq!(
        UiTreeHitRect {
            x: 9,
            y: 13,
            width: 16,
            height: 20,
        },
        hits[0].rect
    );
}

#[test]
fn collects_task_row_action_rect_without_expanding_checkbox_hit() {
    let checkbox = UiNode::from(Checkbox::new("").value("[ ]"))
        .host_action(UiHostActionSpec::task_control("Toggle task", "list", 0));
    let row: UiNode = UiNode::from(
        Row::new()
            .value("[ ]")
            .child(checkbox)
            .child(Text::new("Pending task")),
    )
    .host_action(UiHostActionSpec::task_control("Toggle task", "list", 0));

    let hits = UiTreeHostActionHitCollector::collect(
        &row,
        UiTreeRenderArea {
            x: 9,
            y: 13,
            width: 160,
            height: 80,
            scroll_y: 0.0,
        },
    );
    let checkbox_hit = hits
        .iter()
        .find(|hit| hit.rect.width == 16)
        .kuc_expect("checkbox hit must stay on rendered checkbox");
    let row_hit = hits
        .iter()
        .find(|hit| hit.rect.width > 80)
        .kuc_expect("row body hit must be represented by row action");
    let row_action = row_hit
        .action
        .task_control_action_from_root(&row)
        .kuc_expect("row action must keep task marker contract");

    assert_eq!(checkbox_hit.action.action_id, row_hit.action.action_id);
    assert_eq!("[ ]", row_action.current_marker.marker());
    assert_eq!(0, row_action.row_index);
}
