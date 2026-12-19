import importlib.util
from .context import LOCAL_ENVIRONMENT, ROOT, state
from .d import configuration_results, d, documentation_results, receipt


class OnlyReviewedReadinessChangeCanReuseProductEvidenceMethods:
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
