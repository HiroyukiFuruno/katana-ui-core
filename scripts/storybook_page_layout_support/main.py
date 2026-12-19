from guardrails.rust_source import read_module
from pathlib import Path
import sys
import tomllib
from .context import DOC_FILES, STORYBOOK_FILES, TEXT_SURFACE_STORYBOOK_MANIFEST
from .legacy_state_isolation_failures import legacy_state_isolation_failures


def main() -> int:
    source = "\n".join(read_module(path) for path in STORYBOOK_FILES)
    docs = "\n".join(read_module(path) for path in DOC_FILES)
    manifest = tomllib.loads(TEXT_SURFACE_STORYBOOK_MANIFEST.read_text(encoding="utf-8"))
    core_dependency = manifest.get("dependencies", {}).get("katana-ui-core")
    required = (
        "StorybookPanel::verify_theme_variants",
        "ThemeSnapshot::light()",
        "ThemeSnapshot::dark()",
        "StorybookStyleSheet",
        "styled_story_roots",
        "StorybookVisual",
        "--open-modal-window",
        "--runtime-regression",
        "modal_window_opened={}",
        "state_reflected={}",
        "overlay_rendered={}",
        "modal_plan_same_display",
        "render_summary()",
        "katana-ui-core-storybook:",
    )
    current_panel_tokens = (
        "PanelRegion::Navigation",
        "PanelRegion::Preview",
        "PanelRegion::Details",
        "navigation_panel",
        "preview_panel",
        "details_panel",
    )
    source_evidence_tokens = (
        "StorybookPanelInteractionReport",
        "CallbackLogReport",
        "selector_operations",
        "overlay_dismissals",
        "color_picker_updates",
        "theme_control",
        "modal_required",
        "theme_difference_pixels",
        "operation_difference_pixels",
        "required_ui_fallbacks",
        "PRESET_ACTIVE_BOTTOM_BORDER_HEIGHT",
        "KATANA_TAB_BORDER_WIDTH",
        "TreeExpansionState",
        "scrollbar_visible",
        "selected_detail_rect",
        "main_window_options",
        "ScaleMode::AspectRatioStretch",
        "operation_preset_changes_tab_and_canvas_pixels",
        "click_mapping_can_select_visible_story_and_change_rendered_scene",
        "clicking_preview_button_emits_action_event_and_changes_rendering",
        "clicking_button_setting_updates_props_and_rendering",
        "button_action_hit_rect",
        "component_action_hit_rect",
        "button_setting_hit_rect",
        "screen controls: active",
        "StorybookInteractionSpec",
        "clicking_selected_preview_emits_component_event_for_non_button_pages",
        "clicking_settings_row_mutates_selected_component_options",
        "storybook_panels_have_independent_vertical_scroll_contract",
        "assert_independent_scroll_states",
        "assert_panel_scroll",
        "vertical_scrollbar_visible",
        "content_height > scroll.viewport_height",
        "PanelScrollOffsets",
        "apply_scroll_delta_at",
        "scroll_delta_updates_only_the_panel_under_pointer",
        "panel_scrollbar_thumbs_move_only_for_scrolled_panel",
        "props_with_option",
        "resolved_after_value",
        "settings_state_uses_actual_option_after_value",
        "legacy_01_24_clicks_emit_expected_action_event_state_and_repaint_body",
        "legacy_01_24_settings_mutate_option_and_repaint_body",
        "legacy_01_24_catalog_model_contains_expected_core_node_kind",
        "PanelRegionLayout",
        "panel_scrollbar_tracks_stay_inside_own_panel_frames",
        "panel_content_viewports_reserve_scrollbar_gutters",
        "non_overflowing_preview_has_no_scroll_offset",
        "rendered_panel_content_does_not_paint_reserved_scrollbar_gutter",
        "get_unscaled_mouse_pos",
    )
    evidence_tokens = (
        "storybook-panel-interaction-report.json",
        "callback log",
        "required_ui_fallbacks=0",
        "generic `node` fallback",
    )
    missing = [token for token in required if token not in source]
    missing.extend(token for token in current_panel_tokens if token not in source)
    missing.extend(token for token in source_evidence_tokens if token not in source)
    missing.extend(legacy_state_isolation_failures(Path(".")))
    missing.extend(token for token in evidence_tokens if token not in docs)
    if not (
        isinstance(core_dependency, dict)
        and core_dependency.get("workspace") is True
        and isinstance(core_dependency.get("features"), list)
        and "storybook-artifacts" in core_dependency.get("features", [])
    ):
        missing.append(
            "katana-ui-core dependency must use workspace = true "
            "and enable the storybook-artifacts feature"
        )
    forbidden = (
        "framework-native runtime",
        "katana_ui_core_adapter",
        "adapter",
        "adapter::",
        "Application::new()",
        "All components",
        "draw_preview_stories",
        "PREVIEW_VISIBLE_STORIES",
    )
    leaked = []
    for path in STORYBOOK_FILES:
        if path == TEXT_SURFACE_STORYBOOK_MANIFEST:
            continue
        candidate = read_module(path)
        for token in forbidden:
            if token in candidate:
                leaked.append(f"{path}:{token}")
    if missing:
        print("storybook core-only layout lint failed", file=sys.stderr)
        for token in missing:
            print(f"- missing token: {token}", file=sys.stderr)
        return 1
    if leaked:
        print("storybook must not render through Adapter", file=sys.stderr)
        for token in leaked:
            print(f"- forbidden token: {token}", file=sys.stderr)
        return 1
    mouse_position_leaks = []
    for path in (
        Path("crates/katana-ui-core-storybook/src/visual/window.rs"),
        Path("crates/katana-ui-core-storybook/src/visual/window_interaction.rs"),
    ):
        candidate = read_module(path)
        if ".get_mouse_pos(" in candidate:
            mouse_position_leaks.append(str(path))
    if mouse_position_leaks:
        print("storybook mouse hit testing must use unscaled coordinates", file=sys.stderr)
        for path in mouse_position_leaks:
            print(f"- scaled mouse coordinate remains: {path}", file=sys.stderr)
        return 1
    legacy_setting_sources = (
        Path("crates/katana-ui-core-storybook/src/catalog/panel_interaction/legacy_detail.rs"),
        Path("crates/katana-ui-core-storybook/src/catalog/panel_interaction/legacy_dod.rs"),
        Path("crates/katana-ui-core-storybook/src/catalog/panel_interaction/legacy_dod_options.rs"),
    )
    synthetic_settings = [
        str(path)
        for path in legacy_setting_sources
        if '"-settings"' in read_module(path)
    ]
    if synthetic_settings:
        print("storybook settings mutation must update typed props", file=sys.stderr)
        for path in synthetic_settings:
            print(f"- synthetic settings suffix remains: {path}", file=sys.stderr)
        return 1
    return 0
