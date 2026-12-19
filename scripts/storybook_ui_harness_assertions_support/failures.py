from __future__ import annotations
import json
from guardrails.rust_source import read_module
from storybook_ui_harness_interaction_assertions import StorybookUiInteractionHarness
from storybook_ui_harness_ledger import StorybookUiHarnessLedger
from storybook_ui_harness_manifest import StorybookUiHarnessManifest


class FailuresMethods:
    def failures(self) -> list[str]:
        required = self.sources.required_pages()
        interactive_runtime_pages = self.sources.interactive_runtime_pages()
        preset_counts = self.sources.preset_counts()
        option_pages = self.sources.option_pages()
        option_counts = self.sources.option_counts()
        menu_pages = self.sources.menu_pages()
        leaf_changes = self.sources.leaf_changes()
        leaf_statuses = self.sources.leaf_statuses()
        dedicated_pages = self.sources.dedicated_pages()
        priority_order = self.sources.priority_order()
        failures: list[str] = []
        failures.extend(self.missing_presets(required, preset_counts))
        failures.extend(self.missing_options(required, option_pages))
        failures.extend(self.low_option_counts(required, option_pages, option_counts))
        failures.extend(self.low_preset_counts(required, preset_counts))
        failures.extend(
            self.option_preset_count_failures(
                required, option_pages, option_counts, preset_counts
            )
        )
        failures.extend(self.menu_mismatch_failures(required, menu_pages))
        failures.extend(self.leaf_change_failures(menu_pages, leaf_changes))
        failures.extend(self.dedicated_page_failures(leaf_statuses, dedicated_pages))
        failures.extend(self.split_summary_count_failures(leaf_statuses))
        failures.extend(self.priority_order_failures(menu_pages, leaf_changes, priority_order))
        failures.extend(
            self.interactive_runtime_page_failures(
                interactive_runtime_pages,
                menu_pages,
                preset_counts,
            )
        )
        failures.extend(StorybookUiInteractionHarness(self.root).failures())
        failures.extend(self.text_input_runtime_state_failures())
        failures.extend(self.text_area_runtime_state_failures())
        failures.extend(self.preset_tab_label_layout_failures())
        failures.extend(self.public_option_contract_failures())
        failures.extend(self.manual_acceptance_queue_failures())
        failures.extend(StorybookUiHarnessLedger(self.root).failures())
        failures.extend(StorybookUiHarnessManifest(self.root, required).failures())
        if "storybook_ui_option_contract::settings_rows_for" not in self.sources.read(
            "crates/katana-ui-core-storybook/src/visual/inspector_rows.rs"
        ):
            failures.append("Inspector settings must render Storybook UI option contract rows")
        return failures

    def interactive_runtime_page_failures(
        self,
        runtime_pages: list[str],
        menu_pages: list[str],
        preset_counts: dict[str, int],
    ) -> list[str]:
        failures: list[str] = []
        manifest_pages = self.interaction_manifest_pages()
        for page in runtime_pages:
            if page in menu_pages:
                failures.append(f"{page}: interactive runtime page must not appear in the Canvas menu")
            if page in preset_counts:
                failures.append(
                    f"{page}: interactive runtime page must not use Canvas preset labels"
                )
            if page in manifest_pages:
                failures.append(
                    f"{page}: interactive runtime page must not appear in the Canvas manifest"
                )
            runtime_contracts = {
                "command-chrome": self.command_chrome_runtime_failures,
                "text-command-root": self.text_command_root_runtime_failures,
            }
            contract = runtime_contracts.get(page)
            if contract is None:
                failures.append(f"{page}: interactive runtime page has no strict runtime contract")
                continue
            failures.extend(contract())
        return failures

    def interaction_manifest_pages(self) -> set[str]:
        manifest = self.root / "docs/storybook-77ui-interaction-manifest.json"
        if not manifest.exists():
            return set()
        try:
            payload = json.loads(manifest.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            return set()
        entries = payload.get("ui") if isinstance(payload, dict) else None
        if not isinstance(entries, list):
            return set()
        return {
            page
            for entry in entries
            if isinstance(entry, dict)
            if isinstance((page := entry.get("page")), str)
        }

    def command_chrome_runtime_failures(self) -> list[str]:
        required_tokens = {
            "crates/katana-ui-core-storybook/src/lib.rs": ("interactive_runtime_pages",),
            "crates/katana-ui-core-storybook/src/visual/window.rs": (
                "command_chrome_runtime::handles_page",
                "command_chrome_runtime::open_window",
            ),
            "crates/katana-ui-core-storybook/src/visual/command_chrome_runtime.rs": (
                "CommandChromeStorybookApp",
                "eframe::run_native",
            ),
            "crates/katana-ui-core-storybook/src/visual/command_chrome_app.rs": (
                "CommandChromeStorybookApp",
                "CommandChromeSurface",
            ),
            "crates/katana-ui-core-storybook/src/visual/command_chrome_surface.rs": (
                "show_command_chrome",
                "EguiCommandChromeAdapter",
            ),
            "crates/katana-ui-core-storybook/src/visual/command_chrome_script.rs": (
                "run_scripted_sequence",
            ),
        }
        failures: list[str] = []
        for path, tokens in required_tokens.items():
            source_path = self.root / path
            source = read_module(source_path) if source_path.exists() else ""
            for token in tokens:
                if token not in source:
                    failures.append(f"command-chrome: runtime contract missing `{token}` in {path}")
        visual_root = self.root / "crates/katana-ui-core-storybook/src/visual"
        # The adapter's ArtifactCanvasBounds is an actual-frame fact, not a
        # Storybook canvas renderer. Reject renderer/fallback implementations.
        forbidden = ("egui::Canvas", "minifb", "fallback", "StorybookFallbackRenderer")
        for path in sorted(visual_root.glob("command_chrome_*.rs")):
            source = read_module(path)
            for token in forbidden:
                if token in source:
                    failures.append(
                        f"command-chrome: runtime source must not contain `{token}`: {path.relative_to(self.root)}"
                    )
        return failures
