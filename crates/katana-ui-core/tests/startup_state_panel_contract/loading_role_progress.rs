use super::*;

#[test]
fn idle_and_loading_use_status_role_and_live_region_label() {
    let idle = StartupStatePanel::new("Startup").live_region_label("App startup status");
    let loading =
        StartupStatePanel::new("Startup").state(StartupState::loading(None, Some("Booting")));

    assert_eq!("status", idle.accessibility_role());
    assert_eq!("App startup status", idle.live_region_label_model());
    assert_eq!("status", loading.accessibility_role());

    let tree = UiTree::new(idle);
    assert_eq!(UiNodeKind::StartupStatePanel, tree.root().kind());
    assert_eq!(
        "status: App startup status",
        tree.root().props().accessibility_label
    );
    assert_eq!(UiVisualRole::Status, tree.root().props().visual_role);
}

#[test]
fn public_contract_excludes_splash_template_layout_fields() {
    let public_surface = include_str!("../../src/molecule/structured/startup_state_panel/types.rs");

    assert!(!public_surface.contains("SplashScreen"));
    assert!(!public_surface.contains("full_screen"));
    assert!(!public_surface.contains("background"));
    assert!(!public_surface.contains("centered"));
}

#[test]
fn loading_progress_none_is_indeterminate_and_uses_loading_dots() {
    let tree = UiTree::new(
        StartupStatePanel::new("Startup")
            .state(StartupState::loading(None, Some("Preparing")))
            .option(StartupStatePanelOptions::default().reduced_motion(false)),
    );
    let root = tree.root();

    assert!(root.props().loading);
    assert!(!root.props().determinate);
    assert_eq!(
        UiProgressMode::Indeterminate,
        root.props().loading_indicator.mode
    );
    assert!(
        root.children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::LoadingDots)
    );
    assert!(
        root.children()
            .iter()
            .any(|it| it.kind() == UiNodeKind::ProgressBar)
    );
}

#[test]
fn loading_progress_some_is_determinate_and_clamped() {
    let tree = UiTree::new(
        StartupStatePanel::new("Startup").state(StartupState::loading(
            Some(PROGRESS_OVER_MAX),
            Some("Downloading"),
        )),
    );
    let root = tree.root();
    let progress_nodes = root
        .children()
        .iter()
        .filter(|it| it.kind() == UiNodeKind::ProgressBar)
        .collect::<Vec<_>>();

    assert!(root.props().determinate);
    assert_eq!(1, progress_nodes.len(), "progress bar is rendered");
    assert_eq!(PROGRESS_CLAMPED_MAX, root.props().progress_percent);
    assert_eq!(
        UiProgressMode::Determinate,
        progress_nodes[0].props().loading_indicator.mode
    );
    assert_eq!(
        PROGRESS_CLAMPED_MAX,
        progress_nodes[0].props().progress_percent
    );
}

#[test]
fn reduced_motion_downgrades_loading_animation() {
    let tree = UiTree::new(
        StartupStatePanel::new("Startup")
            .state(StartupState::loading(None, Some("Preparing")))
            .option(StartupStatePanelOptions::default().reduced_motion(true)),
    );
    let loading_dots_nodes = tree
        .root()
        .children()
        .iter()
        .filter(|it| it.kind() == UiNodeKind::LoadingDots)
        .collect::<Vec<_>>();

    assert_eq!(1, loading_dots_nodes.len(), "loading dots are rendered");
    assert!(
        loading_dots_nodes[0]
            .props()
            .loading_indicator
            .reduced_motion
    );
    assert_eq!(
        UiAnimationState::Idle,
        loading_dots_nodes[0]
            .props()
            .loading_indicator
            .animation_state
    );
}

#[test]
fn error_uses_alert_role_and_optional_retry_cancel_buttons() {
    let tree = UiTree::new(StartupStatePanel::new("Startup").state(StartupState::error(
        "Could not open workspace",
        true,
        true,
    )));
    let root = tree.root();

    assert_eq!("alert", root.props().accessibility_label);
    assert_eq!(UiVisualRole::Status, root.props().visual_role);
    assert_eq!(
        2,
        root.children()
            .iter()
            .filter(|it| it.kind() == UiNodeKind::Button)
            .count()
    );
}
