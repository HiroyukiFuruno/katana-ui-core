from pathlib import Path
import tempfile
from .allowed_no_image_contexts import FORBIDDEN_IMAGE_GATE_TERMS, FORBIDDEN_STORYBOOK_ROLE_TERMS
from .line_rejects_forbidden_role import legacy_dod_trace_failures, line_rejects_forbidden_role
from .storybook_release_gate_failures import release_track_task_failures
from .traceability_requirements import LEGACY_DOD_TRACE
from .viewer_consumer_event_contract_failures import (
    line_claims_completion_evidence,
    line_has_policy_term,
    line_is_allowed_history_or_rejection,
)


def policy_self_checks():
    allowed = (
        "旧基準では visual regression を使っていたが、現行基準では禁止する。",
        "screenshot storage MUST NOT be used as completion evidence.",
    )
    rejected = (
        "The quality gate MUST include visual regression as proof.",
        "画像回帰を完了根拠にする。",
    )
    role_allowed = (
        "Storybook は確認環境ではなく、フィードバック用の実画面である。",
        "ユーザー検証を完了根拠にする表現を拒否する。",
    )
    role_rejected = (
        "Storybook は操作確認と目視確認の場である。",
        "Storybook は部品カタログです。",
    )
    image_gate_rejected = "storybook-regression: storybook-visual-snapshot"
    legacy_trace_dod_source = "".join(f"| {legacy_id} | UI |\n" for legacy_id in LEGACY_DOD_TRACE)
    legacy_trace_contract_source = "".join(
        f'("{contract_token}", &["page"]),\n'
        for contract_token, _ in LEGACY_DOD_TRACE.values()
    )
    legacy_trace_gate_source = " ".join(gate_marker for _, gate_marker in LEGACY_DOD_TRACE.values())
    legacy_trace_good = legacy_dod_trace_failures(
        dod_source=legacy_trace_dod_source,
        contract_source=legacy_trace_contract_source,
        gate_source=legacy_trace_gate_source,
    )
    legacy_trace_bad = legacy_dod_trace_failures(
        dod_source=legacy_trace_dod_source.replace("| 02 | UI |\n", ""),
        contract_source=legacy_trace_contract_source.replace('("02-text", &["page"]),\n', ""),
        gate_source=legacy_trace_gate_source.replace(" legacy-02-text", ""),
    )
    with tempfile.TemporaryDirectory() as tmp:
        active_root = Path(tmp)
        active_task = active_root / "openspec/changes/01-add-context-menu/tasks.md"
        active_task.parent.mkdir(parents=True)
        active_task.write_text("- [ ] 1. 未完了 task\n", encoding="utf-8")
        storybook_task = active_root / "openspec/changes/storybook-page-text/tasks.md"
        storybook_task.parent.mkdir(parents=True)
        storybook_task.write_text("- [ ] 1. Storybook 未完了 task\n", encoding="utf-8")
        feedback_task = active_root / "openspec/changes/02-add-drag-drop-primitive/tasks.md"
        feedback_task.parent.mkdir(parents=True)
        feedback_task.write_text("- [/] 1. 対応完了 feedback\n", encoding="utf-8")
        archived_task = active_root / "openspec/changes/archive/01-old/tasks.md"
        archived_task.parent.mkdir(parents=True)
        archived_task.write_text("- [ ] 1. archive task\n", encoding="utf-8")
        active_task_bad = release_track_task_failures(active_root)
    with tempfile.TemporaryDirectory() as tmp:
        missing_root = Path(tmp)
        (missing_root / "openspec/changes/02-add-drag-drop-primitive").mkdir(parents=True)
        active_task_missing = release_track_task_failures(missing_root)
    allowed_failed = [
        line
        for line in allowed
        if line_has_policy_term(line)
        and line_claims_completion_evidence(line)
        and not line_is_allowed_history_or_rejection(line)
    ]
    rejected_passed = [
        line
        for line in rejected
        if not (
            line_has_policy_term(line)
            and line_claims_completion_evidence(line)
            and not line_is_allowed_history_or_rejection(line)
        )
    ]
    role_allowed_failed = [
        line
        for line in role_allowed
        if any(term in line for term in FORBIDDEN_STORYBOOK_ROLE_TERMS) and not line_rejects_forbidden_role(line)
    ]
    role_rejected_passed = [
        line
        for line in role_rejected
        if not (any(term in line for term in FORBIDDEN_STORYBOOK_ROLE_TERMS) and not line_rejects_forbidden_role(line))
    ]
    image_gate_rejected_passed = not any(term in image_gate_rejected for term in FORBIDDEN_IMAGE_GATE_TERMS)
    legacy_trace_good_failed = bool(legacy_trace_good)
    legacy_trace_bad_passed = not any("02" in line for line in legacy_trace_bad)
    active_task_bad_passed = (
        len(active_task_bad) != 2
        or "archive" in active_task_bad[0]
        or not any("storybook-page-text" in line for line in active_task_bad)
        or any("02-add-drag-drop-primitive" in line for line in active_task_bad)
    )
    active_task_missing_passed = not any("tasks.md is missing" in line for line in active_task_missing)
    return (
        allowed_failed,
        rejected_passed,
        role_allowed_failed,
        role_rejected_passed,
        image_gate_rejected_passed,
        legacy_trace_good_failed,
        legacy_trace_bad_passed,
        active_task_bad_passed,
        active_task_missing_passed,
    )
