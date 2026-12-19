from guardrails.rust_source import read_module
from pathlib import Path
from .allowed_no_image_contexts import ALLOWED_NO_IMAGE_CONTEXTS
from .missing_tokens import path_label
from .root import CANONICAL_FILES, COMPLETION_EVIDENCE_TERMS, NO_IMAGE_POLICY_TERMS, ROOT


def viewer_consumer_event_contract_failures(root: Path = ROOT) -> list[str]:
    required_sources = (
        (
            root / "crates/katana-ui-core/src/render_model/host_action_types.rs",
            (
                "pub struct UiHostActionPlan",
                "pub action_id: String",
                "pub enabled: bool",
                "ui.link.open",
                "ui.disclosure.",
                "ui.image.highlight",
            ),
        ),
        (
            root / "crates/katana-ui-core/src/render_model/host_action_plan.rs",
            (
                "pub fn collect_from_tree",
                "push_context_menu_item_plans",
            ),
        ),
        (
            root / "crates/katana-ui-core/src/render_model/common.rs",
            ("pub host_actions: Vec<UiHostActionSpec>",),
        ),
        (
            root / "crates/katana-ui-core/src/render_model/mod.rs",
            ("UiHostActionPlan", "UiHostActionSpec"),
        ),
        (
            root / "crates/katana-ui-core/tests/host_action_plan_contract.rs",
            (
                "generic_host_action_plan_collects_action_ids_and_enabled_state",
                "app.toolbar.",
                "ui.surface.",
                "UI_IMAGE_HIGHLIGHT_ACTION_ID",
            ),
        ),
    )
    failures: list[str] = []
    for path, tokens in required_sources:
        if not path.exists():
            failures.append(f"{path_label(path, root)}: viewer consumer event contract file is missing")
            continue
        source = read_module(path)
        failures.extend(
            f"{path_label(path, root)}: viewer consumer event contract missing `{token}`"
            for token in tokens
            if token not in source
        )

    return failures


def preset_tab_scroll_contract_failures(root: Path = ROOT) -> list[str]:
    required_sources = (
        (
            root / "crates/katana-ui-core-storybook/src/visual/preset_tab_scroll.rs",
            (
                "pub(super) fn viewport_rect",
                "pub(super) fn max_scroll_x_for_page",
                "pub(super) fn ensure_index_visible",
                "pub(super) fn hit_index_at",
                "visible_index_range",
                "visual_rect_for_index",
            ),
        ),
        (
            root / "crates/katana-ui-core-storybook/src/visual/preset_tab_label.rs",
            (
                "pub(super) fn fit",
                "TRUNCATION_MARKER",
                "measured_width_for_test",
            ),
        ),
        (
            root / "crates/katana-ui-core-storybook/src/visual/visual_preset_tab_scroll_tests.rs",
            (
                "overflowing_preset_tabs_have_horizontal_scroll_range",
                "rendered_preset_tabs_are_clipped_at_preview_right_edge",
                "external_preset_selection_scrolls_current_tab_into_view",
                "clicking_scrolled_preset_tab_uses_logical_tab_index",
                "preset_tab_hit_bounds_reject_gap_and_clipped_edges",
            ),
        ),
        (
            root / "crates/katana-ui-core-storybook/src/visual/visual_tests.rs",
            (
                "every_required_page_preset_tab_labels_fit_clip_width",
                "StoryRequirements::required_pages()",
                "measured_width_for_test",
            ),
        ),
    )
    failures: list[str] = []
    for path, tokens in required_sources:
        if not path.exists():
            failures.append(f"{path_label(path, root)}: preset tab scroll contract file is missing")
            continue
        source = read_module(path)
        failures.extend(
            f"{path_label(path, root)}: preset tab scroll contract missing `{token}`"
            for token in tokens
            if token not in source
        )
    return failures


def line_has_policy_term(line: str) -> bool:
    lowered = line.lower()
    return any(term.lower() in lowered for term in NO_IMAGE_POLICY_TERMS)


def line_claims_completion_evidence(line: str) -> bool:
    lowered = line.lower()
    return any(term.lower() in lowered for term in COMPLETION_EVIDENCE_TERMS)


def line_is_allowed_history_or_rejection(line: str) -> bool:
    lowered = line.lower()
    if "ではなく" in line and line_has_policy_term(line.split("ではなく", maxsplit=1)[0]):
        return True
    return any(context.lower() in lowered for context in ALLOWED_NO_IMAGE_CONTEXTS)


def no_image_policy_failures(paths: tuple[Path, ...] = CANONICAL_FILES) -> list[str]:
    failures: list[str] = []
    for path in paths:
        source = read_module(path)
        for line_number, line in enumerate(source.splitlines(), start=1):
            if (
                line_has_policy_term(line)
                and line_claims_completion_evidence(line)
                and not line_is_allowed_history_or_rejection(line)
            ):
                failures.append(
                    f"{path.relative_to(ROOT)}:{line_number}: no-image policy rejects completion evidence: {line.strip()}"
                )
    return failures
