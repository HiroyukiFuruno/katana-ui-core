use super::*;

fn page_wheel(pages: f32, point: egui::Pos2) -> Vec<egui::Event> {
    wheel_with_unit(pages, egui::MouseWheelUnit::Page, point)
}

#[test]
fn point_line_and_page_wheel_units_scale_inside_the_preview() {
    let point = egui::pos2(50.0, 50.0);
    let point_context = egui::Context::default();
    let line_context = egui::Context::default();
    let page_context = egui::Context::default();

    assert_eq!(
        frame(&point_context, &lease(500), wheel(-24.0, point))
            .expect("point wheel scroll")
            .offset,
        24.0
    );
    assert_eq!(
        frame(&line_context, &lease(500), line_wheel(-1.0, point))
            .expect("line wheel scroll")
            .offset,
        ACCESSIBLE_SCROLL_STEP
    );
    assert_eq!(
        frame(&page_context, &lease(500), page_wheel(-1.0, point))
            .expect("page wheel scroll")
            .offset,
        100.0
    );
}
