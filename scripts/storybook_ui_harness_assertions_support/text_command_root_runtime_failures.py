from __future__ import annotations
from guardrails.rust_source import read_module


class TextCommandRootRuntimeFailuresMethods:
    def text_command_root_runtime_failures(self) -> list[str]:
        required_tokens = {
            "crates/katana-ui-core-storybook/src/lib.rs": (
                "interactive_runtime_pages",
            ),
            "crates/katana-ui-core-storybook/src/requirements.rs": (
                '"text-command-root"',
            ),
            "crates/katana-ui-core-storybook/src/visual/window.rs": (
                "text_command_root_storybook::handles_page",
                "text_command_root_storybook::open_window",
            ),
            "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook.rs": (
                "TextCommandRootStorybookApp",
                "eframe::run_native",
                "EguiTextCommandSurfaceHostRoot",
                "EguiTextCommandSurfaceHostProjectionEncoder::token",
                "EguiTextCommandSurfaceRootFactory::default()",
                ".retain(token)",
                "root.show(ui)",
                ".forward_events_once(&mut forwarder)",
                "consumed_once: receipt.consumed_once()",
                "forwarder_calls: forwarder.calls",
                "if sequence.steps.len() < 9",
                "write_mp4",
                "decode_mp4",
                '"framemd5"',
                "decoded_frame_count != sequence.steps.len()",
                '"text-command-root-manifest.json"',
                "FullRootManifest::from_sequence",
                "event_receipt: EventReceiptEvidence",
                "frame_sequence_sha256",
                "decoder: DecoderEvidence",
                "encoder_capability_verified",
                "muxer_capability_verified",
            ),
            "crates/katana-ui-core/src/egui/text_command_surface/host_root/factory_api.rs": (
                "pub fn retain(",
            ),
            "crates/katana-ui-core/src/egui/text_command_surface/host_root/token_api.rs": (
                "pub fn token(",
            ),
            "crates/katana-ui-core/src/egui/text_command_surface/host_root/types.rs": (
                "pub struct EguiTextCommandSurfacePresentationToken",
                "pub struct EguiTextCommandSurfaceHostProjectionEncoder",
            ),
            "crates/katana-ui-core/tests/egui_host_root_facade_contract.rs": (
                "opaque_tokens_and_transport_have_no_clone_or_serialize_derives",
                "compatibility_types_are_hidden",
            ),
            "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook_tests.rs": (
                "full_root_storybook_uses_only_the_public_facade_root",
            ),
            "crates/katana-ui-core/tests/egui_text_command_root_contract.rs": (
                "root_event_batch_forwards_once_and_returns_a_closed_receipt",
                "assert!(receipt.consumed_once())",
            ),
        }
        failures: list[str] = []
        for path, tokens in required_tokens.items():
            source_path = self.root / path
            source = read_module(source_path) if source_path.exists() else ""
            if path.endswith("text_command_root_storybook.rs"):
                source = source.split("#[cfg(test)]", 1)[0]
            for token in tokens:
                if token not in source:
                    failures.append(
                        f"text-command-root: runtime contract missing `{token}` in {path}"
                    )
        return failures
