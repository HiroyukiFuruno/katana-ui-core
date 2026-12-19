import unittest
from pathlib import Path
from .fixtures import workflow_step


class PublishingTest(unittest.TestCase):
    def test_ffmpeg_is_installed_before_the_checks_that_use_real_video(self) -> None:
        root = Path(__file__).resolve().parents[2]
        ffmpeg_installer = (
            root / "scripts/ci/install-ffmpeg.sh"
        ).read_text(encoding="utf-8")
        preflight = (root / ".github/workflows/release-preflight.yml").read_text(
            encoding="utf-8"
        )
        release = (root / ".github/workflows/release.yml").read_text(
            encoding="utf-8"
        )
        test_and_build = (root / ".github/workflows/test-and-build.yml").read_text(
            encoding="utf-8"
        )

        self.assertIn(
            'KUC_APT_TIMEOUT_SECONDS=600 exec bash "${script_dir}/install-apt-packages.sh" ffmpeg',
            ffmpeg_installer,
        )
        self.assertEqual(
            workflow_step(test_and_build, "Install ffmpeg on Ubuntu"),
            "      - name: Install ffmpeg on Ubuntu\n"
            "        if: steps.reuse.outputs.reuse != 'true' && matrix.os == 'ubuntu-24.04'\n"
            "        run: bash scripts/ci/install-ffmpeg.sh",
        )
        self.assertLess(
            test_and_build.index("Install ffmpeg on Ubuntu"),
            test_and_build.index("Run tests"),
        )
        self.assertEqual(
            workflow_step(test_and_build, "Install ffmpeg on macOS"),
            "      - name: Install ffmpeg on macOS\n"
            "        if: steps.reuse.outputs.reuse != 'true' && matrix.os == 'macos-latest'\n"
            "        run: brew install ffmpeg",
        )
        self.assertLess(
            test_and_build.index("Install ffmpeg on macOS"),
            test_and_build.index("Run tests"),
        )
        self.assertEqual(
            workflow_step(test_and_build, "Install ffmpeg on Windows"),
            "      - name: Install ffmpeg on Windows\n"
            "        if: steps.reuse.outputs.reuse != 'true' && matrix.os == 'windows-latest'\n"
            "        run: choco install ffmpeg --yes --no-progress",
        )
        self.assertLess(
            test_and_build.index("Install ffmpeg on Windows"),
            test_and_build.index("Run tests"),
        )
        self.assertEqual(
            workflow_step(preflight, "Install headless display and ffmpeg"),
            "      - name: Install headless display and ffmpeg\n"
            "        run: bash scripts/ci/install-headless-display.sh --with-ffmpeg",
        )
        self.assertNotIn("Install ffmpeg for release check", preflight)
        self.assertLess(
            preflight.index("Install headless display and ffmpeg"),
            preflight.index("Quality gate"),
        )
        self.assertLess(
            preflight.index("Install headless display and ffmpeg"),
            preflight.index("Release check"),
        )
        self.assertNotIn("Install ffmpeg for release check", release)

    def test_release_publish_retry_uses_the_immutable_tag_publish_script(self) -> None:
        root = Path(__file__).resolve().parents[2]
        source = (root / ".github/workflows/release-publish-retry.yml").read_text(
            encoding="utf-8"
        )

        self.assertIn("cd release-source", source)
        self.assertIn(
            'bash scripts/release/publish-crates.sh "${{ inputs.version }}"', source
        )
        self.assertIn("Retry supports consolidated single-crate releases only", source)
        self.assertLess(
            source.index("Retry supports consolidated single-crate releases only"),
            source.index("Authenticate with crates.io"),
        )
        self.assertNotIn(
            "../release-tools/scripts/release/publish-crates.sh", source
        )

    def test_release_scope_guard_lists_only_katana_ui_core_as_public(self) -> None:
        root = Path(__file__).resolve().parents[2]
        source = (root / "scripts/release/verify-core-release-scope.sh").read_text(
            encoding="utf-8"
        )
        expected = "expected_publishable=$'katana-ui-core'"

        self.assertIn(expected, source)
        self.assertIn('p["publish"] != []', source)

    def test_full_guard_runs_the_full_guard_receipt_regression(self) -> None:
        root = Path(__file__).resolve().parents[2]
        justfile = (root / "Justfile").read_text(encoding="utf-8")
        full_guard = justfile.split("kuc-guardrails-full: consumer-app-contract", 1)[1].split("\n\n# Backward-compatible", 1)[0]
        self.assertIn("python3 scripts/hooks/test_full_guard_receipt.py", full_guard)
        self.assertIn("python3 scripts/test_release_check_targets.py", full_guard)
        self.assertIn("python3 scripts/test_split_gate_evidence.py", full_guard)
