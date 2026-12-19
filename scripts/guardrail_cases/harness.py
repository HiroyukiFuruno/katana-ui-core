import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class HarnessTest(unittest.TestCase):
    def test_rejects_missing_storybook_live_harness_dor(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).storybook_live_harness_dor_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("Storybook live harness DoR is missing", failures[0])

    def test_accepts_storybook_live_harness_dor(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "docs/storybook-live-harness-dor.md",
                "解析レーン\n"
                "実作業レーン\n"
                "`storybook-interaction-smoke`\n"
                "interaction smoke として未成立\n"
                "checkbox / radio\n"
                "native window 経路\n"
                "screenshot を完了根拠にする\n",
            )
            write_text(
                root / "scripts/storybook-interaction-smoke.sh",
                "--headless-interaction-audit\n"
                "storybook-live-interaction-audit.json\n"
                "checkbox_changed=true\n"
                "radio_changed=true\n"
                "body_pixel_diff\n",
            )

            failures = KucGuardrails(root).storybook_live_harness_dor_failures()

            self.assertEqual([], failures)
            smoke = root / "scripts/storybook-interaction-smoke.sh"
            write_text(smoke, smoke.read_text().replace("body_pixel_diff", ""))
            self.assertIn(
                "scripts/storybook-interaction-smoke.sh: missing live interaction smoke token `body_pixel_diff`",
                KucGuardrails(root).storybook_live_harness_dor_failures(),
            )

    def test_rejects_commit_confirmation_as_stop_reason(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / ".githooks/pre-commit",
                "just kuc-guardrails\n"
                "fix-and-continue\n"
                "push confirmation required\n"
                "release confirmation required\n"
                "destructive operation confirmation required\n"
                "ユーザー確認で止まらず\n",
            )
            write_text(
                root / ".githooks/pre-push",
                "KUC_PUSH_CONFIRMED\n"
                "push confirmation required\n"
                "release confirmation required\n",
            )
            write_text(
                root / "scripts/install-git-hooks.sh",
                "git config core.hooksPath .githooks\n",
            )
            write_text(root / "AGENTS.md", "commit confirmation required\n")

            failures = KucGuardrails(root).agent_hook_policy_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("local commit must not be a stop reason", failures[0])

    def test_checks_storybook_panel_evidence_markers(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).storybook_panel_evidence_failures()

            self.assertEqual(7, len(failures))
            docs = root / "docs/architecture/ui-separation/ui-core-parity-gap.md"
            write_text(
                docs,
                "storybook-panel-interaction-report.json story_selection theme_switch "
                "operation_sequence callback log target state id before / after summary\n",
            )

            failures = KucGuardrails(root).storybook_panel_evidence_failures()

            self.assertEqual([], failures)

    def test_checks_visual_fallback_policy_markers(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).visual_fallback_policy_failures()

            self.assertEqual(3, len(failures))
            docs = root / "docs/architecture/ui-separation/ui-core-parity-gap.md"
            write_text(
                docs,
                "required_ui_fallbacks=0 generic `node` fallback は完了根拠にしない\n",
            )

            failures = KucGuardrails(root).visual_fallback_policy_failures()

            self.assertEqual([], failures)

    def test_checks_storybook_reflection_audit_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).storybook_reflection_audit_policy_failures()

            self.assertEqual(1, len(failures))
            write_text(
                root / "Justfile",
                "kuc-guardrails:\n"
                "    python3 scripts/test_storybook_reflection_audit.py\n"
                "storybook-reflection-audit:\n"
                "    python3 scripts/assert-storybook-reflection-audit.py --strict\n",
            )
            write_text(
                root / "docs/architecture/ui-separation/ui-core-parity-gap.md",
                "just storybook-reflection-audit missing-* page 固有 surface\n",
            )

            failures = KucGuardrails(root).storybook_reflection_audit_policy_failures()

            self.assertEqual([], failures)
