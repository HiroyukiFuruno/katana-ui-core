from __future__ import annotations
import json
import tempfile
from pathlib import Path
from storybook_manual_acceptance_queue import format_queue_entry, manual_acceptance_queue
from .pending_entry import pending_entry


class ManifestPendingEntriesRequireDependencyMetadataMethods:
    def test_manifest_pending_entries_require_dependency_metadata(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            manifest.write_text(
                json.dumps({"ui": [pending_entry("text", None, "", None)]}),
                encoding="utf-8",
            )

            with self.assertRaisesRegex(ValueError, "manual_acceptance_order"):
                manual_acceptance_queue(manifest)

    def test_manifest_pending_entries_reject_verified_status(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            entry = pending_entry("text", 10, "foundation-text", [])
            entry["audit_status"] = "verified"
            manifest.write_text(json.dumps({"ui": [entry]}), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "audit_status"):
                manual_acceptance_queue(manifest)

    def test_manifest_pending_entries_require_positive_minimum_observation_frames(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            entry = pending_entry("text", 10, "foundation-text", [])
            entry["minimum_observation_frames"] = 0
            manifest.write_text(json.dumps({"ui": [entry]}), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "minimum_observation_frames"):
                manual_acceptance_queue(manifest)

    def test_manifest_pending_entries_require_strict_acceptance_checks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            entry = pending_entry("text", 10, "foundation-text", [])
            entry["acceptance_checks"] = ["text_drag_selection", "", 42]
            manifest.write_text(json.dumps({"ui": [entry]}), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "acceptance_checks"):
                manual_acceptance_queue(manifest)

    def test_manifest_pending_entries_reject_duplicate_acceptance_checks(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            entry = pending_entry("text", 10, "foundation-text", [])
            entry["acceptance_checks"] = ["text_drag_selection", "text_drag_selection"]
            manifest.write_text(json.dumps({"ui": [entry]}), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "acceptance_checks"):
                manual_acceptance_queue(manifest)

    def test_manifest_pending_entries_require_strict_acceptance_observations(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            entry = pending_entry("text", 10, "foundation-text", [])
            entry["acceptance_observations"] = ["drag text", "", 42]
            manifest.write_text(json.dumps({"ui": [entry]}), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "acceptance_observations"):
                manual_acceptance_queue(manifest)

    def test_manifest_pending_entries_reject_duplicate_required_operations(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            manifest = root / "manifest.json"
            entry = pending_entry("text", 10, "foundation-text", [])
            entry["required_operations"] = ["pointer", "pointer"]
            manifest.write_text(json.dumps({"ui": [entry]}), encoding="utf-8")

            with self.assertRaisesRegex(ValueError, "required_operations"):
                manual_acceptance_queue(manifest)

    def test_checked_in_manifest_has_no_release_blocking_manual_acceptance_queue(self) -> None:
        manifest_path = Path("docs/storybook-77ui-interaction-manifest.json")
        queue = manual_acceptance_queue(manifest_path)

        self.assertEqual([], [entry["page"] for entry in queue])

        payload = json.loads(manifest_path.read_text(encoding="utf-8"))
        entries = {
            entry["page"]: entry
            for entry in payload["ui"]
            if entry["page"] in {"text", "checkbox", "progress-bar", "tooltip", "modal", "tree-view"}
        }
        self.assertEqual(
            {
                "text": (10, []),
                "checkbox": (20, ["text"]),
                "progress-bar": (30, ["text"]),
                "tooltip": (40, ["text", "checkbox"]),
                "modal": (50, ["text", "checkbox", "tooltip"]),
                "tree-view": (60, ["text", "checkbox"]),
            },
            {
                page: (entry["manual_acceptance_order"], entry["depends_on"])
                for page, entry in entries.items()
            },
        )
