use super::{
    ADDITIONAL_CHILD_RECORD_SLOT_COUNT, ArtifactCompositeFrame, EguiTextCommandSurfaceOutput,
    EguiTextCommandSurfaceRootAccessKitReference, EguiTextCommandSurfaceRootDimensions,
    EguiTextCommandSurfaceRootDimensionsWire, EguiTextCommandSurfaceRootFrame,
    ROOT_CHILD_RECORD_SLOT_COUNT, RootRecordMaterial, hash_serialized,
};

impl EguiTextCommandSurfaceRootDimensions {
    #[must_use]
    pub const fn width(self) -> u32 {
        self.width
    }

    #[must_use]
    pub const fn height(self) -> u32 {
        self.height
    }
}

impl EguiTextCommandSurfaceRootAccessKitReference {
    #[must_use]
    pub fn snapshot_hash(&self) -> &str {
        &self.snapshot_hash
    }
}

impl EguiTextCommandSurfaceRootFrame {
    #[must_use]
    pub fn identity(&self) -> &str {
        &self.identity
    }

    #[must_use]
    pub const fn state_revision(&self) -> u64 {
        self.state_revision
    }

    #[must_use]
    pub const fn dimensions(&self) -> EguiTextCommandSurfaceRootDimensions {
        self.dimensions
    }

    #[must_use]
    pub fn rgba_hash(&self) -> &str {
        &self.rgba_hash
    }

    #[must_use]
    pub fn paint_plan_hash(&self) -> &str {
        &self.paint_plan_hash
    }

    #[must_use]
    pub fn record_hash(&self) -> &str {
        &self.record_hash
    }

    #[must_use]
    pub const fn accessibility(&self) -> &EguiTextCommandSurfaceRootAccessKitReference {
        &self.accessibility
    }
}

pub(in super::super) fn build_frame(
    identity: &str,
    state_revision: u64,
    output: &EguiTextCommandSurfaceOutput,
    composite: &ArtifactCompositeFrame,
) -> Result<EguiTextCommandSurfaceRootFrame, String> {
    let accessibility_hash =
        super::super::super::accesskit_evidence::snapshot_hash(&output.accesskit_evidence)?;
    let bounds = composite.canvas.ui_rect();
    let dimensions = EguiTextCommandSurfaceRootDimensions {
        width: bounds.width,
        height: bounds.height,
    };
    let additional = additional_record_hashes(output)?;
    let material = RootRecordMaterial {
        identity,
        state_revision,
        dimensions: EguiTextCommandSurfaceRootDimensionsWire {
            width: dimensions.width,
            height: dimensions.height,
        },
        rgba_hash: &composite.pixel_hash,
        paint_plan_hash: &composite.paint_plan_hash,
        child_record_hashes: child_record_hashes(
            output,
            additional.each_ref().map(Option::as_deref),
        ),
        accessibility_hash: &accessibility_hash,
    };
    let record_hash = hash_serialized(&material)?;
    Ok(EguiTextCommandSurfaceRootFrame {
        identity: identity.to_string(),
        state_revision,
        dimensions,
        rgba_hash: composite.pixel_hash.clone(),
        paint_plan_hash: composite.paint_plan_hash.clone(),
        record_hash,
        accessibility: EguiTextCommandSurfaceRootAccessKitReference {
            snapshot_hash: accessibility_hash,
        },
    })
}

pub(super) fn additional_record_hashes(
    output: &EguiTextCommandSurfaceOutput,
) -> Result<[Option<String>; ADDITIONAL_CHILD_RECORD_SLOT_COUNT], String> {
    let status_bar_hash = output
        .status_bar
        .as_ref()
        .map(|value| hash_serialized(&value.paint_plan))
        .transpose()?;
    let diagnostics_list_hash = output
        .diagnostics_list
        .as_ref()
        .map(|value| hash_serialized(&value.paint_plan))
        .transpose()?;
    let preview_hash = output
        .preview
        .as_ref()
        .map(|value| hash_serialized(&value.paint_plan))
        .transpose()?;
    Ok([status_bar_hash, diagnostics_list_hash, preview_hash])
}

pub(super) fn child_record_hashes<'a>(
    output: &'a EguiTextCommandSurfaceOutput,
    additional: [Option<&'a str>; ADDITIONAL_CHILD_RECORD_SLOT_COUNT],
) -> [Option<&'a str>; ROOT_CHILD_RECORD_SLOT_COUNT] {
    [
        Some(output.text.artifact.frame_record_hash.as_str()),
        output
            .toolbar
            .as_ref()
            .map(|value| value.artifact.frame_record_hash.as_str()),
        output
            .search
            .as_ref()
            .map(|value| value.artifact.frame_record_hash.as_str()),
        output.floating.as_ref().and_then(|value| {
            value
                .artifact
                .as_ref()
                .map(|artifact| artifact.frame_record_hash.as_str())
        }),
        output.context_menu.as_ref().and_then(|value| {
            value
                .artifact
                .as_ref()
                .map(|artifact| artifact.frame_record_hash.as_str())
        }),
        additional[0],
        additional[1],
        additional[2],
    ]
}
