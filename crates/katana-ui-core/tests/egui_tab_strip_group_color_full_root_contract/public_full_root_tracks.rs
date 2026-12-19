use super::*;

#[test]
fn public_full_root_tracks_same_label_targets_color_updates_membership_and_regeneration() {
    let a_marker = RgbaColor::new(220, 40, 50, 180);
    let a_background = RgbaColor::new(80, 20, 30, 180);
    let a_collapsed = RgbaColor::new(60, 15, 25, 180);
    let a_member = RgbaColor::new(110, 25, 35, 180);
    let b_marker = RgbaColor::new(30, 140, 70, 200);
    let b_background = RgbaColor::new(20, 70, 40, 200);
    let b_collapsed = RgbaColor::new(15, 50, 30, 200);
    let b_member = RgbaColor::new(25, 95, 50, 200);
    let updated_a_marker = RgbaColor::new(230, 100, 20, 180);
    let regenerated_marker = RgbaColor::new(40, 80, 220, 210);
    let regenerated_background = RgbaColor::new(20, 35, 100, 210);
    let regenerated_collapsed = RgbaColor::new(15, 25, 70, 210);
    let regenerated_member = RgbaColor::new(25, 45, 150, 210);

    let mut root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(colored_lease(
            1,
            vec![
                colored_group(
                    b"target-a",
                    "Same",
                    (a_marker, a_background, a_collapsed, a_member),
                    false,
                    true,
                ),
                colored_group(
                    b"target-b",
                    "Same",
                    (b_marker, b_background, b_collapsed, b_member),
                    false,
                    true,
                ),
            ],
        ))
        .unwrap();
    let context = egui::Context::default();
    let initial = output(&context, &mut root);
    let body_colors = [
        a_marker,
        a_background,
        a_collapsed,
        a_member,
        b_marker,
        b_background,
        b_collapsed,
        b_member,
    ];
    let body_before = body_region(&initial, &body_colors);
    let a_rects = colored_rects(&initial, a_background);
    let b_rects = colored_rects(&initial, b_background);
    assert_eq!(a_rects.len(), 1);
    assert_eq!(b_rects.len(), 1);
    assert_ne!(
        a_rects[0], b_rects[0],
        "same labels retain distinct target regions"
    );
    assert_eq!(a_rects[0].width(), b_rects[0].width());
    assert!(contains_fill(&initial, a_member));
    assert!(contains_fill(&initial, b_member));
    assert!(contains_fill(&initial, a_marker));
    assert!(contains_fill(&initial, b_marker));

    root.synchronize_with_lease(colored_lease(
        2,
        vec![
            colored_group(
                b"target-a",
                "Same",
                (updated_a_marker, a_background, a_collapsed, a_member),
                false,
                true,
            ),
            colored_group(
                b"target-b",
                "Same",
                (b_marker, b_background, b_collapsed, b_member),
                true,
                true,
            ),
        ],
    ))
    .unwrap();
    let collapsed = output(&context, &mut root);
    assert_eq!(body_before, body_region(&collapsed, &body_colors));
    assert!(contains_fill(&collapsed, updated_a_marker));
    assert!(!contains_fill(&collapsed, a_marker));
    assert!(contains_fill(&collapsed, b_collapsed));
    assert!(!contains_fill(&collapsed, b_member));
    assert_eq!(colored_rects(&collapsed, b_collapsed).len(), 1);
    assert_eq!(colored_rects(&collapsed, a_background), a_rects);
    assert_eq!(colored_rects(&collapsed, b_background).len(), 0);

    root.synchronize_with_lease(colored_lease(
        3,
        vec![
            colored_group(
                b"target-a",
                "Same",
                (updated_a_marker, a_background, a_collapsed, a_member),
                false,
                true,
            ),
            colored_group(
                b"target-b",
                "Same",
                (b_marker, b_background, b_collapsed, b_member),
                false,
                false,
            ),
        ],
    ))
    .unwrap();
    let reopened = output(&context, &mut root);
    assert!(contains_fill(&reopened, b_background));
    assert!(!contains_fill(&reopened, b_member));
    assert!(contains_fill(&reopened, a_member));

    root.synchronize_with_lease(colored_lease(
        4,
        vec![
            colored_group(
                b"target-a",
                "Same",
                (updated_a_marker, a_background, a_collapsed, a_member),
                false,
                true,
            ),
            colored_group(
                b"target-c-regenerated",
                "Same",
                (
                    regenerated_marker,
                    regenerated_background,
                    regenerated_collapsed,
                    regenerated_member,
                ),
                false,
                true,
            ),
        ],
    ))
    .unwrap();
    let regenerated = output(&context, &mut root);
    assert!(!contains_fill(&regenerated, b_marker));
    assert!(contains_fill(&regenerated, regenerated_marker));
    assert!(contains_fill(&regenerated, regenerated_background));
    assert!(contains_fill(&regenerated, regenerated_member));
    assert!(contains_fill(&regenerated, a_member));
}
