import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_repo_policy


class RuntimePolicyTest(unittest.TestCase):
    def test_detects_runtime_api_gated_by_test_cfg(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            ops = root / "crates/katana-ui-core/src/layout/split/ops.rs"
            ops.parent.mkdir(parents=True)
            ops.write_text(
                "#[cfg(test)]\npub(super) fn drag_ratio() -> f32 { 1.0 }\n",
                encoding="utf-8",
            )

            failures = KucGuardrails(root).runtime_api_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("drag_ratio", failures[0])

    def test_detects_missing_interactive_callback(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            types = root / "crates/katana-ui-core/src/composite/selector/toggle/types.rs"
            types.parent.mkdir(parents=True)
            types.write_text("pub struct ToggleProps { pub value: bool }\n", encoding="utf-8")

            failures = KucGuardrails(root).callback_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("on_change", failures[0])

    def test_detects_file_length_without_review_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "crates/katana-ui-core/src/layout/card/types.rs"
            source.parent.mkdir(parents=True)
            source.write_text("pub struct X;\n" * 260, encoding="utf-8")
            task = root / "openspec/changes/ui-core-root-plan/tasks.md"
            task.parent.mkdir(parents=True)
            task.write_text(
                "- [x] 1.1 file-length 対応で `crates/katana-ui-core/src/layout/card/types.rs` を追加\n",
                encoding="utf-8",
            )

            failures = KucGuardrails(root).file_length_review_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("ops.rs", failures[0])

    def test_requires_repo_local_guardrail_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).repo_local_guardrail_policy_failures()

            self.assertEqual(3, len(failures))

    def test_accepts_repo_local_guardrail_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_repo_policy(root)

            failures = KucGuardrails(root).repo_local_guardrail_policy_failures()

            self.assertEqual([], failures)
