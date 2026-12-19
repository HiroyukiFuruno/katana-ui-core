from __future__ import annotations
from pathlib import Path
from coverage_source import strict_source
import shlex
import subprocess
import tempfile
from .context import STRICT_COVERAGE


class ReportFailureKeepsExitStatusAndMetadataMethods:
    def test_report_failure_keeps_exit_status_and_metadata(self) -> None:
        source = strict_source(STRICT_COVERAGE)
        helper_start = source.index("record_coverage_report_failure() {")
        helper_end = source.index("\ninvalidate_coverage_profile()", helper_start)
        helpers = source[helper_start:helper_end]
        with tempfile.TemporaryDirectory() as temporary_directory:
            temporary_root = Path(temporary_directory)
            storage_dir = temporary_root / "storage"
            target_dir = storage_dir / "llvm-cov-target"
            diagnostics_dir = temporary_root / "diagnostics"
            target_dir.mkdir(parents=True)
            diagnostics_dir.mkdir()
            shell_test = temporary_root / "report-failure.sh"
            shell_test.write_text(
                "set -euo pipefail\n"
                f"coverage_storage_dir={shlex.quote(str(storage_dir))}\n"
                f"coverage_target_dir={shlex.quote(str(target_dir))}\n"
                f"coverage_diagnostics_dir={shlex.quote(str(diagnostics_dir))}\n"
                'coverage_report_path="${coverage_storage_dir}/kuc-workspace-coverage-summary.json"\n'
                'coverage_lcov_path="${coverage_storage_dir}/kuc-workspace-coverage.lcov"\n'
                'coverage_profile_path="${coverage_storage_dir}/kuc-workspace-coverage-profile-v3.sha256"\n'
                'coverage_strict_state_path="${coverage_profile_path}.strict-state"\n'
                f"{helpers}\n"
                "run_cargo() {\n"
                '  printf "%s\\n" "forced report failure" >&2\n'
                "  return 73\n"
                "}\n"
                "set +e\n"
                'run_coverage_report "summary-json" -p katana-ui-core\n'
                "status=$?\n"
                "set -e\n"
                '[[ "${status}" -eq 73 ]]\n'
                'grep -Fx "phase=summary-json" "${coverage_diagnostics_dir}/coverage-report-summary-json-failure.txt"\n'
                'grep -Fx "exit_status=73" "${coverage_diagnostics_dir}/coverage-report-summary-json-failure.txt"\n'
                'grep -F "forced report failure" "${coverage_diagnostics_dir}/coverage-report-summary-json.log"\n',
                encoding="utf-8",
            )
            result = subprocess.run(
                ["bash", str(shell_test)],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 0, result.stderr)
