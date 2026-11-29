import importlib.util
import os
import shutil
import sys
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path
from contextlib import contextmanager

P = Path(__file__).resolve().parents[1] / "scripts/release/verification_state.py"
S = importlib.util.spec_from_file_location("state", P); state = importlib.util.module_from_spec(S); S.loader.exec_module(state)
ROOT = P.parents[2]

def d(c): return c * 64
LOCAL_CONTEXT = {"platform": "darwin", "python": "fixture"}
LOCAL_ENVIRONMENT = state.context_digest(LOCAL_CONTEXT)
def receipt(manifest, env=LOCAL_ENVIRONMENT, context=LOCAL_CONTEXT):
    return {"schema_version": state.SCHEMA_VERSION, "tracked_input_manifest": manifest, "product_digest": state.product_digest_from_manifest(manifest), "configuration_digest": state.configuration_digest_from_manifest(manifest), "documentation_digest": state.documentation_digest_from_manifest(manifest), "documentation_targets": [name for name, _ in state.DOCUMENTATION_PIPELINE], "documentation_results": documentation_results(), "verification_mode": "full", "environment_digest": env, "local_context": context}

def configuration_results(exit_code=0):
    return [
        {"name": name, "command": ["python3", *arguments], "exit_code": exit_code}
        for name, arguments in state.CONFIGURATION_PIPELINE
    ]

def documentation_results(exit_code=0):
    return [
        {"name": name, "command": ["python3", *arguments], "exit_code": exit_code}
        for name, arguments in state.DOCUMENTATION_PIPELINE
    ]

def scoped_results(targets, exit_code=0):
    return [{"name": f"scoped:{target}", "command": ["python3", target], "exit_code": exit_code} for target in targets]

