from pathlib import Path
import tempfile
from .consumer_app_failures import consumer_app_failures, storybook_requirement_gate_command_failures
from .consumer_app_self_test_files import (
    write_consumer_app_self_test_files,
    write_justfile_fmt_scope_self_test_file,
    write_justfile_lint_scope_self_test_file,
    write_storybook_requirement_gate_self_test_files,
)
from .justfile_fmt_scope_failures import justfile_fmt_scope_failures, justfile_lint_scope_failures
from .justfile_storybook_command_self_test_file import (
    write_coverage_workflow_routing_self_test_files,
    write_justfile_storybook_command_self_test_file,
    write_preset_tab_scroll_self_test_files,
)
from .justfile_test_scope_failures import (
    coverage_workflow_routing_failures,
    justfile_storybook_command_scope_failures,
    justfile_test_scope_failures,
)
from .justfile_test_scope_self_test_file import write_justfile_test_scope_self_test_file
from .viewer_consumer_event_contract_failures import preset_tab_scroll_contract_failures


def workflow_self_checks():
    with tempfile.TemporaryDirectory() as tmp:
        consumer_root = Path(tmp)
        write_consumer_app_self_test_files(consumer_root, include_member=True)
        consumer_good_failed = bool(consumer_app_failures(consumer_root))
    with tempfile.TemporaryDirectory() as tmp:
        consumer_root = Path(tmp)
        write_consumer_app_self_test_files(consumer_root, include_member=False)
        consumer_bad_passed = not any(
            "workspace member missing" in line for line in consumer_app_failures(consumer_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        consumer_root = Path(tmp)
        write_consumer_app_self_test_files(
            consumer_root,
            include_member=True,
            include_dynamic_actions=False,
        )
        consumer_dynamic_bad_passed = not any(
            "UiAction::invoke_callback" in line for line in consumer_app_failures(consumer_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        gate_root = Path(tmp)
        write_storybook_requirement_gate_self_test_files(gate_root, use_target_rustc=True)
        requirement_gate_good_failed = bool(
            storybook_requirement_gate_command_failures(gate_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        gate_root = Path(tmp)
        write_storybook_requirement_gate_self_test_files(gate_root, use_target_rustc=False)
        requirement_gate_bad_passed = not any(
            "must not apply KUC warning policy to path dependencies" in line
            for line in storybook_requirement_gate_command_failures(gate_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        fmt_root = Path(tmp)
        write_justfile_fmt_scope_self_test_file(fmt_root, use_scoped_packages=True)
        justfile_fmt_good_failed = bool(justfile_fmt_scope_failures(fmt_root))
    with tempfile.TemporaryDirectory() as tmp:
        fmt_root = Path(tmp)
        write_justfile_fmt_scope_self_test_file(fmt_root, use_scoped_packages=False)
        justfile_fmt_bad_passed = not any(
            "must not format path dependencies" in line
            for line in justfile_fmt_scope_failures(fmt_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        lint_root = Path(tmp)
        write_justfile_lint_scope_self_test_file(lint_root, use_scoped_packages=True)
        justfile_lint_good_failed = bool(justfile_lint_scope_failures(lint_root))
    with tempfile.TemporaryDirectory() as tmp:
        lint_root = Path(tmp)
        write_justfile_lint_scope_self_test_file(lint_root, use_scoped_packages=False)
        justfile_lint_bad_passed = not any(
            "must not deny warnings for path dependencies" in line
            for line in justfile_lint_scope_failures(lint_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        test_root = Path(tmp)
        write_justfile_test_scope_self_test_file(test_root, use_scoped_packages=True)
        justfile_test_good_failed = bool(justfile_test_scope_failures(test_root))
    with tempfile.TemporaryDirectory() as tmp:
        test_root = Path(tmp)
        write_justfile_test_scope_self_test_file(test_root, use_scoped_packages=False)
        justfile_test_bad_passed = not any(
            "must not execute path dependency tests" in line
            for line in justfile_test_scope_failures(test_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        test_root = Path(tmp)
        write_justfile_test_scope_self_test_file(
            test_root,
            use_scoped_packages=True,
            use_legacy_image_id=True,
        )
        coverage_legacy_id_bad_passed = not any(
            "must not use volatile Docker image ID" in line
            for line in justfile_test_scope_failures(test_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        workflow_root = Path(tmp)
        write_coverage_workflow_routing_self_test_files(
            workflow_root,
            skip_release_duplicate=True,
        )
        coverage_workflow_good_failed = bool(
            coverage_workflow_routing_failures(workflow_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        workflow_root = Path(tmp)
        write_coverage_workflow_routing_self_test_files(
            workflow_root,
            skip_release_duplicate=False,
        )
        coverage_workflow_bad_passed = not any(
            "must not duplicate strict coverage" in line
            for line in coverage_workflow_routing_failures(workflow_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        storybook_root = Path(tmp)
        write_justfile_storybook_command_self_test_file(
            storybook_root,
            use_target_rustc=True,
        )
        justfile_storybook_good_failed = bool(
            justfile_storybook_command_scope_failures(storybook_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        storybook_root = Path(tmp)
        write_justfile_storybook_command_self_test_file(
            storybook_root,
            use_target_rustc=False,
        )
        justfile_storybook_bad_passed = not any(
            "must not deny warnings for path dependencies" in line
            for line in justfile_storybook_command_scope_failures(storybook_root)
        )
    with tempfile.TemporaryDirectory() as tmp:
        preset_root = Path(tmp)
        write_preset_tab_scroll_self_test_files(preset_root, include_hit_bounds=True)
        preset_tab_good_failed = bool(preset_tab_scroll_contract_failures(preset_root))
    with tempfile.TemporaryDirectory() as tmp:
        preset_root = Path(tmp)
        write_preset_tab_scroll_self_test_files(preset_root, include_hit_bounds=False)
        preset_tab_bad_passed = not any(
            "preset_tab_hit_bounds_reject_gap_and_clipped_edges" in line
            for line in preset_tab_scroll_contract_failures(preset_root)
        )
    return (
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
    )
