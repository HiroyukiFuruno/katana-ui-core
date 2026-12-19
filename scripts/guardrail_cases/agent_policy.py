import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_repo_policy, write_text


class AgentPolicyTest(unittest.TestCase):
    def test_rejects_kal_side_guardrail_dependency(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_repo_policy(root, "../kal\n")

            failures = KucGuardrails(root).repo_local_guardrail_policy_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("kal-side edits", failures[0])

    def test_requires_agent_stop_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).agent_stop_policy_failures()

            self.assertEqual(1, len(failures))

    def test_accepts_agent_stop_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "AGENTS.md",
                "## runner 停止条件\n"
                "v0.1.0 release readiness が未達\n"
                "ローカル保存（commit）\n"
                "停止理由にしない\n"
                "push confirmation required\n"
                "release confirmation required\n"
                "destructive operation confirmation required\n"
                "次の未完了タスク\n",
            )

            failures = KucGuardrails(root).agent_stop_policy_failures()

            self.assertEqual([], failures)

    def test_requires_agent_stop_hook_policy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)

            failures = KucGuardrails(root).agent_hook_policy_failures()

            self.assertEqual(4, len(failures))

    def test_accepts_agent_stop_hook_policy(self) -> None:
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
            write_text(root / "AGENTS.md", "repository hook\n")

            failures = KucGuardrails(root).agent_hook_policy_failures()

            self.assertEqual([], failures)

    def test_scoped_dispatch_preserves_full_consumer_contract(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / "Justfile"
            write_text(path, 'kuc-guardrails:\n    full) just kuc-guardrails-full ;;\nkuc-guardrails-full: consumer-app-contract\n')
            failures = KucGuardrails(root).release_readiness_recipe_failures()
            self.assertFalse(any("kuc-guardrails must depend on consumer-app-contract" in f for f in failures))
            write_text(path, 'kuc-guardrails:\n    full) just kuc-guardrails-full ;;\nkuc-guardrails-full:\n')
            failures = KucGuardrails(root).release_readiness_recipe_failures()
            self.assertTrue(any("kuc-guardrails must depend on consumer-app-contract" in f for f in failures))

    def test_requires_kuc_guardrails_to_run_release_readiness(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "Justfile",
                "kuc-guardrails: consumer-app-contract\n"
                "    python3 scripts/test_kuc_guardrails.py\n"
                "    python3 scripts/assert-kuc-guardrails.py\n",
            )

            failures = KucGuardrails(root).release_readiness_recipe_failures()

            self.assertEqual(11, len(failures))
