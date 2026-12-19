from __future__ import annotations
from guardrails.python_source import read_support
from pathlib import Path
from storybook_manual_acceptance_queue import manual_acceptance_queue


class ManualAcceptanceQueueFailuresMethods:
    def manual_acceptance_queue_failures(self) -> list[str]:
        script = self.root / "scripts/storybook_manual_acceptance_queue.py"
        test = self.root / "scripts/test_storybook_manual_acceptance_queue.py"
        smoke = self.root / "scripts/storybook_manual_acceptance_smoke.py"
        smoke_test = self.root / "scripts/test_storybook_manual_acceptance_smoke.py"
        failures: list[str] = []
        if not script.exists():
            failures.append("manual acceptance queue script is missing")
        if not test.exists():
            failures.append("manual acceptance queue test is missing")
        if not smoke.exists():
            failures.append("manual acceptance smoke script is missing")
        elif not self.manual_acceptance_smoke_writes_evidence(smoke):
            failures.append(
                "manual acceptance smoke must write storybook-manual-acceptance-evidence.json"
            )
        if not smoke_test.exists():
            failures.append("manual acceptance smoke test is missing")
        justfile_path = self.root / "Justfile"
        if not justfile_path.exists():
            failures.append("Justfile: storybook-manual-acceptance-smoke recipe is missing")
        else:
            justfile = self.sources.read("Justfile")
            if "storybook-manual-acceptance-smoke:" not in justfile:
                failures.append("Justfile: storybook-manual-acceptance-smoke recipe is missing")
            if "scripts/storybook_manual_acceptance_smoke.py" not in justfile:
                failures.append(
                    "Justfile: storybook-manual-acceptance-smoke must run the smoke script"
                )
            if "--headless-interaction-audit" not in justfile:
                failures.append(
                    "Justfile: storybook-manual-acceptance-smoke must regenerate live interaction audit"
                )
            regression_lines = [
                line.strip()
                for line in justfile.splitlines()
                if line.strip().startswith("storybook-regression:")
            ]
            if not any("storybook-manual-acceptance-smoke" in line for line in regression_lines):
                failures.append(
                    "Justfile: storybook-regression must include storybook-manual-acceptance-smoke"
                )
        manifest = self.root / "docs/storybook-77ui-interaction-manifest.json"
        if manifest.exists():
            try:
                queue = manual_acceptance_queue(manifest)
            except ValueError as error:
                failures.append(str(error))
                queue = []
            for entry in queue:
                page = entry.get("page")
                command = entry.get("command")
                if not isinstance(page, str) or f"--open-window {page}" not in str(command):
                    failures.append(f"{page}: manual acceptance queue command is invalid")
                    continue
                smoke_command = str(entry.get("smoke_command"))
                expected_smoke_suffix = f"--open-window {entry.get('minimum_observation_frames')} {page}"
                if expected_smoke_suffix not in smoke_command:
                    failures.append(
                        f"{page}: manual acceptance smoke command must include `{expected_smoke_suffix}`"
                    )
                observations = entry.get("acceptance_observations")
                if not isinstance(observations, list) or not observations:
                    failures.append(
                        f"{page}: manual acceptance queue must include observation checklist"
                    )
                if page == "text":
                    checks = entry.get("acceptance_checks")
                    if not isinstance(checks, list) or "text_drag_selection" not in checks:
                        failures.append(
                            "text: manual acceptance queue must include text_drag_selection"
                        )
                    if not isinstance(checks, list) or "text_keyboard_copy" not in checks:
                        failures.append(
                            "text: manual acceptance queue must include text_keyboard_copy"
                        )
                    if (
                        not isinstance(checks, list)
                        or "text_zero_distance_drag_no_selection" not in checks
                    ):
                        failures.append(
                            "text: manual acceptance queue must include text_zero_distance_drag_no_selection"
                        )
                if page == "progress-bar":
                    if "--open-window 48 progress-bar" not in smoke_command:
                        failures.append(
                            "progress-bar: manual acceptance queue smoke command must open 48 frames"
                        )
                    if entry.get("minimum_observation_frames") != 48:
                        failures.append(
                            "progress-bar: manual acceptance queue must require 48 observation frames"
                        )
                    checks = entry.get("acceptance_checks")
                    if not isinstance(checks, list) or "progress_preview_click" not in checks:
                        failures.append(
                            "progress-bar: manual acceptance queue must include progress_preview_click"
                        )
                    if not isinstance(checks, list) or "progress_timed_cycle" not in checks:
                        failures.append(
                            "progress-bar: manual acceptance queue must include progress_timed_cycle"
                        )
                    if (
                        not isinstance(checks, list)
                        or "progress_indeterminate_segment_motion" not in checks
                    ):
                        failures.append(
                            "progress-bar: manual acceptance queue must include progress_indeterminate_segment_motion"
                        )
        return failures

    def manual_acceptance_smoke_writes_evidence(self, smoke: Path) -> bool:
        source = read_support(smoke, "storybook_manual_acceptance_smoke_support")
        return (
            "storybook-manual-acceptance-evidence.json" in source
            and "manual_acceptance_evidence_report" in source
            and "write_evidence_report" in source
            and '"command": entry.get("command")' in source
            and '"smoke_command": entry.get("smoke_command")' in source
            and '"minimum_observation_frames": entry.get("minimum_observation_frames")'
            in source
        )

    @staticmethod
    def menu_mismatch_failures(required: list[str], menu_pages: list[str]) -> list[str]:
        required_set = set(required)
        menu_set = set(menu_pages)
        failures = [
            f"{page}: required page missing from Storybook menu"
            for page in sorted(required_set - menu_set)
        ]
        failures.extend(
            f"{page}: Storybook menu page missing from requirements.rs"
            for page in sorted(menu_set - required_set)
        )
        return failures
