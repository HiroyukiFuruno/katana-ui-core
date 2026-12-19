from __future__ import annotations
from pathlib import Path


MANIFEST_PATH = Path("docs/storybook-77ui-interaction-manifest.json")
OPERATION_KINDS = {
    "pointer",
    "keyboard",
    "scroll",
    "drag",
    "context_menu",
    "focus",
    "hover",
    "resize",
    "timed_tick",
}
AUDIT_STATUSES = {"failed", "partial", "unverified", "verified"}
SURROGATE_FLAGS = (
    "uses_storybook_only_state",
    "uses_inspector_only_change",
    "uses_preset_label_only_change",
    "bypasses_core_public_api",
)
TEST_REFERENCE_KEYS = ("window_interaction", "visual_interaction", "guard")
PAGE_EVIDENCE_REQUIREMENTS = {
    "text": (
        "interactive_page_text_does_not_start_display_text_selection",
        "live_audit_covers_text_selection_and_copy_for_text_page_only",
    ),
    "progress-bar": (
        "progress_bar_timed_tick_advances_via_core_progress_action",
        "progress_bar_timed_tick_cycles_after_reaching_maximum",
        "progress_bar_live_audit_reports_timed_tick_progress_contract",
        "progress_bar_live_audit_reports_timed_cycle_after_maximum",
        "progress_bar_live_audit_reports_indeterminate_segment_motion",
        "progress_bar_indeterminate_segment_moves_on_runtime_tick",
        "progress_bar_dedicated_render_uses_core_progress_bar_public_api",
        "progress_bar_window_runtime_tick_repaints_meter_body",
        "progress_bar_window_runtime_tick_cycles_after_maximum",
    ),
    "tree-view": (
        "navigation_scroll_retained_when_selecting_tree_view_after_deep_scroll",
    ),
}
