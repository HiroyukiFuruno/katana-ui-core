#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectionMotionTransition {
    None,
    Begin,
    Advance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FindMotionTransition {
    None,
    Begin,
    Advance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DropdownMotionTransition {
    None,
    BeginTrigger,
    Advance,
    BeginItem,
}

const DEFAULT_SCENARIO_REVISION: u64 = 1;

const WORKSPACE_PREVIEW_DIMENSION: u32 = 2;

const WORKSPACE_PREVIEW_DISPLAY_DIMENSION: u32 = 0;

const WORKSPACE_PREVIEW_CONTENT_SCALE: u32 = 100;

const WORKSPACE_PREVIEW_RGBA: &[u8] = &[
    36, 42, 54, 255, 74, 85, 104, 255, 74, 85, 104, 255, 36, 42, 54, 255,
];

mod scenario_factory;

pub use scenario_factory::FullTextCommandSurfaceScenarioFactory;

struct NoopRouter;

impl super::KucRootEffectRouter for NoopRouter {
    fn route(
        &mut self,
        _context: super::KucRootEventBatchContext,
    ) -> Result<Option<super::KucOpaqueHostEffectBatch>, super::KucOpaqueHostEffectError> {
        Ok(None)
    }
}

/// KUC-only terminal sink for the deterministic generic navigation-input scenario.
///
/// It consumes the one-shot value without decoding or publishing it. Real host
/// projections supply their own private port; this scenario proves retained input
/// and opaque event transport only.
struct NavigationInputAcknowledgementPort;

/// KUC-only terminal sink for a generic tab-strip scenario.
///
/// The scenario owns the targets and never exposes a tab/group operation to a
/// Storybook or another consumer. Real hosts supply a private port that resolves
/// the same sealed proposal against their authoritative state.
struct WorkspaceTabsAcknowledgementPort;

fn workspace_tabs_editor_viewport_lease() -> EditorViewportProjectionLease {
    /* WHY: 固定fixtureは構築時点で検証済みのため、実行時に到達不能な失敗境界を持たせない。 */
    let preview = UiImageSurfaceProps {
        fingerprint: "generic-workspace-preview".to_string(),
        width: WORKSPACE_PREVIEW_DIMENSION,
        height: WORKSPACE_PREVIEW_DIMENSION,
        display_width: WORKSPACE_PREVIEW_DISPLAY_DIMENSION,
        display_height: WORKSPACE_PREVIEW_DISPLAY_DIMENSION,
        display_width_milli: WORKSPACE_PREVIEW_DISPLAY_DIMENSION,
        display_height_milli: WORKSPACE_PREVIEW_DISPLAY_DIMENSION,
        rgba: WORKSPACE_PREVIEW_RGBA.to_vec(),
        content_scale: WORKSPACE_PREVIEW_CONTENT_SCALE,
        fit: UiImageSurfaceFit::Contain,
        accessibility_label: "Generic preview".to_string(),
        selection_text: String::new(),
        highlight_rects: Vec::new(),
        transform: UiImageSurfaceTransform::default(),
    };
    EditorViewportProjectionLease::new(preview)
}

#[path = "part4/lease_tabs_workspace.rs"]
mod lease_tabs_workspace;
pub(super) use lease_tabs_workspace::{issue_lease, issue_lease_at_revision};
