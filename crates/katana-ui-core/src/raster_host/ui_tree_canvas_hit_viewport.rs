use crate::raster_host::ui_tree_canvas_types::{
    UiTreeHitRect, UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea,
};
use katana_ui_core::render_model::{UiNode, UiNodeId};

pub(super) fn clip_action_hits_to_viewport(
    hits: Vec<UiTreeHostActionHit>,
    area: UiTreeRenderArea,
) -> Vec<UiTreeHostActionHit> {
    hits.into_iter()
        .filter_map(|mut hit| {
            hit.rect = clip_document_rect_to_viewport(hit.rect, area)?;
            Some(hit)
        })
        .collect()
}

pub(super) fn clip_node_hits_to_viewport(
    hits: Vec<UiTreeNodeHit>,
    area: UiTreeRenderArea,
) -> Vec<UiTreeNodeHit> {
    hits.into_iter()
        .filter_map(|mut hit| {
            hit.rect = clip_document_rect_to_viewport(hit.rect, area)?;
            Some(hit)
        })
        .collect()
}

fn clip_document_rect_to_viewport(
    rect: UiTreeHitRect,
    area: UiTreeRenderArea,
) -> Option<UiTreeHitRect> {
    let source_y = area.scroll_y.round().max(0.0) as usize;
    let visible_left = rect.x;
    let visible_right = rect.x.saturating_add(rect.width).min(area.width);
    let visible_top = rect.y.max(source_y);
    let visible_bottom = rect
        .y
        .saturating_add(rect.height)
        .min(source_y.saturating_add(area.height));
    if visible_right <= visible_left || visible_bottom <= visible_top {
        return None;
    }
    Some(UiTreeHitRect {
        x: area.x.saturating_add(visible_left),
        y: area.y.saturating_add(visible_top.saturating_sub(source_y)),
        width: visible_right.saturating_sub(visible_left),
        height: visible_bottom.saturating_sub(visible_top),
    })
}

pub(super) fn semantic_node_id(node: &UiNode) -> Option<UiNodeId> {
    let value = node.props().common.semantic_node_id.trim();
    (!value.is_empty()).then(|| value.to_string().into())
}

#[cfg(test)]
mod tests {
    use super::{UiTreeHitRect, UiTreeRenderArea, clip_document_rect_to_viewport};

    #[test]
    fn empty_document_rect_is_not_hittable() {
        let area = UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 20,
            height: 20,
            scroll_y: 0.0,
        };
        assert_eq!(
            None,
            clip_document_rect_to_viewport(
                UiTreeHitRect {
                    x: 20,
                    y: 0,
                    width: 0,
                    height: 10
                },
                area
            )
        );
        assert_eq!(
            None,
            clip_document_rect_to_viewport(
                UiTreeHitRect {
                    x: 0,
                    y: 20,
                    width: 10,
                    height: 0
                },
                area
            )
        );
    }
}
