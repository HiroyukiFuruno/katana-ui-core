from __future__ import annotations
import json
import os
import sys
from unittest.mock import patch
from .configuration_log import configuration_log, documentation_logs, git, initial_proof_log, run
from .context import CONFIGURATION_TESTS, PR_NUMBER, REPOSITORY
from .isolated_protocol_repository import IsolatedProtocolRepository


class ProductChangeThenFullProofAllowsWorkflowOnlyRefreshMethods:
    def test_product_change_then_full_proof_allows_workflow_only_refresh(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            (fixture.repo / "product-source.rs").write_text("fn updated() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "product-source.rs")
            git(fixture.repo, "commit", "-m", "product change")
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            workflow = fixture.repo / ".github/workflows/release.yml"
            workflow.write_text(workflow.read_text(encoding="utf-8") + "\n# refresh\n", encoding="utf-8")
            git(fixture.repo, "add", ".github/workflows/release.yml")
            git(fixture.repo, "commit", "-m", "workflow only")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)

    def test_produce_refresh_full_gate_and_publication_admission(self) -> None:
        with patch.dict(os.environ, {"GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_EVENT_PATH": "/runner/event.json"}):
            with IsolatedProtocolRepository() as fixture:
                head = fixture.produce_then_refresh()
                receipt = json.loads((fixture.repo / "ci/local-verification.json").read_text(encoding="utf-8"))
                self.assertEqual(sys.platform, receipt["local_context"]["platform"])
                fixture.break_toolchain()
                ci_environment = fixture.ci_environment()
                fixture.verify_full_gate(environment=ci_environment)
                merge = git(fixture.repo, "commit", "--allow-empty", "-m", "merge checkout")
                merge_sha = git(fixture.repo, "rev-parse", "HEAD")
                event = fixture.root / "closed.json"
                event.write_text(json.dumps({"action": "closed", "pull_request": {"number": PR_NUMBER, "merged": True, "merged_at": "2026-11-29T00:00:00Z", "merge_commit_sha": merge_sha, "base": {"ref": "master"}, "head": {"ref": "release/v0.7.1", "sha": head, "repo": {"full_name": REPOSITORY}}}}), encoding="utf-8")
                environment = {**ci_environment, "GITHUB_ACTIONS": "true", "GITHUB_SHA": merge_sha}
                admission = fixture.repo / "scripts/release/assert-publication-admission.py"
                result = run([sys.executable, str(admission), "--repository", REPOSITORY, "--event-path", str(event), "--sha", merge_sha, "--cwd", str(fixture.repo)], fixture.repo, environment)
                self.assertIn('"publication_admitted": true', result.stdout)
                self.assertEqual(
                    fixture.log.read_text(encoding="utf-8").splitlines(),
                    [
                        "pipeline",
                        *documentation_logs(fixture, fixture.darwin_python),
                        *[configuration_log(name, arguments, fixture.linux_python) for name, arguments in CONFIGURATION_TESTS],
                    ],
                )

    def test_tampered_configuration_result_is_rejected_before_github_lookup(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            receipt = fixture.repo / "ci/local-verification.json"
            payload = json.loads(receipt.read_text(encoding="utf-8"))
            payload["configuration_results"][0]["exit_code"] = 1
            receipt.write_text(json.dumps(payload), encoding="utf-8")
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "tampered receipt")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            result = fixture.verify_full_gate(expected=1)
            self.assertIn('"admit_full_gate": false', result.stdout)
            self.assertNotIn("unexpected gh invocation", result.stderr)

    def test_tampered_documentation_result_is_rejected_before_github_lookup(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            receipt = fixture.repo / "ci/local-verification.json"
            payload = json.loads(receipt.read_text(encoding="utf-8"))
            payload["documentation_results"][0]["exit_code"] = 1
            receipt.write_text(json.dumps(payload), encoding="utf-8")
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "tampered documentation receipt")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            result = fixture.verify_full_gate(expected=1)
            self.assertIn('"admit_full_gate": false', result.stdout)
            self.assertNotIn("unexpected gh invocation", result.stderr)

    def test_product_change_after_refresh_is_rejected_before_github_lookup(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            (fixture.repo / "src/product.rs").write_text("pub fn changed() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "src/product.rs")
            git(fixture.repo, "commit", "-m", "product change")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            result = fixture.verify_full_gate(expected=1)
            self.assertIn('"admit_full_gate": false', result.stdout)
            self.assertNotIn("unexpected gh invocation", result.stderr)

    def test_documentation_change_refreshes_without_repeating_product_pipeline(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            fixture.produce_then_refresh()
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/notes.md").write_text("evidence\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/notes.md")
            git(fixture.repo, "commit", "-m", "documentation")
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record documentation receipt")
            fixture.environment["PROTOCOL_HEAD"] = git(fixture.repo, "rev-parse", "HEAD")
            fixture.verify_full_gate()
            (fixture.repo / "docs/notes.md").write_text("updated evidence\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/notes.md")
            git(fixture.repo, "commit", "-m", "more documentation")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines().count("pipeline"), 1,
            )

    def test_documentation_and_product_change_rejects_refresh(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/notes.md").write_text("evidence\n", encoding="utf-8")
            (fixture.repo / "src/product.rs").write_text("pub fn changed() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/notes.md", "src/product.rs")
            git(fixture.repo, "commit", "-m", "mixed change")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment, expected=1)
            self.assertEqual(initial_proof_log(fixture), fixture.log.read_text(encoding="utf-8").splitlines())

    def test_documentation_change_runs_documentation_check_without_configuration_checks(self) -> None:
        with IsolatedProtocolRepository() as fixture:
            state = fixture.repo / "scripts/release/verification_state.py"
            (fixture.repo / "product-source.rs").write_text("fn updated() {}\n", encoding="utf-8")
            git(fixture.repo, "add", "product-source.rs")
            git(fixture.repo, "commit", "-m", "update product source before full verification")
            run([str(fixture.darwin_python), str(state), "--repo", str(fixture.repo), "produce"], fixture.repo, fixture.environment)
            git(fixture.repo, "add", "ci/local-verification.json")
            git(fixture.repo, "commit", "-m", "record product receipt")
            (fixture.repo / "docs").mkdir()
            (fixture.repo / "docs/guardrail.md").write_text("guardrails consume this\n", encoding="utf-8")
            git(fixture.repo, "add", "docs/guardrail.md")
            git(fixture.repo, "commit", "-m", "documentation input")
            run([str(fixture.linux_python), str(state), "--repo", str(fixture.repo), "refresh"], fixture.repo, fixture.environment)
            self.assertEqual(
                fixture.log.read_text(encoding="utf-8").splitlines(),
                [
                    "pipeline",
                    *documentation_logs(fixture, fixture.darwin_python),
                    *documentation_logs(fixture, fixture.linux_python),
                ],
            )
