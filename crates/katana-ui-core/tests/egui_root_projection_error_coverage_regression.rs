#![cfg(feature = "egui")]

use katana_ui_core::atom::TextArea;
use katana_ui_core::egui::text_command_surface::{
    BreadcrumbProjectionLease, EditorViewportProjectionLease,
    EguiTextCommandSurfaceHostProjectionEncoder, EguiTextCommandSurfaceHostProjectionLease,
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfacePresentation,
    EguiTextCommandSurfaceRootFactory, KucDialogControls, KucDialogTarget,
    KucOpaqueHostEffectError, KucRootEventBatchContext, NavigationActionPort, NavigationEntry,
    NavigationPortError, NavigationTarget, PreviewControlsProjectionLease, PreviewOperation,
    SearchResultMode, SearchResultProjection, SelectionDialogProjection,
    SelectionDialogProjectionLease, TextCommandSurfaceStyle,
};
use katana_ui_core::render_model::{UiImageSurfaceProps, UiTextSpan};
use katana_ui_core::text_surface::{
    TextSurface, TextSurfacePresentation, TextSurfaceProps, TextSurfaceViewport,
};

const VIEWPORT: egui::Vec2 = egui::vec2(900.0, 600.0);

struct Port;

impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

enum Projection {
    Preview,
    Breadcrumb,
}

fn lease(
    projection: Projection,
    revision: u64,
    empty_outline_label: bool,
) -> EguiTextCommandSurfaceHostProjectionLease {
    let text = TextSurface::new(TextSurfaceProps::new(
        TextArea::new("root-projection-error").value("root projection error"),
        Vec::<UiTextSpan>::new(),
        TextSurfaceViewport::new(0, 0, 900, 600),
    ));
    let presentation = EguiTextCommandSurfacePresentation {
        text_state_id: None,
        text: TextSurfacePresentation::from_props(text.props()),
        toolbar: None,
        floating: None,
        search: None,
        context_menu: None,
    };
    let token = EguiTextCommandSurfaceHostProjectionEncoder::token(
        revision,
        b"root-projection-error",
        presentation,
        TextCommandSurfaceStyle::standard().expect("style"),
    )
    .expect("token");
    let lease = EguiTextCommandSurfaceHostProjectionLease::new(
        token,
        |_context: KucRootEventBatchContext| Ok::<_, KucOpaqueHostEffectError>(None),
    );
    match projection {
        Projection::Preview => lease.with_editor_viewport(
            EditorViewportProjectionLease::new(
                UiImageSurfaceProps::new("preview", 1, 1, vec![255; 4]).expect("image"),
            )
            .with_controls(PreviewControlsProjectionLease::new(
                vec![
                    PreviewOperation::new("outline", "Outline", "open outline").outline(vec![
                        NavigationEntry::new(
                            "empty-outline-label",
                            if empty_outline_label {
                                ""
                            } else {
                                "Outline row"
                            },
                            "empty outline label",
                        ),
                    ]),
                ],
                Port,
            )),
        ),
        Projection::Breadcrumb => lease.with_breadcrumb(BreadcrumbProjectionLease::new(
            vec![NavigationEntry::new("leaf", "", "breadcrumb")],
            Port,
        )),
    }
}

fn root(
    projection: Projection,
    revision: u64,
    empty_outline_label: bool,
) -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(projection, revision, empty_outline_label))
        .expect("retained root")
}

fn dialog() -> SelectionDialogProjectionLease {
    let target = KucDialogTarget::from_opaque_bytes(b"modal");
    SelectionDialogProjectionLease::new(
        1,
        "Modal",
        KucDialogControls {
            cancel: "Cancel".into(),
            select: "Select".into(),
            search: "Search".into(),
            include: "Include".into(),
            exclude: "Exclude".into(),
            clear_history: "Clear".into(),
            delete_history: "Delete".into(),
            empty: "Empty".into(),
        },
        SelectionDialogProjection::Search(SearchResultProjection {
            active_mode: target.clone(),
            modes: vec![SearchResultMode {
                target,
                label: "All".into(),
                query: String::new(),
                include: None,
                exclude: None,
                options: Vec::new(),
                history: Vec::new(),
                results: Vec::new(),
                searched: false,
            }],
        }),
    )
    .expect("dialog")
}

fn frame(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> (Result<(), String>, egui::FullOutput) {
    context.enable_accesskit();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEWPORT)),
            events,
            ..Default::default()
        },
        |ui| result = Some(root.show(ui).map(|_| ())),
    );
    output.textures_delta.clear();
    (
        result
            .expect("root show runs")
            .map_err(|error| error.to_string()),
        output,
    )
}

fn node(full: &egui::FullOutput, label: &str) -> egui::accesskit::NodeId {
    full.platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find_map(|(id, node)| (node.label() == Some(label)).then_some(*id))
        })
        .expect("preview control node")
}

fn click(node: egui::accesskit::NodeId) -> egui::Event {
    egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: node,
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    })
}

fn modal_disabled_projection_error(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> String {
    root.synchronize_selection_dialog(dialog())
        .expect("open dialog");
    frame(context, root, Vec::new())
        .0
        .expect_err("disabled projection raster failure must propagate")
}

#[test]
fn coverage_regression_modal_disabled_preview_error_reaches_root_show() {
    let context = egui::Context::default();
    let mut root = root(Projection::Preview, 1, false);
    let (_, initial) = frame(&context, &mut root, Vec::new());
    let (opened, _) = frame(
        &context,
        &mut root,
        vec![click(node(&initial, "open outline"))],
    );
    opened.expect("normal outline opens before the projection changes");
    root.synchronize_with_lease(lease(Projection::Preview, 2, true))
        .expect("host synchronizes an updated outline projection");

    let error = modal_disabled_projection_error(&context, &mut root);
    assert!(
        error.contains("platform text raster request must not be empty"),
        "{error}"
    );
}

#[test]
fn coverage_regression_modal_disabled_breadcrumb_error_reaches_root_show() {
    let context = egui::Context::default();
    let error =
        modal_disabled_projection_error(&context, &mut root(Projection::Breadcrumb, 1, false));
    assert!(
        error.contains("platform text raster request must not be empty"),
        "{error}"
    );
}
