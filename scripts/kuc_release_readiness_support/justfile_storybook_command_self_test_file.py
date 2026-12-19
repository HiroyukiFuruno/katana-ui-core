from pathlib import Path


def write_justfile_storybook_command_self_test_file(
    root: Path,
    use_target_rustc: bool,
) -> None:
    root.mkdir(parents=True, exist_ok=True)
    target_scoped = (
        "storybook:\n"
        "    {{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings\n"
        "    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window 0\n"
        "\n"
        "storybook-summary:\n"
        "    {{CARGO}} rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings\n"
        "    {{CARGO}} run -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked\n"
        "\n"
        "storybook-modal:\n"
        "    {{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings\n"
        "    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-modal-window 0\n"
        "\n"
        "storybook-check:\n"
        "    {{CARGO}} rustc -p katana-ui-core-storybook --lib --locked -- -D warnings\n"
        "    {{CARGO}} rustc -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings\n"
        "\n"
        "storybook-visual-snapshot:\n"
        "    {{CARGO}} rustc --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- -D warnings\n"
        "    {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --visual-snapshot target/storybook-panel.png\n"
    )
    dependency_wide = (
        "storybook:\n"
        "    RUSTFLAGS=\"-D warnings\" {{CARGO}} run --release -p katana-ui-core-storybook --bin katana-ui-core-storybook --locked -- --open-window 0\n"
        "\n"
        "storybook-check:\n"
        "    RUSTFLAGS=\"-D warnings\" {{CARGO}} check -p katana-ui-core-storybook --all-targets --locked\n"
    )
    source = target_scoped if use_target_rustc else dependency_wide
    (root / "Justfile").write_text(source, encoding="utf-8")


def write_coverage_workflow_routing_self_test_files(
    root: Path,
    skip_release_duplicate: bool,
) -> None:
    workflows = root / ".github/workflows"
    workflows.mkdir(parents=True, exist_ok=True)
    coverage_condition = (
        "        # WHY: release PR は release-preflight の release-check が同じ strict coverage を実行する。\n"
        "        if: >-\n"
        "          steps.reuse.outputs.reuse != 'true' && matrix.os == 'ubuntu-24.04' &&\n"
        "          !startsWith(github.head_ref, 'release/v')\n"
        if skip_release_duplicate
        else "        if: matrix.os == 'ubuntu-24.04'\n"
    )
    (workflows / "test-and-build.yml").write_text(
        "name: CI\nsteps:\n"
        "      - name: Run coverage\n"
        f"{coverage_condition}"
        "        env:\n"
        '          KUC_COVERAGE_EPHEMERAL_CLEANUP: "1"\n'
        "        run: just coverage\n",
        encoding="utf-8",
    )
    (workflows / "release-preflight.yml").write_text(
        "name: release-preflight\n"
        "steps:\n"
        "      - name: Quality gate\n"
        "        # WHY: release PR は直後の release-check が同じ check を内包するため二重実行しない。\n"
        "        if: github.event_name == 'pull_request' && !startsWith(github.head_ref, 'release/v')\n"
        "        run: just check\n"
        "if: startsWith(github.head_ref, 'release/v')\n"
        'run: just VERSION="${{ steps.version.outputs.version }}" release-check\n',
        encoding="utf-8",
    )


def write_preset_tab_scroll_self_test_files(root: Path, include_hit_bounds: bool) -> None:
    visual = root / "crates/katana-ui-core-storybook/src/visual"
    visual.mkdir(parents=True, exist_ok=True)
    (visual / "preset_tab_scroll.rs").write_text(
        "pub(super) fn viewport_rect() {}\n"
        "pub(super) fn max_scroll_x_for_page() {}\n"
        "pub(super) fn ensure_index_visible() {}\n"
        "pub(super) fn hit_index_at() {}\n"
        "visible_index_range visual_rect_for_index\n",
        encoding="utf-8",
    )
    (visual / "preset_tab_label.rs").write_text(
        "pub(super) fn fit() {}\nTRUNCATION_MARKER\nmeasured_width_for_test\n",
        encoding="utf-8",
    )
    hit_bounds = (
        "fn preset_tab_hit_bounds_reject_gap_and_clipped_edges() {}\n"
        if include_hit_bounds
        else ""
    )
    (visual / "visual_preset_tab_scroll_tests.rs").write_text(
        "fn overflowing_preset_tabs_have_horizontal_scroll_range() {}\n"
        "fn rendered_preset_tabs_are_clipped_at_preview_right_edge() {}\n"
        "fn external_preset_selection_scrolls_current_tab_into_view() {}\n"
        "fn clicking_scrolled_preset_tab_uses_logical_tab_index() {}\n"
        f"{hit_bounds}",
        encoding="utf-8",
    )
    (visual / "visual_tests.rs").write_text(
        "fn every_required_page_preset_tab_labels_fit_clip_width() {}\n"
        "StoryRequirements::required_pages()\n"
        "measured_width_for_test\n",
        encoding="utf-8",
    )
