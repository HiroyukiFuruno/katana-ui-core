class LiveHarnessChecks:
    def storybook_live_harness_dor_failures(self) -> list[str]:
        doc = self.root / "docs/storybook-live-harness-dor.md"
        if not doc.exists():
            return ["docs/storybook-live-harness-dor.md: Storybook live harness DoR is missing"]
        smoke = self.root / "scripts/storybook-interaction-smoke.sh"
        source = self.read(doc)
        required_tokens = (
            "解析レーン",
            "実作業レーン",
            "`storybook-interaction-smoke`",
            "interaction smoke として未成立",
            "checkbox / radio",
            "native window 経路",
            "screenshot を完了根拠にする",
        )
        failures = [
            f"{self.relative(doc)}: missing DoR token `{token}`"
            for token in required_tokens
            if token not in source
        ]
        if not smoke.exists():
            failures.append("scripts/storybook-interaction-smoke.sh: interaction smoke is missing")
            return failures
        smoke_source = self.read(smoke)
        smoke_tokens = (
            "--headless-interaction-audit",
            "storybook-live-interaction-audit.json",
            "checkbox_changed=true",
            "radio_changed=true",
            "body_pixel_diff",
        )
        failures.extend(
            f"{self.relative(smoke)}: missing live interaction smoke token `{token}`"
            for token in smoke_tokens
            if token not in smoke_source
        )
        return failures

    def visual_fallback_policy_failures(self) -> list[str]:
        docs = self.guard_docs_source()
        required_tokens = (
            "required_ui_fallbacks=0",
            "generic `node` fallback",
            "完了根拠にしない",
        )
        return [
            f"visual fallback policy missing token: {token}"
            for token in required_tokens
            if token not in docs
        ]

    def storybook_reflection_audit_policy_failures(self) -> list[str]:
        justfile = self.root / "Justfile"
        docs = self.guard_docs_source()
        if not justfile.exists():
            return ["Justfile: storybook reflection audit recipe is missing"]
        justfile_source = self.read(justfile)
        checks = (
            (justfile_source, "storybook-reflection-audit:", "Justfile"),
            (
                justfile_source,
                "scripts/assert-storybook-reflection-audit.py --strict",
                "Justfile",
            ),
            (
                justfile_source,
                "scripts/test_storybook_reflection_audit.py",
                "Justfile",
            ),
            (docs, "just storybook-reflection-audit", "guard docs"),
            (docs, "missing-*", "guard docs"),
            (docs, "page 固有 surface", "guard docs"),
        )
        return [
            f"{label}: storybook reflection audit missing token: {token}"
            for source, token, label in checks
            if token not in source
        ]
