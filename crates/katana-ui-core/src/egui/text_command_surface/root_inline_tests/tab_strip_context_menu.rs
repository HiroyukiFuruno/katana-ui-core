const GROUP_SWATCH_RED: u8 = 253;
const GROUP_SWATCH_GREEN: u8 = 211;
const GROUP_SWATCH_BLUE: u8 = 98;
const GROUP_SWATCH_ALPHA: u8 = 255;

#[path = "tab_strip_context_menu/context_menu_support.rs"]
mod context_menu_support;
use context_menu_support::{
    enter_key, group_popup_root, ime_preedit, ime_text, open_secondary_menu, tab_context_menu_root,
};

#[test]
fn tab_strip_context_menu_uses_secondary_input_accesskit_and_one_opaque_route()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::tab_strip_proposal_port::TabStripProposalOperationClass;
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = tab_context_menu_root(Rc::clone(&forwarded))?;
    let context = context_for_test();
    context.enable_accesskit();
    let (opened_platform, initial, opened) = open_secondary_menu(&context, &mut root)?;
    let (_, bounds, _disabled) = accesskit_button(&opened_platform, "閉じる ⭐️")?;
    assert!(context
        .layer_id_at(bounds.center())
        .is_some_and(|layer| layer.order == egui::Order::Foreground));
    assert_ne!(
        initial.evidence_composite.pixel_hash, opened.evidence_composite.pixel_hash,
        "the root artifact must include the actual foreground menu"
    );
    let _ = click_primary_action(&context, &mut root, bounds.center())?;
    assert!(bounds.width() > 0.0 && bounds.height() > 0.0);
    assert_eq!(
        &[TabStripProposalOperationClass::RequestClose],
        forwarded.borrow().as_slice(),
        "the menu must forward only the route table's opaque close proposal"
    );

    Ok(())
}

#[test]
fn group_popup_rasters_rename_and_projects_host_swatch_without_local_confirmation()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::tab_strip_proposal_port::TabStripProposalOperationClass;
    let forwarded = Rc::new(RefCell::new(Vec::new()));
    let mut root = group_popup_root(
        Rc::clone(&forwarded),
        (
            GROUP_SWATCH_RED,
            GROUP_SWATCH_GREEN,
            GROUP_SWATCH_BLUE,
            GROUP_SWATCH_ALPHA,
        ),
    )?;
    let context = context_for_test();
    context.enable_accesskit();
    let (opened_platform, _, opened) = open_secondary_menu(&context, &mut root)?;
    let input = accesskit_text_input(&opened_platform, "グループ名 ⭐️")?;
    assert!(input.width() > 0.0 && input.height() > 0.0);
    assert!(opened.evidence_composite.non_transparent_pixel_count > 0);
    let _ = click_primary_action(&context, &mut root, input.center())?;
    let _ = enter_key(&context, &mut root)?;
    assert!(
        forwarded.borrow().is_empty(),
        "an unchanged group name must not create a rename proposal"
    );
    let preedit = ime_preedit(&context, &mut root, "変更 ⭐️")?;
    assert_ne!(
        opened.evidence_composite.pixel_hash, preedit.evidence_composite.pixel_hash,
        "IME preedit must be platform-rastered in the foreground popup"
    );
    let _ = ime_text(&context, &mut root, "変更 ⭐️")?;
    let _ = enter_key(&context, &mut root)?;
    assert_eq!(
        &[TabStripProposalOperationClass::RenameGroup],
        forwarded.borrow().as_slice(),
        "rename must leave KUC only as its one-shot opaque group proposal"
    );

    Ok(())
}
