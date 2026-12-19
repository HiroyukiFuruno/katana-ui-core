from __future__ import annotations
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "docs/storybook-77ui-interaction-manifest.json"
AUDIT_JSON = ROOT / "target/storybook-live-interaction-audit.json"
DEFAULT_BINARY = ROOT / "target/release/katana-ui-core-storybook"
KNOWN_EVIDENCE = {
    "checkbox": [
        "checkbox_pointer_checks_both_rows",
        "checkbox_control_toggle_reset",
        "checkbox_disabled_pointer_block",
    ],
    "toggle": [
        "preview_click",
        "toggle_keyboard_toggle",
        "preview_hover",
    ],
    "progress-bar": [
        "progress_timed_tick",
        "progress_timed_cycle",
        "progress_indeterminate_segment_motion",
    ],
    "tooltip": [
        "tooltip_hover_idempotent",
        "tooltip_anchor_hover_open",
        "tooltip_hover_leave_close",
    ],
    "modal": [
        "modal_keyboard_escape",
        "modal_focus_trap",
    ],
    "tree-view": [
        "tree_scroll_retained",
        "tree_keyboard_select",
    ],
    "text": [
        "text_drag_selection",
        "text_keyboard_copy",
        "text_keyboard_paste",
        "text_zero_distance_drag_no_selection",
    ],
}
