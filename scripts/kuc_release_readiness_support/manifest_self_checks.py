import json
from .storybook_manifest_required_arrays import STORYBOOK_MANIFEST_OPERATION_KINDS
from .storybook_release_gate_failures import storybook_release_gate_failures


def manifest_self_checks():
    storybook_good_manifest = json.dumps(
        {
            "operation_kinds": list(STORYBOOK_MANIFEST_OPERATION_KINDS),
            "defaults_by_engine": {
                "clickable": {
                    "public_props_options": ["source:storybook options"],
                    "state": ["clickable_state"],
                    "action": ["clickable_action"],
                    "event": ["clickable_event"],
                    "callback": ["clickable_callback"],
                    "required_operations": ["pointer", "keyboard"],
                    "evidence": ["contract evidence"],
                    "tests": {
                        "window_interaction": ["shared:window_interaction"],
                        "visual_interaction": ["shared:visual_interaction"],
                        "guard": ["shared:guard"],
                    },
                }
            },
            "ui": [
                {
                    "page": f"page-{index:02}",
                    "engine": "clickable",
                    "audit_status": "verified",
                    "gaps": [],
                }
                for index in range(1, 78)
            ]
        },
        ensure_ascii=False,
    )
    storybook_good_ledger = "\n".join(
        [
            "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |",
            "| ---: | --- | --- | --- | --- | --- |",
            *(
                f"| {index:02} | page-{index:02} | done | expected | design | 実証済み |"
                for index in range(1, 78)
            ),
        ]
    )
    storybook_bad_manifest = json.dumps(
        {
            "operation_kinds": list(STORYBOOK_MANIFEST_OPERATION_KINDS),
            "ui": [
                {
                    "page": "text" if index == 1 else f"page-{index:02}",
                    "engine": "clickable",
                    "audit_status": "partial" if index == 1 else "verified",
                    "gaps": [
                        "manual_acceptance_pending: Storybook user confirmation is required"
                    ]
                    if index == 1
                    else [],
                }
                for index in range(1, 78)
            ]
        },
        ensure_ascii=False,
    )
    storybook_bad_ledger = storybook_good_ledger.replace(
        "| 01 | page-01 | done | expected | design | 実証済み |",
        "| 01 | text | pending | expected | design | manual_acceptance_pending |",
    )
    storybook_missing_contract_manifest = json.dumps(
        {
            "operation_kinds": list(STORYBOOK_MANIFEST_OPERATION_KINDS),
            "ui": [
                {
                    "page": f"page-{index:02}",
                    "engine": "clickable",
                    "audit_status": "verified",
                    "gaps": [],
                }
                for index in range(1, 78)
            ],
        },
        ensure_ascii=False,
    )
    storybook_release_good_failed = bool(
        storybook_release_gate_failures(
            manifest_source=storybook_good_manifest,
            ledger_source=storybook_good_ledger,
        )
    )
    storybook_release_bad_passed = not any(
        "manual_acceptance_pending" in line or "audit_status" in line
        for line in storybook_release_gate_failures(
            manifest_source=storybook_bad_manifest,
            ledger_source=storybook_bad_ledger,
        )
    )
    storybook_missing_contract_passed = not any(
        "must have effective `public_props_options`" in line
        or "must have effective `tests`" in line
        for line in storybook_release_gate_failures(
            manifest_source=storybook_missing_contract_manifest,
            ledger_source=storybook_good_ledger,
        )
    )
    return (
        storybook_release_good_failed,
        storybook_release_bad_passed,
        storybook_missing_contract_passed,
    )