class RefreshTests(unittest.TestCase):
    def test_only_reviewed_readiness_change_can_reuse_product_evidence(self):
        path = "scripts/assert-kuc-release-readiness.py"
        before = {"src/lib.rs": d("a"), path: "857fb23a4a9ff92c6676cdcf6ad6ddea99708329323d4aedf2b9e437ffe7b0e5"}
        after = {**before, path: "c053692f94166c6346fbcfc33da64e9ef8d729fdf85bcfe6cb9d7e5e00d64dac"}
        self.assertIsNotNone(state.scoped_targets(before, after))
        self.assertIsNone(state.scoped_targets(before, {**after, path: d("f")}))

    def test_only_the_reviewed_justfile_dispatcher_can_reuse_product_evidence(self):
        spec = importlib.util.spec_from_file_location("scope", ROOT / "scripts/release/validation_scope.py")
        self.assertIsNotNone(spec)
        scope = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(scope)
        self.assertEqual(scope.REVIEWED_JUSTFILE_PAIR, state.REVIEWED_JUSTFILE_PAIR)
        before = {"src/lib.rs": d("a"), "Justfile": state.REVIEWED_JUSTFILE_PAIR[0]}
        reviewed = {**before, "Justfile": state.REVIEWED_JUSTFILE_PAIR[1]}
        self.assertIsNotNone(state.scoped_targets(before, reviewed))
        self.assertIsNone(state.scoped_targets(before, {**reviewed, "Justfile": d("f")}))

    def test_scoped_refresh_accepts_mapped_addition_but_rejects_deletion(self):
        before = {"src/lib.rs": d("a")}
        added = {**before, "scripts/release/ci_head_reuse.py": d("b")}
        self.assertEqual("scoped-non-product", state.manifest_reuse_mode(before, added))
        self.assertEqual("full", state.manifest_reuse_mode(added, before))

    def setUp(self):
        self.before={"src/lib.rs":d("a"), ".github/workflows/release.yml":d("b")}
        self.workflow={"src/lib.rs":d("a"), ".github/workflows/release.yml":d("c")}
    def test_normal_refresh(self):
        value=state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        self.assertEqual(self.workflow, value["tracked_input_manifest"])
    def test_product_change_rejected(self):
        with self.assertRaises(ValueError): state.refresh_workflow_receipt(receipt(self.before), {"src/lib.rs":d("z"), ".github/workflows/release.yml":d("c")}, LOCAL_ENVIRONMENT, configuration_results())
    def test_non_workflow_rejected(self):
        with self.assertRaises(ValueError): state.refresh_workflow_receipt(receipt(self.before), {"src/lib.rs":d("a"), "docs/x.md":d("c")}, LOCAL_ENVIRONMENT, configuration_results())
    def test_documentation_only_refresh_runs_documentation_contract(self):
        changed = {**self.before, "docs/evidence.md": d("c")}
        refreshed = state.refresh_documentation_receipt(receipt(self.before), changed, LOCAL_ENVIRONMENT, documentation_results())
        self.assertEqual(changed, refreshed["tracked_input_manifest"])
        self.assertTrue(state.refreshed_receipt_matches_full_gate(refreshed, changed))
    def test_documentation_result_tampering_is_rejected(self):
        changed = {**self.before, "docs/evidence.md": d("c")}
        refreshed = state.refresh_documentation_receipt(receipt(self.before), changed, LOCAL_ENVIRONMENT, documentation_results())
        refreshed["documentation_results"][0]["exit_code"] = 1
        self.assertFalse(state.refreshed_receipt_matches_full_gate(refreshed, changed))
    def test_agents_rule_only_change_is_documentation_mode(self):
        changed = {**self.before, "AGENTS.md": d("c")}
        self.assertEqual("documentation", state.manifest_reuse_mode(self.before, changed))
    def test_documentation_then_configuration_refresh_preserves_both_proofs(self):
        documented = {**self.before, "docs/evidence.md": d("c")}
        after_docs = state.refresh_documentation_receipt(receipt(self.before), documented, LOCAL_ENVIRONMENT, documentation_results())
        configured = {**documented, ".github/workflows/release.yml": d("d")}
        refreshed = state.refresh_workflow_receipt(after_docs, configured, LOCAL_ENVIRONMENT, configuration_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(refreshed, configured))
    def test_consecutive_documentation_refreshes_bind_latest_documentation(self):
        first = {**self.before, "docs/evidence.md": d("c")}
        second = {**first, "docs/evidence.md": d("d")}
        after_first = state.refresh_documentation_receipt(receipt(self.before), first, LOCAL_ENVIRONMENT, documentation_results())
        after_second = state.refresh_documentation_receipt(after_first, second, LOCAL_ENVIRONMENT, documentation_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(after_second, second))
    def test_mixed_documentation_and_product_change_requires_full_verification(self):
        mixed = {**self.before, "docs/evidence.md": d("c"), "src/lib.rs": d("z")}
        self.assertEqual("full", state.manifest_reuse_mode(self.before, mixed))
        with self.assertRaises(ValueError):
            state.refresh_documentation_receipt(receipt(self.before), mixed, LOCAL_ENVIRONMENT, documentation_results())
    def test_workflow_file_addition_or_removal_requires_full_product_evidence(self):
        added = {**self.workflow, ".github/workflows/added.yml": d("d")}
        removed = {"src/lib.rs": d("a")}
        for changed in (added, removed):
            with self.subTest(changed=changed):
                with self.assertRaises(ValueError):
                    state.refresh_workflow_receipt(receipt(self.before), changed, LOCAL_ENVIRONMENT, configuration_results())
    def test_unknown_existing_workflow_requires_full_product_evidence(self):
        before = {**self.before, ".github/workflows/uncovered.yml": d("d")}
        changed = {**self.workflow, ".github/workflows/uncovered.yml": d("e")}
        with self.assertRaises(ValueError):
            state.refresh_workflow_receipt(receipt(before), changed, LOCAL_ENVIRONMENT, configuration_results())
    def test_configuration_reader_change_requires_full_product_evidence(self):
        before = {**self.before, "scripts/test_pr_ci_full_gate.py": d("d")}
        changed = {**self.workflow, "scripts/test_pr_ci_full_gate.py": d("e")}
        self.assertEqual("full", state.manifest_reuse_mode(before, changed))
    def test_unknown_reader_source_is_not_reusable(self):
        before = {**self.before, "scripts/new_workflow_reader.py": d("d")}
        changed = {**self.workflow, "scripts/new_workflow_reader.py": d("e")}
        self.assertEqual("full", state.manifest_reuse_mode(before, changed))
    def test_workflow_reader_audit_covers_current_tracked_sources(self):
        self.assertEqual(
            state.workflow_reader_sources(ROOT),
            state.AUDITED_WORKFLOW_READER_SOURCES,
        )
    def test_reuse_allowlist_is_exactly_the_workflows_covered_by_configuration_contracts(self):
        self.assertEqual(
            state.REUSABLE_WORKFLOW_PATHS,
            {
                ".github/workflows/native-ime-contract.yml",
                ".github/workflows/release-preflight.yml",
                ".github/workflows/release-publish-retry.yml",
                ".github/workflows/release.yml",
                ".github/workflows/test-and-build.yml",
            },
        )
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
            with patch.object(state, "command_output", side_effect=git_output):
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

    def test_tampered_recorded_configuration_is_not_admitted(self):
        refreshed = state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        refreshed["configuration_results"][0]["exit_code"] = 1
        self.assertFalse(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))

    def test_full_gate_validates_recorded_context_without_reading_current_environment(self):
        refreshed = state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))
        refreshed["local_context"] = {"platform": "linux"}
        self.assertFalse(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))

@contextmanager
def tool_identities():
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        actual_rtk = shutil.which("rtk")
        for tool in ("rtk", "just"):
            suffix = ".cmd" if os.name == "nt" else ""
            path = root / f"{tool}{suffix}"
            script = "@echo off\r\nexit /b 0\r\n" if suffix else "#!/bin/sh\nexit 0\n"
            path.write_text(script, encoding="utf-8")
            if not suffix:
                path.chmod(0o755)
        path_entries = os.environ["PATH"].split(os.pathsep)
        if actual_rtk:
            actual_parent = Path(actual_rtk).parent.resolve()
            path_entries = [entry for entry in path_entries if Path(entry).resolve() != actual_parent]
        environment = {"PATH": f"{root}{os.pathsep}{os.pathsep.join(path_entries)}"}
        if os.name == "nt":
            environment["PATHEXT"] = ".COM;.EXE;.BAT;.CMD"
        with patch.dict(os.environ, environment, clear=False):
            yield root

if __name__ == "__main__": unittest.main()
