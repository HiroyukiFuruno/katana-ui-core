import tempfile
import unittest
from pathlib import Path
from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class ReleaseWorkflowTest(unittest.TestCase):
    def test_rejects_storybook_private_artifact_compositor(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(
                root / "crates/katana-ui-core/src/egui/artifact_compositor.rs",
                "mod artifact_compositor_types;\n"
                "mod artifact_compositor_paint;\n"
                "pub struct ArtifactCompositor;\n"
                "impl ArtifactCompositor { pub fn compose() {} }\n",
            )
            write_text(
                root / "crates/katana-ui-core-storybook/src/visual/text_surface_artifact.rs",
                "fn blend_texture() {}\n",
            )

            failures = KucGuardrails(root).artifact_compositor_boundary_failures()

            self.assertTrue(
                any("ArtifactCompositor::compose" in failure for failure in failures), failures
            )
            self.assertTrue(
                any("blend_texture(" in failure for failure in failures), failures
            )

    def test_release_publish_script_publishes_only_katana_ui_core(self) -> None:
        root = Path(__file__).resolve().parents[2]
        source = (root / "scripts/release/publish-crates.sh").read_text(encoding="utf-8")
        self.assertIn("  katana-ui-core\n", source)
        self.assertNotIn("katana-ui-core-egui-adapter", source)
        self.assertNotIn("katana-ui-core-svg-raster", source)
        self.assertNotIn("katana-ui-core-text-raster", source)
        self.assertIn('wait_until_available "${package}"', source)
        self.assertIn('cargo publish -p "${package}" --locked', source)
        self.assertNotIn("--token", source)

    def test_release_workflows_use_short_lived_crates_io_oidc_tokens(self) -> None:
        root = Path(__file__).resolve().parents[2]
        workflow_paths = [
            root / ".github/workflows/release.yml",
            root / ".github/workflows/release-publish-retry.yml",
        ]
        auth_action = (
            "rust-lang/crates-io-auth-action@"
            "3268eb413133e2960fa4ae0e963ca76380c54cd9"
        )

        for workflow_path in workflow_paths:
            with self.subTest(workflow=workflow_path.name):
                source = workflow_path.read_text(encoding="utf-8")

                self.assertIn("id-token: write", source)
                self.assertIn(auth_action, source)
                self.assertIn(
                    "CARGO_REGISTRY_TOKEN: ${{ steps.crates_io_auth.outputs.token }}",
                    source,
                )
                self.assertNotIn("secrets.CARGO_REGISTRY_TOKEN", source)

    def test_release_workflow_checks_out_the_gate_sha(self) -> None:
        root = Path(__file__).resolve().parents[2]
        source = (root / ".github/workflows/release.yml").read_text(encoding="utf-8")

        self.assertIn("ref: ${{ github.sha }}", source)
        self.assertNotIn("github.event.pull_request.base.ref || github.ref", source)
        self.assertIn('--sha "${GITHUB_SHA}"', source)
        self.assertIn('--expected-sha "${GITHUB_SHA}"', source)
