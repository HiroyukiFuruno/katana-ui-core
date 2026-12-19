from __future__ import annotations
import json
from pathlib import Path
from .acceptance_checks_for import acceptance_checks_for
from .manifest import (
    command_for,
    dependency_layer_for,
    depends_on_for,
    evidence_contract_for,
    manual_acceptance_order_for,
    required_operations_for,
)


def acceptance_observations_for(page: str) -> list[str]:
    if page == "text":
        return [
            "Drag creates a visible text selection highlight",
            "Copy exports selected text",
            "Zero-distance drag does not create a selection action, highlight, or copy payload",
        ]
    if page == "checkbox":
        return [
            "row click toggles the checked mark and state together",
            "row 0 and row 1 pointer clicks can leave both checkbox rows checked at the same time",
            "keyboard activation toggles the checked mark and state together",
            "second keyboard activation toggles the checked mark and state back off together",
            "keyboard activation mutates the focused secondary row without changing the primary row",
            "toggle and reset controls mutate checked state and rendered mark through the same public action path",
            "focus renders a visible focus state",
            "hover renders without repeatedly firing click events",
            "hover does not increment action_count, emit checkbox_toggle, or mutate checked state",
            "hover feedback follows the actual checkbox row under the pointer",
            "disabled preset blocks focus and keyboard checked mutation while preserving the mark",
            "disabled preset blocks pointer checked mutation while preserving the mark",
            "Storybook runtime overlay does not draw clicked labels over core checkbox controls",
            "checkbox control row keeps bottom padding inside the component frame",
            "disabled clicked snapshot path does not bypass window interaction disabled blocking",
            "disabled preset mutes checkbox control button labels instead of presenting enabled controls",
            "disabled preset does not show enabled hover feedback",
            "checked preset reports current checked state in preview and Inspector instead of idle/false state",
            "disabled preset reports current disabled state in preview and Inspector instead of idle state",
            "disabled focus and keyboard block preserve disabled=true state metadata",
            "focus preset reports current focus state in preview and Inspector instead of idle/false state",
            "state read preserves checked=true, disabled=true, and focused=true current public state metadata instead of replacing it with before/after history labels",
            "initial snapshot keeps idle state visible and does not render a no-op before/after transition as operation history",
            "focus preset keeps checkbox row labels visibly rendered",
            "focus preset renders a focus ring on the active row only",
            "Inspector settings rows label binary-choice mutations as option values instead of current state values",
            "checkbox mark, row, and status spacing meet the modern binary-choice layout contract",
            "checked glyph uses the core accent-foreground theme token through VisualPalette instead of a Storybook-only fixed literal",
            "clicked snapshot keeps preview status and Inspector state/action/event consistent",
        ]
    if page == "progress-bar":
        return [
            "preview click advances meter from 65% to 82%",
            "meter advances from 65% to 82%",
            "meter cycles back to 0% after max",
            "indeterminate segment visibly moves on timed tick",
        ]
    if page == "tooltip":
        return [
            "preview trigger opens the tooltip surface",
            "hover opens the tooltip surface without repeated event spam",
            "hover leave closes the tooltip surface without a click-like replacement event",
            "focus opens the tooltip surface through the core focus path",
            "window-level hover clear closes an open tooltip when the pointer leaves the window",
            "hover bubble remains inside the preview component and visually covers the anchor center",
        ]
    if page == "modal":
        return [
            "preview action changes the modal open/closed surface",
            "Escape closes the modal through the core modal action",
            "closed modal state removes backdrop/dialog/native/close surfaces from the preview",
            "Escape after a closed modal is ignored without emitting another close event",
            "focus operation enters the modal focus trap",
        ]
    if page == "tree-view":
        return [
            "row click toggles or selects a tree item",
            "keyboard selection updates the selected item",
            "focus targets the tree row",
            "hover targets the tree row without repeated event spam",
            "context menu opens on a tree row",
            "clicking after scroll keeps the visible tree offset instead of jumping to the top",
        ]
    return [f"{page} manually accepted"]


def minimum_observation_frames_for(page: str) -> int:
    return {
        "progress-bar": 48,
    }.get(page, 1)


def smoke_command_for(page: str) -> str:
    return (
        "rtk cargo run --release -p katana-ui-core-storybook --bin "
        "katana-ui-core-storybook --locked -- --open-window "
        f"{minimum_observation_frames_for(page)} {page}"
    )


def write_verified_manifest_and_ledger(
    root: Path,
    pages: tuple[str, ...] = (
        "text",
        "checkbox",
        "progress-bar",
        "tooltip",
        "modal",
        "tree-view",
    ),
) -> tuple[Path, Path]:
    manifest = root / "manifest.json"
    ledger = root / "ledger.md"
    manifest.write_text(
        json.dumps(
            {
                "ui": [
                    {
                        "page": page,
                        "audit_status": "verified",
                        "manual_acceptance_order": manual_acceptance_order_for(page),
                        "depends_on": depends_on_for(page),
                        "dependency_layer": dependency_layer_for(page),
                        "required_operations": required_operations_for(page),
                        "command": command_for(page),
                        "smoke_command": smoke_command_for(page),
                        "minimum_observation_frames": minimum_observation_frames_for(page),
                        "acceptance_checks": acceptance_checks_for(page),
                        "acceptance_observations": acceptance_observations_for(page),
                        "acceptance_evidence_contract": evidence_contract_for(page),
                        "gaps": [],
                    }
                    for page in pages
                ]
            }
        ),
        encoding="utf-8",
    )
    ledger.write_text(
        "| No | UI | 不足 | あるべき姿 | 設計/階層監査観点 | 現判定 |\n"
        + "\n".join(
            f"| {index} | {page} | Storybook ユーザー確認済み。 | ok | ok | 実証済み |"
            for index, page in enumerate(pages, start=1)
        )
        + "\n",
        encoding="utf-8",
    )
    return manifest, ledger
