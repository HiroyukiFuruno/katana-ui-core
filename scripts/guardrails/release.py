

class ReleaseChecks:
    def agent_stop_policy_failures(self) -> list[str]:
        agents = self.root / "AGENTS.md"
        if not agents.exists():
            return ["AGENTS.md: runner stop policy is missing"]

        source = self.read(agents)
        required_tokens = (
            "## runner 停止条件",
            "v0.1.0 release readiness が未達",
            "ローカル保存（commit）",
            "停止理由にしない",
            "push confirmation required",
            "release confirmation required",
            "destructive operation confirmation required",
            "次の未完了タスク",
        )
        return [
            f"agent runner stop policy missing token: {token}"
            for token in required_tokens
            if token not in source
        ]

    def agent_hook_policy_failures(self) -> list[str]:
        hook = self.root / ".githooks/pre-commit"
        push_hook = self.root / ".githooks/pre-push"
        installer = self.root / "scripts/install-git-hooks.sh"
        agents = self.root / "AGENTS.md"
        missing_files = [
            path for path in (hook, push_hook, installer, agents) if not path.exists()
        ]
        if missing_files:
            return [
                f"{self.relative(path)}: agent stop hook policy file is missing"
                for path in missing_files
            ]

        combined = "\n".join(
            self.read(path) for path in (hook, push_hook, installer, agents)
        )
        required_tokens = (
            "core.hooksPath .githooks",
            "just kuc-guardrails",
            "fix-and-continue",
            "KUC_PUSH_CONFIRMED",
            "push confirmation required",
            "release confirmation required",
            "destructive operation confirmation required",
            "ユーザー確認で止まらず",
        )
        failures = [
            f"agent stop hook policy missing token: {token}"
            for token in required_tokens
            if token not in combined
        ]
        forbidden_tokens = ("commit confirmation required",)
        failures.extend(
            f"local commit must not be a stop reason: {token}"
            for token in forbidden_tokens
            if token in combined
        )
        return failures

    def release_readiness_recipe_failures(self) -> list[str]:
        justfile = self.root / "Justfile"
        if not justfile.exists():
            return ["Justfile: kuc-guardrails release readiness recipe is missing"]

        source = self.read(justfile)
        if "kuc-guardrails:" not in source:
            return ["Justfile: kuc-guardrails recipe is missing"]

        lines = [line.strip() for line in source.splitlines()]
        has_consumer_contract_recipe = "consumer-app-contract:" in source
        has_integration_recipe = "integration-test: consumer-app-contract" in source
        has_e2e_recipe = "e2e-test:" in source and "storybook-requirement-gate.sh" in source
        has_smoke_recipe = "smoke-test: storybook-smoke storybook-interaction-smoke" in source
        has_consumer_app_test = any("test -p kuc-consumer-app --locked" in line for line in lines)
        generic_app_tests = (
            "--test generic_rust_app_contract --locked",
            "--test generic_rust_app_layout_contract --locked",
            "--test generic_rust_app_action_contract --locked",
        )
        missing_generic_app_tests = [
            target
            for target in generic_app_tests
            if not any(f"test -p katana-ui-core {target}" in line for line in lines)
        ]
        has_consumer_guardrail_dependency = any(
            line.startswith("kuc-guardrails:") and "consumer-app-contract" in line
            for line in lines
        ) or (
            'full) just kuc-guardrails-full' in source
            and any(line.startswith("kuc-guardrails-full:") and "consumer-app-contract" in line for line in lines)
        )
        has_consumer_release_dependency = any(
            line.startswith("release-readiness-check:")
            and "integration-test" in line
            and "e2e-test" in line
            and "smoke-test" in line
            for line in lines
        )
        has_self_test = any(
            "scripts/assert-kuc-release-readiness.py --self-test" in line
            for line in lines
        )
        has_runtime_check = any(
            line.endswith("scripts/assert-kuc-release-readiness.py")
            and "--self-test" not in line
            for line in lines
        )
        failures: list[str] = []
        if not has_consumer_contract_recipe:
            failures.append("Justfile: consumer app contract recipe is missing")
        if not has_integration_recipe:
            failures.append("Justfile: integration-test must depend on consumer-app-contract")
        if not has_e2e_recipe:
            failures.append("Justfile: e2e-test must run storybook-requirement-gate")
        if not has_smoke_recipe:
            failures.append(
                "Justfile: smoke-test must cover storybook-smoke and storybook-interaction-smoke"
            )
        if not has_consumer_app_test:
            failures.append("Justfile: consumer app contract must run kuc-consumer-app tests")
        failures.extend(
            f"Justfile: consumer app contract must run generic_app tests {target}"
            for target in missing_generic_app_tests
        )
        if not has_consumer_guardrail_dependency:
            failures.append("Justfile: kuc-guardrails must depend on consumer-app-contract")
        if not has_consumer_release_dependency:
            failures.append(
                "Justfile: release-readiness-check must depend on integration-test, e2e-test, and smoke-test"
            )
        if not has_self_test:
            failures.append(
                "Justfile: kuc-guardrails must run release readiness guard self-test"
            )
        if not has_runtime_check:
            failures.append(
                "Justfile: kuc-guardrails must run release readiness guard runtime check"
            )
        return failures
