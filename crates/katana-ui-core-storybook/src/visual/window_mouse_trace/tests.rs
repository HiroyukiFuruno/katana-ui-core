const SELECTION_END_X: usize = 3;
const SELECTION_END_Y: usize = 4;
use super::*;
use crate::visual::screen_state::StorybookScreenState;
use std::fs;

struct FakeWindow {
    mouse_pos: Option<(f32, f32)>,
    size: (usize, usize),
    left_down: bool,
}

impl MouseTraceWindow for FakeWindow {
    fn mouse_pos(&self) -> Option<(f32, f32)> {
        self.mouse_pos
    }

    fn size(&self) -> (usize, usize) {
        self.size
    }

    fn left_down(&self) -> bool {
        self.left_down
    }
}

#[test]
fn mouse_trace_writes_structured_json_for_present_and_missing_pointer() -> std::io::Result<()> {
    let output = std::env::temp_dir().join(format!(
        "katana-ui-core-mouse-trace-{}.jsonl",
        std::process::id()
    ));
    let output_string = output.to_string_lossy().into_owned();
    let state = trace_state();
    let present = FakeWindow {
        mouse_pos: Some((12.25, 34.75)),
        size: (800, 600),
        left_down: true,
    };
    let missing = FakeWindow {
        mouse_pos: None,
        size: (320, 240),
        left_down: false,
    };

    record_to_optional_path(&present, &state, 7, Some(&output_string));
    record_to_optional_path(&missing, &state, 8, Some(&output_string));
    record_to_optional_path(&present, &state, 9, None);
    record(&present, &state, 10);

    let lines = fs::read_to_string(&output)?;
    let records = lines
        .lines()
        .map(serde_json::from_str::<serde_json::Value>)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["frame"], 7);
    assert_eq!(records[0]["x"], 12.2);
    assert_eq!(records[0]["left_down"], true);
    assert_eq!(records[0]["text_selection_active"], true);
    assert_eq!(records[1]["x"], serde_json::Value::Null);
    assert_eq!(records[1]["y"], serde_json::Value::Null);
    fs::remove_file(output)?;
    Ok(())
}

fn trace_state() -> StorybookWindowState {
    StorybookWindowState {
        selected_page: "progress-bar",
        preset_index: 1,
        text_selection_start: Some((1, 2)),
        text_selection_end: Some((SELECTION_END_X, SELECTION_END_Y)),
        clipboard_text: "a\"b\\c\n".to_string(),
        screen_state: StorybookScreenState {
            last_action: "action\"",
            last_event: "event\\",
            state_label: "line\nnext",
            last_setting: "tab\tvalue",
            last_setting_value: "return\rvalue",
            ..StorybookScreenState::default()
        },
        ..StorybookWindowState::default()
    }
}

#[test]
fn headless_mouse_trace_runtime_report_passes() {
    assert!(runtime_report().passed());
}

#[test]
fn mouse_trace_ignores_unwritable_target_and_escapes_control_characters() {
    let window = FakeWindow {
        mouse_pos: None,
        size: (1, 1),
        left_down: false,
    };
    record_to_optional_path(
        &window,
        &StorybookWindowState::default(),
        0,
        Some(std::env::temp_dir().to_string_lossy().as_ref()),
    );
    assert_eq!(escape_json("\"\\\n\r\tplain"), "\\\"\\\\\\n\\r\\tplain");
}
