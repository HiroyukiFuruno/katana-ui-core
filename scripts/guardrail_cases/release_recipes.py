import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class ReleaseRecipesTest(unittest.TestCase):
    def test_requires_release_readiness_runtime_check_not_only_self_test(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "Justfile",
                "consumer-app-contract:\n"
                "    cargo test -p kuc-consumer-app --locked\n"
                "    cargo test -p katana-ui-core --test generic_rust_app_contract --locked\n"
                "    cargo test -p katana-ui-core --test generic_rust_app_layout_contract --locked\n"
                "    cargo test -p katana-ui-core --test generic_rust_app_action_contract --locked\n"
                "integration-test: consumer-app-contract\n"
                "e2e-test:\n"
                "    bash scripts/storybook-requirement-gate.sh\n"
                "smoke-test: storybook-smoke storybook-interaction-smoke\n"
                "kuc-guardrails: consumer-app-contract\n"
                "    python3 scripts/test_kuc_guardrails.py\n"
                "    python3 scripts/assert-kuc-release-readiness.py --self-test\n"
                "    python3 scripts/assert-kuc-guardrails.py\n"
                "release-readiness-check: integration-test e2e-test smoke-test\n",
            )

            failures = KucGuardrails(root).release_readiness_recipe_failures()

            self.assertEqual(1, len(failures))
            self.assertIn("runtime check", failures[0])

    def test_accepts_kuc_guardrails_release_readiness_recipe(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "Justfile",
                "consumer-app-contract:\n"
                "    cargo test -p kuc-consumer-app --locked\n"
                "    cargo test -p katana-ui-core --test generic_rust_app_contract --locked\n"
                "    cargo test -p katana-ui-core --test generic_rust_app_layout_contract --locked\n"
                "    cargo test -p katana-ui-core --test generic_rust_app_action_contract --locked\n"
                "integration-test: consumer-app-contract\n"
                "e2e-test:\n"
                "    bash scripts/storybook-requirement-gate.sh\n"
                "smoke-test: storybook-smoke storybook-interaction-smoke\n"
                "kuc-guardrails: consumer-app-contract\n"
                "    python3 scripts/test_kuc_guardrails.py\n"
                "    python3 scripts/assert-kuc-release-readiness.py --self-test\n"
                "    python3 scripts/assert-kuc-release-readiness.py\n"
                "    python3 scripts/assert-kuc-guardrails.py\n"
                "release-readiness-check: integration-test e2e-test smoke-test\n",
            )

            failures = KucGuardrails(root).release_readiness_recipe_failures()

            self.assertEqual([], failures)
