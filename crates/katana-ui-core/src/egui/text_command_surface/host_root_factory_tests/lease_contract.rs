use super::*;

use crate::egui::text_command_surface::EguiTextCommandSurfaceChild;

const DUPLICATE_FAMILY_WIDTH: f32 = 1280.0;

const DUPLICATE_FAMILY_HEIGHT: f32 = 720.0;

const PREVIEW_SPLIT_RATIO_PERCENT: u8 = 50;

#[test]
fn synchronize_with_lease_removes_an_omitted_source_address_projection() {
    let style = TextCommandSurfaceStyle::standard().expect("standard style");
    let target = b"source-address-removal-target";
    let mut root = retained_source_address_root(target, style.clone());
    let source_address = SourceAddressProjectionLease::new(SourceAddressStrip::new(
        SourceAddressPresentation::new("source-address", "show source address", "accessibility"),
    ));
    let with_source = EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(
            2,
            target,
            presentation(),
            style.clone(),
        )
        .expect("source-address lease token"),
        |_context| Ok(None),
    )
    .with_source_address(source_address);
    root.synchronize_with_lease(with_source)
        .expect("source-address lease synchronizes");

    let context = egui::Context::default();
    assert!(
        render_children(&context, &mut root).contains(&EguiTextCommandSurfaceChild::SourceAddress)
    );

    let without_source = EguiTextCommandSurfaceHostProjectionLease::new(
        EguiTextCommandSurfaceHostProjectionEncoder::token(3, target, presentation(), style)
            .expect("source-address removal lease token"),
        |_context| Ok(None),
    );
    root.synchronize_with_lease(without_source)
        .expect("lease without source-address synchronizes");
    assert!(
        !render_children(&context, &mut root).contains(&EguiTextCommandSurfaceChild::SourceAddress),
        "a lease omitting source-address must detach the previous strip"
    );
}

fn retained_source_address_root(
    target: &[u8],
    style: TextCommandSurfaceStyle,
) -> EguiTextCommandSurfaceHostRoot {
    EguiTextCommandSurfaceRootFactory::new()
        .retain(
            EguiTextCommandSurfaceHostProjectionEncoder::token(1, target, presentation(), style)
                .expect("initial token"),
        )
        .expect("retain initial root")
}

fn render_children(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
) -> Vec<EguiTextCommandSurfaceChild> {
    let mut output = None;
    let mut platform_output = context.run_ui(RawInput::default(), |ui| {
        output = Some(root.show_output_for_test(ui))
    });
    platform_output.textures_delta.clear();
    output
        .expect("root renders")
        .expect("root output")
        .artifact_order()
        .to_vec()
}

#[path = "lease_contract/router_lease_duplicate.rs"]
mod router_lease_duplicate;
