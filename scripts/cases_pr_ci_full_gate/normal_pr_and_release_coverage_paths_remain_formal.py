from __future__ import annotations
from .context import REQUIRED_WORKFLOWS
from .tracked import tracked, working_tree


class NormalPrAndReleaseCoveragePathsRemainFormalMethods:
    def test_normal_pr_and_release_coverage_paths_remain_formal(self) -> None:
        ci = tracked(REQUIRED_WORKFLOWS[0])
        preflight = tracked(REQUIRED_WORKFLOWS[2])
        justfile = tracked("Justfile")
        self.assertIn("run: just coverage", ci)
        self.assertIn("!startsWith(github.head_ref, 'release/v')", ci)
        self.assertIn("if: startsWith(github.head_ref, 'release/v')", preflight)
        self.assertIn('run: just VERSION="${{ steps.version.outputs.version }}" release-check', preflight)
        self.assertIn("release-verify: check coverage", justfile)

    def test_release_preflight_splits_noncoverage_and_strict_coverage_under_one_required_check(self) -> None:
        preflight = working_tree(REQUIRED_WORKFLOWS[2])
        self.assertIn("release-check-noncoverage", preflight)
        self.assertIn("  strict-coverage:\n", preflight)
        coverage = preflight.split("  strict-coverage:\n", 1)[1].split("  native-tools-candidate:\n", 1)[0]
        self.assertIn("startsWith(github.head_ref, 'release/v')", coverage)
        self.assertIn("needs.validation-scope.outputs.scope == 'full'", coverage)
        self.assertIn("needs.validation-scope.outputs.scope == 'release-metadata'", coverage)
        self.assertIn("run: just VERSION=\"${{ steps.version.outputs.version }}\" coverage", coverage)
        self.assertNotIn("release-check\"", coverage)

        aggregate = preflight.split("  preflight:\n", 1)[1]
        self.assertIn("strict-coverage", aggregate.split("    needs:", 1)[1].split("\n", 1)[0])
        self.assertIn('COVERAGE_RESULT: ${{ needs.strict-coverage.result }}', aggregate)
        self.assertIn('test "${COVERAGE_RESULT}" = success', aggregate)
        self.assertIn("split_gate_evidence.py write", preflight)
        self.assertIn("split_gate_evidence.py merge", aggregate)
        self.assertIn("--coverage-result \"${COVERAGE_RESULT}\"", aggregate)
        self.assertIn("--noncoverage-result \"${NONCOVERAGE_RESULT}\"", aggregate)
        self.assertIn("kuc-release-check-evidence", aggregate)
        self.assertIn("kuc-release-check-coverage-evidence-attempt-${{ github.run_attempt }}", preflight)
        self.assertIn("kuc-release-check-noncoverage-evidence-attempt-${{ github.run_attempt }}", preflight)
        self.assertIn("kuc-release-gate-state-attempt-${{ github.run_attempt }}", preflight)
        final_steps = aggregate.split("      - name: Checkout source for final evidence merge", 1)[1]
        for marker in (
            "needs.full-preflight.result == 'success'",
            "needs.strict-coverage.result == 'success'",
        ):
            self.assertGreaterEqual(final_steps.count(marker), 6)
        self.assertIn("Install Rust for final evidence merge", final_steps)
        self.assertIn("Install just for final evidence merge", final_steps)
        self.assertLess(final_steps.index("Merge source-bound release evidence"), final_steps.index("Record final release gate result"))
        self.assertLess(final_steps.index("Record final release gate result"), final_steps.index("Upload reusable release-check evidence"))
        self.assertIn("steps.record_final_release_gate.outcome == 'success'", final_steps)

    def test_metadata_exception_is_explicit_and_never_enters_full_fallback(self) -> None:
        preflight = working_tree(REQUIRED_WORKFLOWS[2])
        justfile = working_tree("Justfile")
        scoped = preflight.split("  scoped-preflight:\n", 1)[1].split("  metadata-scope-accepted:\n", 1)[0]
        full = preflight.split("  full-preflight:\n", 1)[1].split("  native-tools-candidate:\n", 1)[0]
        native = preflight.split("  native-tools-candidate:\n", 1)[1].split("  scoped-preflight:\n", 1)[0]
        self.assertIn("scripts/release/assert-full-gate-admission.py --metadata-scope", scoped)
        self.assertIn("scripts/release/assert-full-gate-admission.py --metadata-scope", native)
        self.assertIn('Metadata-scoped release verification awaits Ready for review; Draft is not accepted.', scoped)
        self.assertIn('Metadata-scoped release verification awaits Ready for review; Draft is not accepted.', native)
        self.assertIn('shell: bash', native)
        self.assertIn('PYTHON: ${{ runner.os == \'Windows\' && \'python\' || \'python3\' }}', native)
        self.assertNotIn('GITHUB_SHA: ${{ github.event.pull_request.head.sha }}', native)
        self.assertNotIn("--metadata-scope", full)
        self.assertIn('release-ready pr metadata_scope="false"', justfile)
        self.assertIn('release-merge pr metadata_scope="false"', justfile)
        self.assertIn("metadata_args+=(--metadata-scope)", justfile)

    def test_scoped_os_jobs_use_metadata_wrapper_only_for_metadata_scope(self) -> None:
        for path in REQUIRED_WORKFLOWS[:2]:
            workflow = working_tree(path)
            metadata = workflow.split("      - name: Preserve release metadata full-gate admission\n", 1)[1].split(
                "      - name: Preserve release full-gate admission\n", 1
            )[0]
            full = workflow.split("      - name: Preserve release full-gate admission\n", 1)[1].split(
                "      - name:", 1
            )[0]
            with self.subTest(path=path):
                self.assertIn("needs.validation-scope.outputs.scope == 'release-metadata'", metadata)
                self.assertIn("assert-full-gate-admission.py --metadata-scope", metadata)
                self.assertIn("runner.os == 'Windows' && 'python' || 'python3'", metadata)
                self.assertIn("needs.validation-scope.outputs.scope != 'release-metadata'", full)
                self.assertNotIn("--metadata-scope", full)
