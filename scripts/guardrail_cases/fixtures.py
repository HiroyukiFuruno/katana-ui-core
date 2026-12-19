#!/usr/bin/env python3
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from kuc_guardrails import KucGuardrails
from kuc_workspace_tab_guardrails import WorkspaceTabGuardrails
from storybook_ui_harness_interaction_assertions import StorybookUiInteractionHarness


POSIX_APT_FIXTURE = unittest.skipUnless(
    os.name == "posix",
    "apt installer fixture requires a POSIX shell and executable permissions",
)


def write_text(path: Path, source: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(source, encoding="utf-8")


def workflow_step(source: str, name: str) -> str:
    marker = f"      - name: {name}"
    start = source.index(marker)
    end = source.find("\n      - name:", start + len(marker))
    return source[start:].strip("\n") if end < 0 else source[start:end].strip("\n")


def write_repo_policy(root: Path, spec_extra: str = "") -> None:
    baseline = "KUC repo `scripts/` `kal` 側\n"
    spec = (
        "KUC-specific guards MUST live in this repository\n"
        "Storybook is an interactive feedback surface\n"
        f"{spec_extra}"
    )
    paths = (
        "docs/architecture/ui-separation/owned-ui-task-map.md",
        "openspec/changes/establish-kuc-atoms-molecules-catalog/quality-gates-contract.md",
    )
    for path in paths:
        write_text(root / path, baseline)
    write_text(
        root
        / "openspec/changes/establish-kuc-atoms-molecules-catalog/specs/kuc-quality-gates/spec.md",
        spec,
    )


def write_generic_ui_contract(root: Path) -> None:
    source = (
        "汎用 Rust app\n"
        "KUC 本体は Katana を知ってはならない\n"
        "Katana は参照実装\n"
        "外部から渡される `svg_source`\n"
        "framework 固有依存を排除\n"
    )
    write_text(
        root / "openspec/changes/establish-kuc-atoms-molecules-catalog/quality-gates-contract.md",
        source,
    )
    write_text(
        root / "crates/katana-ui-core/tests/generic_rust_app_contract.rs",
        "fn generic_rust_app_can_compose_shell_from_public_kuc_api() {}\n"
        "fn generic_app_inputs_keep_internal_state_per_instance() {}\n"
        "fn generic_app_readonly_input_rejects_write_actions() {}\n"
        "fn generic_app_readonly_input_allows_selection_without_write_mutation() {}\n"
        "fn generic_app_readonly_text_area_allows_selection_and_submit_without_write_mutation() {}\n"
        "fn generic_app_tabs_support_add_close_move_group_and_pin_contracts() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core/tests/generic_rust_app_layout_contract.rs",
        "fn generic_app_can_build_resizable_scrollable_layout_from_public_kuc_api() {}\n"
        "fn generic_app_scroll_area_uses_typed_public_action_and_state() {}\n"
        "fn generic_app_split_pane_uses_typed_public_action_and_state() {}\n"
        "fn generic_app_facade_exposes_theme_state_and_render_context() {}\n",
    )
    write_text(
        root / "crates/katana-ui-core/tests/generic_rust_app_action_contract.rs",
        "fn generic_app_input_icon_button_invokes_callback_without_mutating_text() {}\n"
        "fn generic_app_disabled_input_blocks_icon_button_callback() {}\n"
        "fn generic_adapter_dispatch_targets_stable_state_id_after_redraw() {}\n"
        "fn generic_adapter_dispatches_closeable_tab_typed_actions() {}\n"
        "fn generic_adapter_dispatches_closeable_tab_context_bulk_actions() {}\n"
        "fn generic_adapter_dispatches_closeable_tab_add_and_group_actions() {}\n"
        "fn generic_adapter_dispatches_closeable_tab_typed_event_log() {}\n"
        "fn generic_adapter_dispatches_closeable_tab_visual_index_selection() {}\n"
        "fn generic_app_tabs_support_bulk_context_actions_from_public_api() {}\n"
        "fn generic_app_tabs_context_commands_map_to_typed_actions() {}\n"
        "CloseableTabContextMenu::menu\n"
        "CloseableTabContextCommand::from_id\n"
        "CloseableTabGroupContextCommand::from_id\n"
        "to_group_action\n"
        "ContextMenuItem::action\n"
        "fn generic_app_tabs_emit_typed_events_for_pin_and_group_changes() {}\n",
    )
    write_text(
        root / "examples/kuc-consumer-app/src/lib.rs",
        "quick_search: SearchBox\n"
        "workspace_select: SelectBox\n"
        "symbol_combo: ComboBox\n",
    )
    write_text(
        root / "examples/kuc-consumer-app/src/fixtures.rs",
        "SearchBox::new\n"
        "SelectBox::new\n"
        "ComboBox::new\n"
        ".submit_on_enter(true)\n"
        ".free_input(true)\n",
    )
    write_text(
        root / "examples/kuc-consumer-app/src/actions.rs",
        "fn set_quick_search() { UiAction::search_submitted; }\n"
        "fn select_workspace() { UiAction::select_box_selected; }\n"
        "fn select_symbol() {}\n",
    )
    write_text(
        root / "examples/kuc-consumer-app/src/queries.rs",
        "fn quick_search_query() {}\n"
        "fn workspace_value() {}\n"
        "fn symbol_value() {}\n",
    )
    write_text(
        root / "examples/kuc-consumer-app/src/tests.rs",
        "UiNodeKind::SearchBox\n"
        "UiNodeKind::SelectBox\n"
        "UiNodeKind::ComboBox\n"
        "quick_search_log[0].action\n"
        "workspace_value\n"
        "symbol_value\n",
    )


def write_storybook_live_component_contract(root: Path) -> None:
    source = (
        "Storybook は絵ではない\n"
        "KUC の実部品\n"
        "props / state / event / action / callback\n"
        "replay surface\n"
    )
    write_text(
        root
        / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-catalog-contract.md",
        source,
    )
