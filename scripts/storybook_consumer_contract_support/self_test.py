from pathlib import Path
import re
import sys
import tempfile
from .context import ALLOWED_NEGATION_TOKENS, FORBIDDEN_READY_EVIDENCE_PATTERNS
from .leaf_and_legacy_examples import check_leaf_and_legacy_examples
from .legacy_recheck_source_failures import ready_evidence_failures
from .readiness_audit_source_failures import readiness_audit_source_failures
from .relative import parse_summary_counts, required_pages_from_source


def self_test() -> int:
    good_lines = (
        "Storybook の目視確認を完了根拠にしない。",
        "fallback を ready 判定に使わない。",
    )
    bad_lines = (
        "Storybook ready はスクリーンショットで確認する。",
        "fallback があっても完了判定にする。",
    )
    for line in good_lines:
        if any(
            re.search(pattern, line, flags=re.IGNORECASE)
            and not any(token in line for token in ALLOWED_NEGATION_TOKENS)
            for pattern in FORBIDDEN_READY_EVIDENCE_PATTERNS
        ):
            print("storybook consumer contract self-test failed", file=sys.stderr)
            return 1
    for line in bad_lines:
        if not any(re.search(pattern, line, flags=re.IGNORECASE) for pattern in FORBIDDEN_READY_EVIDENCE_PATTERNS):
            print("storybook consumer contract self-test failed", file=sys.stderr)
            return 1
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        fake = root / "fake.md"
        fake.write_text("Storybook ready は目視で確認する。\n", encoding="utf-8")
        local_failures = ready_evidence_failures((fake,))
        if not local_failures:
            print("storybook consumer contract self-test failed", file=sys.stderr)
            return 1
    required_fixture = 'const REQUIRED_PAGES: &[&str] = &["a", "b"];'
    try:
        parsed = required_pages_from_source(required_fixture)
    except ValueError:
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    if parsed != ("a", "b"):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    try:
        required_pages_from_source("const MIN_SINGLE_NODE: usize = 1;")
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    except ValueError:
        pass
    summary_fixture = "- ready: 1\n- partial: 2\n- not-ready: 3\n"
    counts = parse_summary_counts(summary_fixture)
    if counts.get("ready") != 1 or counts.get("partial") != 2 or counts.get("not-ready") != 3:
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    mismatch_fixture = "- ready: 1\n- partial: 2\n- not-ready: 2\n"
    mismatch_counts = parse_summary_counts(mismatch_fixture)
    if mismatch_counts.get("not-ready") == 3:
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    required_fixture_pages = (
        "checkbox",
        "radio",
        "select-box",
        "combo-box",
        "search-box",
        "selection-list",
    )
    fixture_template = """# Storybook Consumer Contract Readiness Audit
対象: `crates/katana-ui-core-storybook/src/requirements.rs` の required {required_count} pages

## 集計
- ready: {ready}
- partial: {partial}
- not-ready: {not_ready}

## Page 別分類
| page | status | evidence | missing |
| --- | --- | --- | --- |
| checkbox | ready | callback log/state/action/event/hit target: `a.rs` | - |
| radio | ready | callback log/state/action/event/hit target: `a.rs` | - |
| select-box | ready | callback log/state/action/event/hit target: `a.rs` | - |
| combo-box | ready | callback log/state/action/event/hit target: `a.rs` | - |
| search-box | ready | callback log/state/action/event/hit target: `a.rs` | - |
| selection-list | ready | callback log/state/action/event/hit target: `a.rs` | - |
"""
    ok_source = fixture_template.format(required_count=6, ready=6, partial=0, not_ready=0)
    if readiness_audit_source_failures(ok_source, required_fixture_pages):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    summary_mismatch_source = fixture_template.format(
        required_count=6, ready=5, partial=1, not_ready=0
    )
    summary_mismatch = readiness_audit_source_failures(
        summary_mismatch_source, required_fixture_pages
    )
    if not any("summary mismatch `ready`" in failure for failure in summary_mismatch):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    required_count_mismatch_source = fixture_template.format(
        required_count=7, ready=6, partial=0, not_ready=0
    )
    required_count_mismatch = readiness_audit_source_failures(
        required_count_mismatch_source, required_fixture_pages
    )
    if not any("required count mismatch" in failure for failure in required_count_mismatch):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1

    row_count_mismatch_source = """# Storybook Consumer Contract Readiness Audit
対象: `crates/katana-ui-core-storybook/src/requirements.rs` の required 6 pages

## 集計
- ready: 6
- partial: 0
- not-ready: 0

## Page 別分類
| page | status | evidence | missing |
| --- | --- | --- | --- |
| checkbox | ready | callback log/state/action/event/hit target: `a.rs` | - |
| radio | ready | callback log/state/action/event/hit target: `a.rs` | - |
| select-box | ready | callback log/state/action/event/hit target: `a.rs` | - |
| combo-box | ready | callback log/state/action/event/hit target: `a.rs` | - |
| search-box | ready | callback log/state/action/event/hit target: `a.rs` | - |
"""
    row_count_mismatch = readiness_audit_source_failures(
        row_count_mismatch_source, required_fixture_pages
    )
    if not any("table row count mismatch" in failure for failure in row_count_mismatch):
        print("storybook consumer contract self-test failed", file=sys.stderr)
        return 1
    return check_leaf_and_legacy_examples()
