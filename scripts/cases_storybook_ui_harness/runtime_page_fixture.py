from pathlib import Path
from .text import write_text


def write_runtime_page_fixture(root: Path, complete: bool = False) -> None:
    write_text(
        root / "crates/katana-ui-core-storybook/src/requirements.rs",
        'const CANVAS_REQUIRED_PAGES: &[&str] = &["text", "button"];\n'
        'const INTERACTIVE_RUNTIME_PAGES: &[&str] = &["command-chrome"];\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/lib.rs",
        "StorybookRoutes::default_routes(); interactive_runtime_pages();\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/window.rs",
        "command_chrome_runtime::handles_page(selected_page);\n"
        + ("command_chrome_runtime::open_window(frames);\n" if complete else ""),
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/command_chrome_runtime.rs",
        "CommandChromeStorybookApp; eframe::run_native;\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/command_chrome_app.rs",
        "CommandChromeStorybookApp; CommandChromeSurface;\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/command_chrome_surface.rs",
        "show_command_chrome; "
        + ("EguiCommandChromeAdapter;\n" if complete else ""),
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/command_chrome_script.rs",
        "run_scripted_sequence;\n",
    )


def write_text_command_root_runtime_fixture(
    root: Path, missing_token: str | None = None
) -> None:
    write_text(
        root / "crates/katana-ui-core-storybook/src/requirements.rs",
        'const CANVAS_REQUIRED_PAGES: &[&str] = &["text", "button"];\n'
        'const INTERACTIVE_RUNTIME_PAGES: &[&str] = &["text-command-root"];\n',
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/lib.rs",
        "StorybookRoutes::default_routes(); interactive_runtime_pages();\n",
    )
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/window.rs",
        "text_command_root_storybook::handles_page(selected_page);\n"
        "text_command_root_storybook::open_window(frames);\n",
    )
    source = """
struct TextCommandRootStorybookApp;
eframe::run_native;
EguiTextCommandSurfaceHostRoot;
let token = EguiTextCommandSurfaceHostProjectionEncoder::token(...);
EguiTextCommandSurfaceRootFactory::default().retain(token);
root.show(ui);
.forward_events_once(&mut forwarder);
consumed_once: receipt.consumed_once(),
forwarder_calls: forwarder.calls,
if sequence.steps.len() < 9 {
write_mp4;
decode_mp4;
"framemd5";
decoded_frame_count != sequence.steps.len();
let manifest_path = output_dir.join("text-command-root-manifest.json");
FullRootManifest::from_sequence;
event_receipt: EventReceiptEvidence;
frame_sequence_sha256;
decoder: DecoderEvidence;
encoder_capability_verified;
muxer_capability_verified;
""".strip()
    core_contract = (
        "opaque_tokens_and_transport_have_no_clone_or_serialize_derives\n"
        "compatibility_types_are_hidden\n"
    )
    storybook_contract = "full_root_storybook_uses_only_the_public_facade_root\n"
    if missing_token is not None:
        source = source.replace(missing_token, "", 1)
        core_contract = core_contract.replace(missing_token, "", 1)
        storybook_contract = storybook_contract.replace(missing_token, "", 1)
    write_text(
        root / "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook.rs",
        source,
    )
    write_text(
        root / "crates/katana-ui-core/src/egui/text_command_surface/host_root/factory_api.rs",
        "pub fn retain(\n",
    )
    write_text(
        root / "crates/katana-ui-core/src/egui/text_command_surface/host_root/token_api.rs",
        "pub fn token(\n",
    )
    write_text(
        root / "crates/katana-ui-core/src/egui/text_command_surface/host_root/types.rs",
        "pub struct EguiTextCommandSurfacePresentationToken;\n"
        "pub struct EguiTextCommandSurfaceHostProjectionEncoder;\n",
    )
    write_text(
        root / "crates/katana-ui-core/tests/egui_host_root_facade_contract.rs",
        core_contract,
    )
    write_text(
        root
        / "crates/katana-ui-core-storybook/src/visual/text_command_root_storybook_tests.rs",
        storybook_contract,
    )
    write_text(
        root / "crates/katana-ui-core/tests/egui_text_command_root_contract.rs",
        "root_event_batch_forwards_once_and_returns_a_closed_receipt\n"
        "assert!(receipt.consumed_once())\n",
    )


def minimal_manifest_evidence(page: str) -> str:
    if page == "text":
        return (
            '"minimal test fixture",'
            '"interactive_page_text_does_not_start_display_text_selection",'
            '"live_audit_covers_text_selection_and_copy_for_text_page_only"'
        )
    return '"minimal test fixture"'
