use super::{
    AccessKitTargetClass, EguiTextCommandSurfaceRootOutput, KucAccessKitNodeObservation, KucBounds,
    KucLiveUnicodeObservation, UiRect,
};
impl KucLiveUnicodeObservation {
    pub(super) fn observed_accesskit(
        output: &EguiTextCommandSurfaceRootOutput,
        canvas: UiRect,
    ) -> (Option<u64>, Option<KucAccessKitNodeObservation>) {
        let raster = &output.evidence_text.raster;
        let surface = output.evidence_text.record.frame.surface_bounds;
        let accesskit_node_id = output
            .accesskit_evidence
            .iter()
            .find(|entry| {
                entry.target_class == AccessKitTargetClass::TextSurfaceContextTarget
                    && entry.bounds == surface
            })
            .map(|entry| entry.response_id.value());
        let accesskit = output
            .accesskit_text_input_nodes
            .iter()
            .find(|node| {
                node.is_text_input()
                    && node.value.as_deref() == Some(raster.text.as_str())
                    && node.bounds.is_some_and(|bounds| {
                        f64::from_bits(bounds.x0_bits) == f64::from(surface.x)
                            && f64::from_bits(bounds.y0_bits) == f64::from(surface.y)
                    })
            })
            .and_then(|node| {
                let bounds = node.bounds?;
                Some(KucAccessKitNodeObservation {
                    node_id: accesskit_node_id?.to_string(),
                    role: format!("{:?}", node.role),
                    value: node.value.clone()?,
                    scalar_sequence: node.scalar_sequence.clone(),
                    bounds: KucBounds::new(
                        (f64::from_bits(bounds.x0_bits) - f64::from(canvas.x)).max(0.0) as u32,
                        (f64::from_bits(bounds.y0_bits) - f64::from(canvas.y)).max(0.0) as u32,
                        (f64::from_bits(bounds.x1_bits) - f64::from_bits(bounds.x0_bits)).max(0.0)
                            as u32,
                        (f64::from_bits(bounds.y1_bits) - f64::from_bits(bounds.y0_bits)).max(0.0)
                            as u32,
                    ),
                })
            });
        (accesskit_node_id, accesskit)
    }
}
