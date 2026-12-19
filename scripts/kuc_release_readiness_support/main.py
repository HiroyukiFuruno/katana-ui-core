import sys
from .consumer_app_failures import (
    adapter_consumer_app_failures,
    consumer_app_failures,
    storybook_requirement_gate_command_failures,
)
from .justfile_fmt_scope_failures import justfile_fmt_scope_failures, justfile_lint_scope_failures
from .justfile_test_scope_failures import (
    coverage_workflow_routing_failures,
    justfile_storybook_command_scope_failures,
    justfile_test_scope_failures,
)
from .line_rejects_forbidden_role import (
    image_gate_failures,
    legacy_dod_trace_failures,
    storybook_role_failures,
    traceability_failures,
)
from .root import REPOSITORY_POLICY_FILES
from .self_test import self_test
from .storybook_release_gate_failures import (
    dod_failures,
    release_track_task_failures,
    storybook_release_gate_failures,
)
from .viewer_consumer_event_contract_failures import (
    no_image_policy_failures,
    preset_tab_scroll_contract_failures,
    viewer_consumer_event_contract_failures,
)


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    failures = release_track_task_failures()
    failures.extend(dod_failures())
    failures.extend(no_image_policy_failures(REPOSITORY_POLICY_FILES))
    failures.extend(storybook_role_failures())
    failures.extend(image_gate_failures())
    failures.extend(consumer_app_failures())
    failures.extend(adapter_consumer_app_failures())
    failures.extend(storybook_requirement_gate_command_failures())
    failures.extend(justfile_fmt_scope_failures())
    failures.extend(justfile_lint_scope_failures())
    failures.extend(justfile_test_scope_failures())
    failures.extend(coverage_workflow_routing_failures())
    failures.extend(justfile_storybook_command_scope_failures())
    failures.extend(viewer_consumer_event_contract_failures())
    failures.extend(preset_tab_scroll_contract_failures())
    failures.extend(storybook_release_gate_failures())
    failures.extend(traceability_failures())
    failures.extend(legacy_dod_trace_failures())
    if failures:
        print("KUC v0.1.0 release readiness failed", file=sys.stderr)
        for failure in failures:
            print(f"- {failure}", file=sys.stderr)
        return 1
    return 0
