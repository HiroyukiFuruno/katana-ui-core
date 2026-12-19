use super::*;

impl NavigationActionPort for Port {
    fn activate(&mut self, _: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

pub(super) fn lease(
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

pub(super) fn root(
    projection: Projection,
    revision: u64,
    empty_outline_label: bool,
) -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease(projection, revision, empty_outline_label))
        .expect("retained root")
}

pub(super) fn dialog() -> SelectionDialogProjectionLease {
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

pub(super) fn modal_disabled_projection_error(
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
