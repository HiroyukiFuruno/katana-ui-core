use super::{UiTreeHitRect, UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea};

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

pub(super) fn clip_document_rect_to_viewport(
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
