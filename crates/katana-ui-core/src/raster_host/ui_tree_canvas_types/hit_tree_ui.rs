use super::{
    RgbaSourceRect, UiNodeId, UiTreeHitRect, UiTreeHostActionHit, UiTreeHostActionHitQuery,
    UiTreeInteractionTarget, UiTreeNodeHit,
};

impl RgbaSourceRect {
    #[must_use]
    pub fn full(width: u32, height: u32) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        }
    }
}

impl UiTreeHitRect {
    #[must_use]
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        let left = self.x as f32;
        let top = self.y as f32;
        let right = left + self.width as f32;
        let bottom = top + self.height as f32;
        x >= left && x < right && y >= top && y < bottom
    }

    #[must_use]
    pub fn center_point(&self) -> (f32, f32) {
        (
            self.x as f32 + self.width as f32 / 2.0,
            self.y as f32 + self.height as f32 / 2.0,
        )
    }

    #[must_use]
    pub fn area(&self) -> usize {
        self.width.saturating_mul(self.height)
    }
}

impl UiTreeHostActionHit {
    #[must_use]
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        self.rect.contains_point(x, y)
    }

    #[must_use]
    pub fn center_point(&self) -> (f32, f32) {
        self.rect.center_point()
    }
}

impl UiTreeNodeHit {
    #[must_use]
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        self.rect.contains_point(x, y)
    }
}

impl UiTreeInteractionTarget {
    #[must_use]
    pub fn from_hits_at(
        hits: &[UiTreeHostActionHit],
        node_hits: &[UiTreeNodeHit],
        x: f32,
        y: f32,
    ) -> Option<Self> {
        UiTreeHostActionHitQuery::new(hits)
            .cloned_hits_at(x, y)
            .next()
            .map(Self::from_action_hit)
            .or_else(|| {
                node_hits
                    .iter()
                    .filter(|hit| hit.contains_point(x, y))
                    .min_by_key(|hit| hit.rect.area())
                    .cloned()
                    .map(Self::from_node_hit)
            })
    }

    #[must_use]
    pub fn from_action_hit(hit: UiTreeHostActionHit) -> Self {
        Self {
            node_id: hit.action.target.clone(),
            semantic_node_id: None,
            action: Some(hit.action),
            rect: hit.rect,
            cursor: hit.cursor,
        }
    }

    #[must_use]
    pub fn from_node_hit(hit: UiTreeNodeHit) -> Self {
        Self {
            node_id: hit.node_id,
            semantic_node_id: hit.semantic_node_id,
            action: None,
            rect: hit.rect,
            cursor: hit.cursor,
        }
    }

    #[must_use]
    pub fn hover_node_id(&self) -> UiNodeId {
        self.semantic_node_id
            .clone()
            .unwrap_or_else(|| self.node_id.clone())
    }

    #[must_use]
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        self.rect.contains_point(x, y)
    }
}

impl<'a> UiTreeHostActionHitQuery<'a> {
    #[must_use]
    pub fn new(hits: &'a [UiTreeHostActionHit]) -> Self {
        Self { hits }
    }

    pub fn hits_at(self, x: f32, y: f32) -> impl Iterator<Item = &'a UiTreeHostActionHit> {
        let mut hits = self
            .hits
            .iter()
            .filter(move |hit| hit.contains_point(x, y))
            .collect::<Vec<_>>();
        hits.sort_by_key(|hit| (hit_priority(hit), hit.rect.area()));
        hits.into_iter()
    }

    pub fn cloned_hits_at(self, x: f32, y: f32) -> impl Iterator<Item = UiTreeHostActionHit> + 'a {
        self.hits_at(x, y).cloned()
    }
}

pub(super) fn hit_priority(hit: &UiTreeHostActionHit) -> usize {
    let Some(target) = hit.action.settings_field_control_target() else {
        return 1;
    };
    let row_target = format!("settings-field:{}", target.field_id);
    if hit.action.target.as_str() == row_target {
        return 0;
    }
    1
}
