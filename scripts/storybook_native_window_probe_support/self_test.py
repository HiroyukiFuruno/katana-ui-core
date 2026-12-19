from __future__ import annotations
from .matrix_result_summary import matrix_result_summary
from .parse_args import parse_args
from .run_probe import run_probe
from .trace_matches import result_summary
from .window_names import screen_point


def self_test() -> int:
    bounds = (10, 20, 1400, 952)
    row = {"height": 920}
    if screen_point(bounds, row, 5, 7) != (15, 59):
        print("screen_point failed")
        return 1
    rows = [
        {"frame": 1, "action_count": 0, "last_action": "none", "last_event": "none"},
        {
            "frame": 2,
            "action_count": 1,
            "last_action": "toggle_change",
            "last_event": "toggle_changed",
        },
    ]
    summary = result_summary("toggle", rows)
    if not summary["ok"] or summary["reason"] != "state_changed":
        print("result_summary failed")
        return 1
    text_summary = result_summary(
        "text",
        [
            {
                "frame": 1,
                "action_count": 1,
                "last_action": "select_text",
                "last_event": "text_selection_changed",
                "state_label": "selection=active",
                "text_selection_active": True,
            }
        ],
    )
    if not text_summary["ok"] or text_summary["reason"] != "trace_contract_matched":
        print("trace contract positive failed")
        return 1
    bad_text_summary = result_summary(
        "text",
        [
            {
                "frame": 1,
                "action_count": 1,
                "last_action": "style_apply",
                "last_event": "text_style_changed",
                "state_label": "role=heading",
            }
        ],
    )
    if bad_text_summary["ok"] or "missing trace contract" not in bad_text_summary["reason"]:
        print("trace contract negative failed")
        return 1
    copy_summary = matrix_result_summary(
        "text",
        "text_keyboard_copy",
        [
            {
                "frame": 1,
                "action_count": 2,
                "last_action": "copy_selection",
                "last_event": "clipboard_copy",
                "state_label": "clipboard=selected_text",
                "clipboard_text_len": 4,
            }
        ],
    )
    if not copy_summary["ok"]:
        print("matrix min contract failed")
        return 1
    paste_summary = matrix_result_summary(
        "text",
        "text_keyboard_paste",
        [{"frame": 1, "action_count": 0, "last_action": "none", "last_event": "none"}],
    )
    if not paste_summary["ok"]:
        print("matrix no-state contract failed")
        return 1
    return 0


def main() -> int:
    args = parse_args()
    if args.self_test:
        return self_test()
    return run_probe(args)
