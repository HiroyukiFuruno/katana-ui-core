import re


class RegressionChecks:
    def storybook_panel_evidence_failures(self) -> list[str]:
        docs = self.guard_docs_source()
        required_tokens = (
            "storybook-panel-interaction-report.json",
            "story_selection",
            "theme_switch",
            "operation_sequence",
            "callback log",
            "target state id",
            "before / after summary",
        )
        return [
            f"storybook panel evidence missing token: {token}"
            for token in required_tokens
            if token not in docs
        ]

    def storybook_regression_recipe_failures(self) -> list[str]:
        justfile = self.root / "Justfile"
        if not justfile.exists():
            return ["Justfile: storybook-regression recipe is missing"]
        source = self.read(justfile)
        failures: list[str] = []
        if "storybook-manual-acceptance-smoke:" not in source:
            failures.append("Justfile: storybook-manual-acceptance-smoke recipe is missing")
        if "scripts/storybook_manual_acceptance_smoke.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-smoke must run the smoke script"
            )
        if "storybook-manual-acceptance-approval-template:" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-approval-template recipe is missing"
            )
        if "scripts/storybook_manual_acceptance_approval_template.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-approval-template must run the approval template script"
            )
        if "storybook-manual-acceptance-next:" not in source:
            failures.append("Justfile: storybook-manual-acceptance-next recipe is missing")
        if "scripts/storybook_manual_acceptance_next.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-next must run the next script"
            )
        if "storybook-manual-acceptance-status:" not in source:
            failures.append("Justfile: storybook-manual-acceptance-status recipe is missing")
        if "scripts/storybook_manual_acceptance_status.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-status must run the status script"
            )
        if "storybook-manual-acceptance-complete-next" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-complete-next recipe is missing"
            )
        if "scripts/storybook_manual_acceptance_complete_next.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-complete-next must run the complete-next script"
            )
        if "storybook-manual-acceptance-mark-approved" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-mark-approved recipe is missing"
            )
        if "scripts/storybook_manual_acceptance_mark_approved.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-mark-approved must run the mark-approved script"
            )
        if "storybook-manual-acceptance-approve page" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-approve recipe is missing"
            )
        if "scripts/storybook_manual_acceptance_approve.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-approve must run the approve script"
            )
        required_kuc_guardrail_tests = (
            "python3 scripts/test_next_storybook_page_change.py",
            "python3 scripts/test_storybook_manual_acceptance_queue.py",
            "python3 scripts/test_storybook_manual_acceptance_review.py",
            "python3 scripts/test_storybook_manual_acceptance_status.py",
            "python3 scripts/test_storybook_manual_acceptance_next.py",
            "python3 scripts/test_storybook_manual_acceptance_approval_template.py",
            "python3 scripts/test_storybook_manual_acceptance_complete_next.py",
            "python3 scripts/test_storybook_manual_acceptance_mark_approved.py",
            "python3 scripts/test_storybook_manual_acceptance_approve.py",
            "python3 scripts/test_storybook_manual_acceptance_smoke.py",
            "python3 scripts/test_storybook_manual_acceptance_final_gate.py",
            "python3 scripts/test_storybook_interaction_pending_only.py",
        )
        for command in required_kuc_guardrail_tests:
            if command not in source:
                failures.append(f"Justfile: kuc-guardrails must run {command}")
        if "storybook-manual-acceptance-final-gate:" not in source:
            failures.append("Justfile: storybook-manual-acceptance-final-gate recipe is missing")
        if "scripts/storybook_manual_acceptance_final_gate.py" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-final-gate must run the final gate"
            )
        if "storybook-kuc-dod-final:" not in source:
            failures.append("Justfile: storybook-kuc-dod-final recipe is missing")
        if not re.search(
            r"storybook-kuc-dod-final:.*storybook-manual-acceptance-final-gate.*storybook-interaction-smoke",
            source,
        ):
            failures.append(
                "Justfile: storybook-kuc-dod-final must require final gate and interaction smoke"
            )
        if "storybook-interaction-pending-only:" not in source:
            failures.append("Justfile: storybook-interaction-pending-only recipe is missing")
        if "scripts/storybook_interaction_pending_only.py" not in source:
            failures.append(
                "Justfile: storybook-interaction-pending-only must run the pending-only verifier"
            )
        pending_script = self.root / "scripts/storybook_interaction_pending_only.py"
        pending_test = self.root / "scripts/test_storybook_interaction_pending_only.py"
        if not pending_script.exists():
            failures.append(
                "scripts/storybook_interaction_pending_only.py: pending-only verifier is missing"
            )
        if not pending_test.exists():
            failures.append(
                "scripts/test_storybook_interaction_pending_only.py: pending-only verifier test is missing"
            )
        final_script = self.root / "scripts/storybook_manual_acceptance_final_gate.py"
        final_test = self.root / "scripts/test_storybook_manual_acceptance_final_gate.py"
        metadata_script = self.root / "scripts/storybook_manual_acceptance_metadata.py"
        if not final_script.exists():
            failures.append(
                "scripts/storybook_manual_acceptance_final_gate.py: manual acceptance final gate is missing"
            )
        if not final_test.exists():
            failures.append(
                "scripts/test_storybook_manual_acceptance_final_gate.py: manual acceptance final gate test is missing"
            )
        if not metadata_script.exists():
            failures.append(
                "scripts/storybook_manual_acceptance_metadata.py: manual acceptance metadata validator is missing"
            )
        if "--headless-interaction-audit" not in source:
            failures.append(
                "Justfile: storybook-manual-acceptance-smoke must regenerate live interaction audit"
            )
        regression_lines = [
            line.strip()
            for line in source.splitlines()
            if line.strip().startswith("storybook-regression:")
        ]
        if not regression_lines:
            failures.append("Justfile: storybook-regression recipe is missing")
        elif not any("storybook-manual-acceptance-smoke" in line for line in regression_lines):
            failures.append(
                "Justfile: storybook-regression must include storybook-manual-acceptance-smoke"
            )
        elif not any("storybook-interaction-pending-only" in line for line in regression_lines):
            failures.append(
                "Justfile: storybook-regression must include storybook-interaction-pending-only"
            )
        return failures
