from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_final_gate import (
    APPROVAL_LOG_PATH,
    EVIDENCE_PATH,
    manual_acceptance_final_gate_failures,
)
from .acceptance_checks_for import acceptance_checks_for
from .acceptance_observations_for import acceptance_observations_for, write_verified_manifest_and_ledger
from .approval_entry import write_final_approval_and_evidence


class RejectsTooltipManualAcceptanceWithoutHoverGeometryCheckMethods:
    def test_rejects_tooltip_manual_acceptance_without_hover_geometry_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            tooltip = next(entry for entry in payload["ui"] if entry["page"] == "tooltip")
            tooltip["acceptance_checks"] = [
                "preview_click",
                "tooltip_anchor_hover_open",
                "tooltip_hover_idempotent",
                "tooltip_hover_leave_close",
                "tooltip_idle_bubble_hidden_until_hover",
                "tooltip_focus_open",
                "tooltip_window_hover_clear_close",
            ]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "tooltip: manifest acceptance_checks must match manual acceptance contract: preview_click, tooltip_anchor_hover_open, tooltip_hover_idempotent, tooltip_hover_leave_close, tooltip_idle_bubble_hidden_until_hover, tooltip_focus_open, tooltip_window_hover_clear_close, tooltip_hover_bubble_geometry",
                failures,
            )

    def test_rejects_checkbox_manual_acceptance_without_snapshot_state_consistency_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in payload["ui"] if entry["page"] == "checkbox")
            checkbox["acceptance_checks"] = acceptance_checks_for("checkbox")[:-1]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: manifest acceptance_checks must match manual acceptance contract: row_click, checkbox_pointer_checks_both_rows, checkbox_keyboard_toggle, checkbox_keyboard_toggle_off, checkbox_keyboard_focused_secondary_row, checkbox_control_toggle_reset, checkbox_focus, preview_hover, checkbox_hover_no_click_event, checkbox_hover_secondary_row, disabled_focus_keyboard_block, checkbox_disabled_pointer_block, checkbox_no_runtime_overlay_over_controls, checkbox_controls_bottom_padding, checkbox_disabled_snapshot_click_block, checkbox_disabled_controls_are_muted, checkbox_disabled_hover_is_muted, checkbox_checked_preset_state_consistency, checkbox_disabled_preset_state_consistency, checkbox_focus_preset_state_consistency, checkbox_checked_state_read_preserves_checked_state_metadata, checkbox_disabled_state_read_control_is_blocked, checkbox_focus_state_read_preserves_focus_state_metadata, checkbox_initial_snapshot_state_consistency, checkbox_focus_labels_visible, checkbox_focus_single_active_row, checkbox_inspector_options_are_labeled, checkbox_modern_spacing, checkbox_snapshot_state_consistency",
                failures,
            )

    def test_rejects_checkbox_manual_acceptance_without_glyph_state_observation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            checkbox = next(entry for entry in payload["ui"] if entry["page"] == "checkbox")
            checkbox["acceptance_observations"] = acceptance_observations_for("checkbox")[:-1]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "checkbox: manifest acceptance_observations must match manual acceptance contract: row click toggles the checked mark and state together; row 0 and row 1 pointer clicks can leave both checkbox rows checked at the same time; keyboard activation toggles the checked mark and state together; second keyboard activation toggles the checked mark and state back off together; keyboard activation mutates the focused secondary row without changing the primary row; toggle and reset controls mutate checked state and rendered mark through the same public action path; focus renders a visible focus state; hover renders without repeatedly firing click events; hover does not increment action_count, emit checkbox_toggle, or mutate checked state; hover feedback follows the actual checkbox row under the pointer; disabled preset blocks focus and keyboard checked mutation while preserving the mark; disabled preset blocks pointer checked mutation while preserving the mark; Storybook runtime overlay does not draw clicked labels over core checkbox controls; checkbox control row keeps bottom padding inside the component frame; disabled clicked snapshot path does not bypass window interaction disabled blocking; disabled preset mutes checkbox control button labels instead of presenting enabled controls; disabled preset does not show enabled hover feedback; checked preset reports current checked state in preview and Inspector instead of idle/false state; disabled preset reports current disabled state in preview and Inspector instead of idle state; disabled focus and keyboard block preserve disabled=true state metadata; focus preset reports current focus state in preview and Inspector instead of idle/false state; state read preserves checked=true, disabled=true, and focused=true current public state metadata instead of replacing it with before/after history labels; initial snapshot keeps idle state visible and does not render a no-op before/after transition as operation history; focus preset keeps checkbox row labels visibly rendered; focus preset renders a focus ring on the active row only; Inspector settings rows label binary-choice mutations as option values instead of current state values; checkbox mark, row, and status spacing meet the modern binary-choice layout contract; checked glyph uses the core accent-foreground theme token through VisualPalette instead of a Storybook-only fixed literal; clicked snapshot keeps preview status and Inspector state/action/event consistent",
                failures,
            )

    def test_rejects_modal_manual_acceptance_without_focus_trap_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            modal = next(entry for entry in payload["ui"] if entry["page"] == "modal")
            modal["acceptance_checks"] = [
                "preview_click",
                "modal_keyboard_escape",
                "modal_escape_removes_surface",
                "modal_escape_after_close_idempotent",
            ]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "modal: manifest acceptance_checks must match manual acceptance contract: preview_click, modal_keyboard_escape, modal_escape_removes_surface, modal_escape_after_close_idempotent, modal_focus_trap",
                failures,
            )

    def test_rejects_tree_view_manual_acceptance_without_scroll_retention_check(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest, ledger = write_verified_manifest_and_ledger(root)
            payload = json.loads(manifest.read_text(encoding="utf-8"))
            tree = next(entry for entry in payload["ui"] if entry["page"] == "tree-view")
            tree["acceptance_checks"] = [
                "preview_click",
                "tree_keyboard_select",
                "tree_focus_item",
                "tree_hover_item",
                "tree_view_context_menu",
            ]
            manifest.write_text(json.dumps(payload), encoding="utf-8")
            approval, evidence = write_final_approval_and_evidence(root)

            failures = manual_acceptance_final_gate_failures(
                manifest,
                ledger,
                approval,
                evidence,
            )

            self.assertIn(
                "tree-view: manifest acceptance_checks must match manual acceptance contract: preview_click, tree_keyboard_select, tree_focus_item, tree_hover_item, tree_view_context_menu, tree_scroll_retained",
                failures,
            )
