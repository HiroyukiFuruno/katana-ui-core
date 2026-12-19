import sys
from .manifest_self_checks import manifest_self_checks
from .policy_self_checks import policy_self_checks
from .workflow_self_checks import workflow_self_checks


def self_test() -> int:
    (
        allowed_failed,
        rejected_passed,
        role_allowed_failed,
        role_rejected_passed,
        image_gate_rejected_passed,
        legacy_trace_good_failed,
        legacy_trace_bad_passed,
        active_task_bad_passed,
        active_task_missing_passed,
    ) = policy_self_checks()
    (
        consumer_good_failed,
        consumer_bad_passed,
        consumer_dynamic_bad_passed,
        requirement_gate_good_failed,
        requirement_gate_bad_passed,
        justfile_fmt_good_failed,
        justfile_fmt_bad_passed,
        justfile_lint_good_failed,
        justfile_lint_bad_passed,
        justfile_test_good_failed,
        justfile_test_bad_passed,
        coverage_legacy_id_bad_passed,
        coverage_workflow_good_failed,
        coverage_workflow_bad_passed,
        justfile_storybook_good_failed,
        justfile_storybook_bad_passed,
        preset_tab_good_failed,
        preset_tab_bad_passed,
    ) = workflow_self_checks()
    (
        storybook_release_good_failed,
        storybook_release_bad_passed,
        storybook_missing_contract_passed,
    ) = manifest_self_checks()
    if (
        allowed_failed
        or rejected_passed
        or role_allowed_failed
        or role_rejected_passed
        or image_gate_rejected_passed
        or legacy_trace_good_failed
        or legacy_trace_bad_passed
        or active_task_bad_passed
        or active_task_missing_passed
        or consumer_good_failed
        or consumer_bad_passed
        or consumer_dynamic_bad_passed
        or requirement_gate_good_failed
        or requirement_gate_bad_passed
        or justfile_fmt_good_failed
        or justfile_fmt_bad_passed
        or justfile_lint_good_failed
        or justfile_lint_bad_passed
        or justfile_test_good_failed
        or justfile_test_bad_passed
        or coverage_legacy_id_bad_passed
        or coverage_workflow_good_failed
        or coverage_workflow_bad_passed
        or justfile_storybook_good_failed
        or justfile_storybook_bad_passed
        or preset_tab_good_failed
        or preset_tab_bad_passed
        or storybook_release_good_failed
        or storybook_release_bad_passed
        or storybook_missing_contract_passed
    ):
        print("KUC release readiness self-test failed", file=sys.stderr)
        for line in allowed_failed:
            print(f"- allowed line rejected: {line}", file=sys.stderr)
        for line in rejected_passed:
            print(f"- rejected line allowed: {line}", file=sys.stderr)
        for line in role_allowed_failed:
            print(f"- allowed Storybook role line rejected: {line}", file=sys.stderr)
        for line in role_rejected_passed:
            print(f"- rejected Storybook role line allowed: {line}", file=sys.stderr)
        if image_gate_rejected_passed:
            print("- rejected image gate line allowed", file=sys.stderr)
        if legacy_trace_good_failed:
            print("- valid legacy DoD trace rejected", file=sys.stderr)
        if legacy_trace_bad_passed:
            print("- invalid legacy DoD trace allowed", file=sys.stderr)
        if active_task_bad_passed:
            print("- active release-track incomplete task allowed", file=sys.stderr)
        if active_task_missing_passed:
            print("- active release-track missing tasks.md allowed", file=sys.stderr)
        if consumer_good_failed:
            print("- valid consumer app contract rejected", file=sys.stderr)
        if consumer_bad_passed:
            print("- missing consumer app workspace member allowed", file=sys.stderr)
        if consumer_dynamic_bad_passed:
            print("- missing consumer app dynamic action contract allowed", file=sys.stderr)
        if requirement_gate_good_failed:
            print("- valid Storybook requirement gate command rejected", file=sys.stderr)
        if requirement_gate_bad_passed:
            print("- dependency-wide Storybook requirement gate warning policy allowed", file=sys.stderr)
        if justfile_fmt_good_failed:
            print("- valid KUC-scoped Justfile fmt gate rejected", file=sys.stderr)
        if justfile_fmt_bad_passed:
            print("- dependency-wide Justfile fmt gate allowed", file=sys.stderr)
        if justfile_lint_good_failed:
            print("- valid KUC-scoped Justfile lint gate rejected", file=sys.stderr)
        if justfile_lint_bad_passed:
            print("- dependency-wide Justfile lint warning policy allowed", file=sys.stderr)
        if justfile_test_good_failed:
            print("- valid KUC-scoped Justfile test gate rejected", file=sys.stderr)
        if justfile_test_bad_passed:
            print("- dependency-wide Justfile test gate allowed", file=sys.stderr)
        if coverage_legacy_id_bad_passed:
            print("- volatile Docker image ID coverage wrapper allowed", file=sys.stderr)
        if coverage_workflow_good_failed:
            print("- valid release coverage workflow routing rejected", file=sys.stderr)
        if coverage_workflow_bad_passed:
            print("- duplicate release PR coverage workflow routing allowed", file=sys.stderr)
        if justfile_storybook_good_failed:
            print("- valid target-scoped Storybook Justfile commands rejected", file=sys.stderr)
        if justfile_storybook_bad_passed:
            print("- dependency-wide Storybook Justfile warning policy allowed", file=sys.stderr)
        if preset_tab_good_failed:
            print("- valid preset tab scroll contract rejected", file=sys.stderr)
        if preset_tab_bad_passed:
            print("- missing preset tab hit bounds contract allowed", file=sys.stderr)
        if storybook_release_good_failed:
            print("- valid Storybook release ledger/manifest rejected", file=sys.stderr)
        if storybook_release_bad_passed:
            print("- partial Storybook release ledger/manifest allowed", file=sys.stderr)
        if storybook_missing_contract_passed:
            print("- Storybook manifest without effective contract fields allowed", file=sys.stderr)
        return 1
    return 0
