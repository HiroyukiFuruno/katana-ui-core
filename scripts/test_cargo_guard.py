#!/usr/bin/env python3
import os
from cases_cargo_guard.child_keeps_target_lease_if_guard_is_killed import (
    test_child_keeps_target_lease_if_guard_is_killed,
    test_heavy_admission_excludes_other_roots_and_targets,
    test_heavy_admission_refuses_active_target_without_touching_evidence,
    test_posix_runs_share_lease_and_cleanup_waits_for_every_reader,
)
from cases_cargo_guard.cleanup_refuses_active_producer_then_succeeds_after_release import (
    test_cleanup_refuses_active_producer_then_succeeds_after_release,
    test_external_target_lease_blocks_cleanup_and_delays_new_producer,
)
from cases_cargo_guard.fixture_guard import (
    test_invalid_arguments_are_rejected,
    test_run_propagates_child_exit_code,
    test_signal_is_forwarded_to_a_running_child_process_group,
)
from cases_cargo_guard.windows_resolves_git_bash_instead_of_wsl import (
    test_windows_resolves_git_bash_instead_of_wsl,
)


"""cargo_guard の実プロセス排他契約を検証する。"""

if __name__ == "__main__":
    test_cleanup_refuses_active_producer_then_succeeds_after_release()
    test_run_propagates_child_exit_code()
    signal_tests = 0
    if os.name != "nt":
        test_signal_is_forwarded_to_a_running_child_process_group()
        signal_tests = 1
    test_posix_runs_share_lease_and_cleanup_waits_for_every_reader()
    test_invalid_arguments_are_rejected()
    test_external_target_lease_blocks_cleanup_and_delays_new_producer()
    test_child_keeps_target_lease_if_guard_is_killed()
    test_heavy_admission_refuses_active_target_without_touching_evidence()
    test_heavy_admission_excludes_other_roots_and_targets()
    test_windows_resolves_git_bash_instead_of_wsl()
    print(f"cargo guard tests: {6 + signal_tests + 3 * int(os.name != 'nt')} passed")
