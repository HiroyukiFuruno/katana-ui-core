import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class SpecEvidenceTest(unittest.TestCase):
    def test_detects_storybook_box_leak(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            page = root / "storybook/src/pages/sample.rs"
            page.parent.mkdir(parents=True)
            page.write_text("fn page() { let _ = Box::leak(Box::new(\"x\")); }\n", encoding="utf-8")

            failures = KucGuardrails(root).storybook_leak_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("Box::leak", failures[0])

    def test_detects_missing_openspec_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            task = root / "openspec/changes/ui-core-root-plan/tasks.md"
            task.parent.mkdir(parents=True)
            task.write_text("- [x] 1.1 `storybook/src/pages/sample.rs` を追加\n", encoding="utf-8")

            failures = KucGuardrails(root).openspec_evidence_failures()

            self.assertEqual(2, len(failures))

    def test_openspec_evidence_scans_all_active_changes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            task = root / "openspec/changes/storybook-page-button/tasks.md"
            task.parent.mkdir(parents=True)
            task.write_text("- [x] 1.1 `missing/path.rs` を追加\n", encoding="utf-8")

            failures = KucGuardrails(root).openspec_evidence_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("storybook-page-button/tasks.md", failures[0])

    def test_openspec_evidence_scans_completed_feedback_rows(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            task = root / "openspec/changes/storybook-page-tabs/tasks.md"
            task.parent.mkdir(parents=True)
            task.write_text("- [/] 1.1 `missing/context_menu.rs` を更新\n", encoding="utf-8")

            failures = KucGuardrails(root).openspec_evidence_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("storybook-page-tabs/tasks.md", failures[0])

    def test_openspec_evidence_resolves_current_repo_shorthand_paths(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "openspec/changes/storybook-page-button/tasks.md",
                "- [x] 1.1 `catalog/preset_labels.rs` を更新\n"
                "- [x] 1.2 `visual/storybook_ui_option_contract.rs` を更新\n"
                "- [x] 1.3 `interaction_contract/callback_action_contract.rs` を更新\n"
                "- [x] 1.4 `visual/legacy_01_24_contract*.rs` を更新\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/catalog/preset_labels.rs",
                "",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/storybook_ui_option_contract.rs",
                "",
            )
            write_text(
                root
                / "crates/katana-ui-core/tests/interaction_contract/callback_action_contract.rs",
                "",
            )
            write_text(
                root
                / "crates/katana-ui-core-storybook/src/visual/legacy_01_24_contract_tests.rs",
                "",
            )

            failures = KucGuardrails(root).openspec_evidence_failures()

            self.assertEqual([], failures)

    def test_openspec_evidence_resolves_core_nested_and_mod_paths(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "openspec/changes/02-add-drag-drop-primitive/tasks.md",
                "- [x] 1.1 `interaction/drop_target.rs` を追加\n"
                "- [x] 1.2 `molecule/structured/collapsible_panel.rs` を追加\n",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/interaction/drag_and_drop/drop_target.rs",
                "",
            )
            write_text(
                root
                / "crates/katana-ui-core/src/molecule/structured/collapsible_panel/mod.rs",
                "",
            )

            failures = KucGuardrails(root).openspec_evidence_failures()

            self.assertEqual([], failures)
