import os
import sys
import tempfile
from unittest.mock import patch
from pathlib import Path
from .context import LOCAL_CONTEXT, LOCAL_ENVIRONMENT, state
from .d import configuration_results, d, documentation_results, receipt, scoped_results, tool_identities


class ConfigurationPipelineCoversEveryWorkflowReadingLocalGuardMethods:
    def test_configuration_pipeline_covers_every_workflow_reading_local_guard(self):
        commands = {arguments for _, arguments in state.CONFIGURATION_PIPELINE}
        self.assertTrue({
            ("scripts/test_kuc_guardrails.py",),
            ("scripts/test_coverage_ci_storage.py",),
            ("scripts/test_ci_verification_state.py",),
            ("scripts/test_pr_ci_full_gate.py",),
            ("scripts/test_publication_admission.py",),
            ("scripts/test_verify_reusable_release_evidence.py",),
            ("scripts/assert-kuc-release-readiness.py", "--self-test"),
            ("scripts/assert-kuc-release-readiness.py",),
        }.issubset(commands))

    def test_forged_product_digest_rejected(self):
        value=receipt(self.before); value["product_digest"]=d("0")
        with self.assertRaises(ValueError): state.refresh_workflow_receipt(value, self.workflow, LOCAL_ENVIRONMENT, configuration_results())

    def test_v1_rejected(self):
        value=receipt(self.before); value["schema_version"]=1
        with self.assertRaises(ValueError): state.refresh_workflow_receipt(value, self.workflow, LOCAL_ENVIRONMENT, configuration_results())

    def test_environment_change_rejected(self):
        with self.assertRaises(ValueError): state.refresh_workflow_receipt(receipt(self.before), self.workflow, "other", configuration_results())

    def test_scoped_reader_refresh_preserves_full_product_evidence(self):
        before = {**self.before, "scripts/release/verification_state.py": d("d"), "scripts/test_verification_state.py": d("e")}
        current = {**before, "scripts/release/verification_state.py": d("f"), "scripts/test_verification_state.py": d("1")}
        old = receipt(before)
        old.update({"actual_head_sha": "d" * 40, "pipeline": [{"name": "local-verification-pipeline", "command": ["rtk", "proxy", "just", "local-verification-pipeline"], "exit_code": 0}]})
        target = state.scoped_targets(before, current)
        assert target is not None
        refreshed = state.refresh_scoped_receipt(old, current, LOCAL_ENVIRONMENT, "e" * 40, d("a"), scoped_results(target[1]))
        self.assertTrue(state.refreshed_receipt_matches_full_gate(refreshed, current))
        self.assertEqual("d" * 40, refreshed["product_evidence_head_sha"])
        docs = {**current, "docs/evidence.md": d("9")}
        after_docs = state.refresh_documentation_receipt(refreshed, docs, LOCAL_ENVIRONMENT, documentation_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(after_docs, docs))
        workflow = {**docs, ".github/workflows/release.yml": d("8")}
        after_workflow = state.refresh_workflow_receipt(after_docs, workflow, LOCAL_ENVIRONMENT, configuration_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(after_workflow, workflow))
        self.assertEqual(refreshed["product_evidence_head_sha"], after_workflow["product_evidence_head_sha"])

    def test_scoped_refresh_rejects_product_mixed_delta_and_unknown_mode(self):
        before = {**self.before, "scripts/release/verification_state.py": d("d")}
        current = {**before, "scripts/release/verification_state.py": d("e"), "src/lib.rs": d("f")}
        old = receipt(before)
        old.update({"actual_head_sha": "d" * 40, "pipeline": [{"name": "local-verification-pipeline", "command": ["rtk", "proxy", "just", "local-verification-pipeline"], "exit_code": 0}]})
        with self.assertRaises(ValueError): state.refresh_scoped_receipt(old, current, LOCAL_ENVIRONMENT, "e" * 40, d("a"), [])
        unknown = {**old, "verification_mode": "future-unknown"}
        self.assertFalse(state.refreshed_receipt_matches_full_gate(unknown, before))

    def test_scoped_refresh_accepts_mapped_new_tool_but_not_deletion(self):
        added = {**self.before, "scripts/coverage/measure-strict-coverage.py": d("c")}
        self.assertEqual(state.scoped_targets(self.before, added)[1], ("scripts/test_strict_coverage_measure.py",))
        self.assertEqual("scoped-non-product", state.manifest_reuse_mode(self.before, added))
        self.assertIsNone(state.scoped_targets(added, self.before))

    def test_precommit_proof_reuse_requires_exact_tree_parent_and_environment(self):
        import json
        parent, tree = "a" * 40, "b" * 40
        changed = ["scripts/release/verification_state.py"]
        targets = ("scripts/test_verification_state.py",)
        proof = {"schema_version": 1, "head": parent, "staged_tree": tree, "changed_paths": changed,
                 "targets": list(targets), "results": [{"command": ["python3", targets[0]], "exit_code": 0}],
                 "local_context": LOCAL_CONTEXT, "environment_digest": LOCAL_ENVIRONMENT}
        with tempfile.TemporaryDirectory() as directory:
            repo = Path(directory)
            destination = repo / ".git/kuc-scoped-validation/staged-proof-v1.json"
            destination.parent.mkdir(parents=True)
            def git_output(_repo, *args):
                if "--git-common-dir" in args: return ".git"
                if "--name-only" in args: return changed[0] + "\n"
                if "show" in args: return json.dumps({"actual_head_sha": parent, "local_context": LOCAL_CONTEXT})
                if "HEAD^" in args: return parent + "\n"
                if "HEAD^{tree}" in args: return tree + "\n"
                raise AssertionError(args)
            with patch("verification_state_context_digest.command_output", side_effect=git_output):
                destination.write_text(json.dumps(proof), encoding="utf-8")
                result = state.reuse_staged_scoped_results(repo, {"actual_head_sha": parent, "local_context": LOCAL_CONTEXT}, changed, targets, LOCAL_ENVIRONMENT)
                self.assertEqual(scoped_results(targets), result)
                self.assertFalse(destination.exists())
                for tampered in (
                    {**proof, "staged_tree": "c" * 40}, {**proof, "head": "c" * 40},
                    {**proof, "changed_paths": []}, {**proof, "targets": []},
                    {**proof, "environment_digest": "wrong"},
                    {**proof, "results": [{"command": ["python3", targets[0]], "exit_code": 1}]},
                ):
                    destination.write_text(json.dumps(tampered), encoding="utf-8")
                    self.assertIsNone(state.reuse_staged_scoped_results(repo, {"actual_head_sha": parent, "local_context": LOCAL_CONTEXT}, changed, targets, LOCAL_ENVIRONMENT))

    def test_local_context_binds_wrapper_and_external_cargo_configuration(self):
        with tool_identities() as tools:
            with patch.dict(os.environ, {"RUSTC_WRAPPER": sys.executable}, clear=False):
                wrapped = state.local_context(Path.cwd())
            with patch.dict(os.environ, {"RUSTC_WRAPPER": ""}, clear=False):
                unwrapped = state.local_context(Path.cwd())
        suffix = ".cmd" if os.name == "nt" else ""
        self.assertEqual(str((tools / f"rtk{suffix}").resolve()), wrapped["tools"]["rtk"]["path"])
        self.assertNotEqual(wrapped, unwrapped)
        with tempfile.TemporaryDirectory() as directory:
            config = Path(directory) / "config.toml"
            config.write_text("[build]\ntarget-dir = 'first'\n", encoding="utf-8")
            with tool_identities(), patch.dict(os.environ, {"CARGO_HOME": directory}, clear=False):
                first = state.local_context(Path.cwd())
                config.write_text("[build]\ntarget-dir = 'second'\n", encoding="utf-8")
                second = state.local_context(Path.cwd())
        self.assertNotEqual(first, second)

    def test_failed_configuration_results_are_rejected(self):
        with self.assertRaises(ValueError):
            state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results(1))

    def test_refresh_cli_parser_accepts_the_command(self):
        args = state.parse_args(["refresh"])
        self.assertEqual("refresh", args.command)

    def test_refreshed_receipt_admits_current_full_gate_and_rejects_product_change(self):
        refreshed = state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))
        changed = {**self.workflow, "src/lib.rs": d("z")}
        self.assertFalse(state.refreshed_receipt_matches_full_gate(refreshed, changed))

    def test_publication_admission_uses_pr_ci_and_never_runs_configuration_commands(self):
        refreshed = state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        self.assertTrue(state.publication_admitted(refreshed, self.workflow, True))
        self.assertFalse(state.publication_admitted(refreshed, self.workflow, False))
        changed = {**self.workflow, ".github/workflows/release.yml": d("z")}
        self.assertFalse(state.publication_admitted(refreshed, changed, True))
