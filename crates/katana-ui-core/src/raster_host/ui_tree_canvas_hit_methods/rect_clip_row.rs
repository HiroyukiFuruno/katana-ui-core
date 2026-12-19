use super::{UiTreeHitRect, UiTreeHostActionHitCollector, UiTreeNodeHit};

impl UiTreeHostActionHitCollector<'_> {
    pub(in super::super) fn advance_y(&mut self, amount: usize) {
        self.y = self.y.saturating_add(amount);
        self.text_logical_y += amount as f32;
    }
}

pub(super) fn logical_rect_height(logical_top: f32, height: usize) -> usize {
    let top = logical_top.floor().max(0.0) as usize;
    ((logical_top + height as f32).ceil().max(0.0) as usize).saturating_sub(top)
}

pub(super) fn clip_node_hits_to_row(
    hits: &mut Vec<UiTreeNodeHit>,
    start: usize,
    row_top: usize,
    row_bottom: usize,
) {
    let clipped = hits
        .drain(start..)
        .filter_map(|mut hit| {
            hit.rect = clip_row_rect(hit.rect, row_top, row_bottom)?;
            Some(hit)
        })
        .collect::<Vec<_>>();
    hits.extend(clipped);
}

pub(super) fn clip_row_rect(
    mut rect: UiTreeHitRect,
    row_top: usize,
    row_bottom: usize,
) -> Option<UiTreeHitRect> {
    let top = rect.y.max(row_top);
    let bottom = rect.y.saturating_add(rect.height).min(row_bottom);
    if bottom <= top {
        return None;
    }
    rect.y = top;
    rect.height = bottom.saturating_sub(top);
    Some(rect)
}
