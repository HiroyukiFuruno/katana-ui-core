struct EguiTextSurfaceForTest;

fn key_press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn accesskit_button(
    output: &egui::FullOutput,
    label: &str,
) -> Result<(egui::accesskit::NodeId, egui::Rect, bool), String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(node_id, node)| {
                (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                    .then(|| {
                        node.bounds().map(|bounds| {
                            (
                                *node_id,
                                egui::Rect::from_min_max(
                                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                                ),
                                node.is_disabled(),
                            )
                        })
                    })
                    .flatten()
            })
        })
        .ok_or_else(|| format!("current frame lacks AccessKit button: {label}"))
}

fn accesskit_text_input(output: &egui::FullOutput, label: &str) -> Result<egui::Rect, String> {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update.nodes.iter().find_map(|(_, node)| {
                (node.role() == egui::accesskit::Role::TextInput && node.label() == Some(label))
                    .then(|| {
                        node.bounds().map(|bounds| {
                            egui::Rect::from_min_max(
                                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                            )
                        })
                    })
                    .flatten()
            })
        })
        .ok_or_else(|| format!("current frame lacks AccessKit text input: {label}"))
}

fn search_strip() -> CommandChromeSearchStrip {
    let text = |label: &str| CommandChromeText::new(label, label, label);
    CommandChromeSearchStrip::new(
        SearchControlStrip::new("検索")
            .query("検索語")
            .replace_mode(crate::molecule::structured::ReplaceMode::Visible)
            .replace_value("置換語")
            .result_position(2, Some(0)),
        SearchControlStrings {
            strip: text("検索"),
            query: text("検索語"),
            replace: text("置換"),
            match_case: text("大文字小文字"),
            whole_word: text("単語"),
            use_regex: text("正規表現"),
            previous: text("前へ"),
            next: text("次へ"),
            replace_one: text("置換"),
            replace_all: text("すべて置換"),
            close: text("閉じる"),
            result_summary: SearchResultSummaryTemplate {
                empty: "検索結果なし".into(),
                zero_results: "0".into(),
                single_result: "1".into(),
                indexed_result: "{active} / {count}".into(),
                count_results: "{count}".into(),
            },
        },
    )
}

#[path = "support_helpers/render_surface_input.rs"]
mod render_surface_input;
use render_surface_input::{
    accesskit_click, click_primary_action, context_for_test, pointer_button, render,
    render_with_input, render_with_input_at_size, render_with_platform_output,
    secondary_pointer_button, selected_surface,
};
