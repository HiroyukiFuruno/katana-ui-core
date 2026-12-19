from __future__ import annotations
from .configuration_log import documentation_logs, git, initial_proof_log, run
from .isolated_protocol_repository import IsolatedProtocolRepository


class AgentsRuleChangeRunsDocumentationCheckWithoutProductPipelineMethods:
    def test_agents_rule_change_runs_documentation_check_without_product_pipeline(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "AGENTS.md").write_text("rule-only update\n", encoding="utf-8")
            git(fixture.repo, "add", "AGENTS.md")
            git(fixture.repo, "commit", "-m", "rule only")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines(),
                [
                    "pipeline",
                    *documentation_logs(fixture, fixture.darwin_python),
                    *documentation_logs(fixture, fixture.linux_python),
                ],
            )

    def test_broken_documentation_rejects_refresh_before_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/directory-structure.md").write_text("BROKEN\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/directory-structure.md")
            git(fixture.repo, "commit", "-m", "broken documentation")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines(),
                [*initial_proof_log(fixture), *documentation_logs(fixture, fixture.linux_python)],
            )

    def test_configuration_reader_change_requires_full_product_verification(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            reader = fixture.repo / "scripts/kuc_guardrails.py"
            reader.write_text(reader.read_text(encoding="utf-8") + "# refreshes this reader\n", encoding="utf-8")
            git(fixture.repo, "add", "scripts/kuc_guardrails.py")
            git(fixture.repo, "commit", "-m", "update workflow inspection")
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertTrue(
                "full product verification is required" in result.stderr
                or "refreshable source audit changed" in result.stderr
            )
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_wrapper_change_rejects_refresh_before_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            fixture.environment["RUSTC_WRAPPER"] = str(fixture.darwin_python)
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / ".github/workflows/release.yml").write_text("name: after\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow only")
            refresh_environment = {key: value for key, value in fixture.environment.items() if key != "RUSTC_WRAPPER"}
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, refresh_environment, expected=1)
            self.assertIn("full product evidence environment does not match", result.stderr)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_workflow_file_addition_removal_or_unknown_modification_rejects_refresh_before_configuration_checks(self) -> None:
        for change in ("addition", "removal", "unknown-modification"):
            with self.subTest(change=change), IsolatedProtocolRepository() as fixture:
                state = fixture.repo / "scripts/release/verification_state.py"
                unknown = fixture.repo / ".github/workflows/uncovered.yml"
                if change == "unknown-modification":
                    unknown.write_text("name: before\n", encoding="utf-8")
                    git(fixture.repo, "add", "--all")
                    git(fixture.repo, "commit", "-m", "unknown workflow base")
                run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
                git(fixture.repo, "add", "ci/local-verification.json")
                git(fixture.repo, "commit", "-m", "record product receipt")
                workflow = fixture.repo / ".github/workflows/release.yml"
                if change == "addition":
                    (fixture.repo / ".github/workflows/added.yml").write_text("name: added\n", encoding="utf-8")
                elif change == "removal":
                    workflow.unlink()
                else:
                    unknown.write_text("name: after\n", encoding="utf-8")
                git(fixture.repo, "add", "--all")
                git(fixture.repo, "commit", "-m", f"workflow {change}")
                result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
                self.assertTrue(
                    "full product verification is required" in result.stderr
                or "receipt refresh requires" in result.stderr
                )
                self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_new_workflow_reader_after_full_produce_blocks_refresh(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            reader = fixture.repo / "scripts/new_workflow_reader.py"
            reader.write_text('WORKFLOW_PATH = ".github/workflows/uncovered.yml"\n', encoding="utf-8")
            git(fixture.repo, "add", "scripts/new_workflow_reader.py")
            git(fixture.repo, "commit", "-m", "add workflow reader")
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record full product evidence")
            (fixture.repo / ".github/workflows/release.yml").write_text("name: changed\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow change")
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertIn("refreshable source audit changed", result.stderr)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_audit_fingerprint_constant_mismatch_blocks_refresh_before_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            source = state.read_text(encoding="utf-8")
            state.write_text(
                source.replace(
                    "AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = \""
                    + source.split("AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = \"")[1].split("\"")[0]
                    + "\"",
                    "AUDITED_NON_CONFIGURATION_SOURCE_FINGERPRINT = \""
                    + "0" * 64
                    + "\"",
                ),
                encoding="utf-8",
            )
            git(fixture.repo, "add", "scripts/release/verification_state.py")
            git(fixture.repo, "commit", "-m", "stale audit fingerprint")
            (fixture.repo / ".github/workflows/release.yml").write_text("name: changed\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow change")
            result = run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertIn("refreshable source audit changed", result.stderr)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())
