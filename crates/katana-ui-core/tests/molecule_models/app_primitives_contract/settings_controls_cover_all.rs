use super::*;

#[test]
fn settings_controls_cover_all_typed_values_and_reject_mismatches() {
    let options = vec![SettingsControlOption::new("a", "Option A")];
    let mut controls = vec![
        SettingsControl::Toggle { checked: false },
        SettingsControl::Select {
            options: options.clone(),
            selected: "a".to_string(),
        },
        SettingsControl::Combo {
            options: options.clone(),
            query: "query".to_string(),
            selected: None,
        },
        SettingsControl::Input {
            value: "input".to_string(),
        },
        SettingsControl::TextArea {
            value: "text".to_string(),
        },
        SettingsControl::Number {
            value: 5,
            min: 0,
            max: 10,
        },
        SettingsControl::Chips {
            values: vec!["one".to_string()],
        },
        SettingsControl::Radio {
            options,
            selected: "a".to_string(),
        },
        SettingsControl::ColorPicker {
            color: SettingsValue::Color {
                red: 1,
                green: 2,
                blue: 3,
                alpha: 255,
            },
        },
        SettingsControl::custom(Text::new("Custom")),
    ];
    assert_eq!(
        vec![
            SettingsControlKind::Toggle,
            SettingsControlKind::Select,
            SettingsControlKind::Combo,
            SettingsControlKind::Input,
            SettingsControlKind::TextArea,
            SettingsControlKind::Number,
            SettingsControlKind::Chips,
            SettingsControlKind::Radio,
            SettingsControlKind::ColorPicker,
            SettingsControlKind::Custom,
        ],
        controls
            .iter()
            .map(SettingsControl::kind)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        SettingsValue::Text("query".to_string()),
        controls[2].value()
    );
    assert_eq!(
        vec![
            SettingsValue::Bool(false),
            SettingsValue::Text("a".to_string()),
            SettingsValue::Text("query".to_string()),
            SettingsValue::Text("input".to_string()),
            SettingsValue::Text("text".to_string()),
            SettingsValue::Number(5),
            SettingsValue::List(vec!["one".to_string()]),
            SettingsValue::Text("a".to_string()),
            SettingsValue::Color {
                red: 1,
                green: 2,
                blue: 3,
                alpha: 255,
            },
            SettingsValue::None,
        ],
        controls
            .iter()
            .map(SettingsControl::value)
            .collect::<Vec<_>>()
    );
    assert_eq!(SettingsValue::None, controls[9].value());

    let updates = [
        SettingsValue::Bool(true),
        SettingsValue::Text("b".to_string()),
        SettingsValue::Text("selected".to_string()),
        SettingsValue::Text("changed".to_string()),
        SettingsValue::Text("changed".to_string()),
        SettingsValue::Number(99),
        SettingsValue::List(vec!["two".to_string()]),
        SettingsValue::Text("b".to_string()),
        SettingsValue::Color {
            red: 4,
            green: 5,
            blue: 6,
            alpha: 255,
        },
    ];
    for (control, update) in controls.iter_mut().zip(updates) {
        assert!(control.set_value(update));
    }
    assert_eq!(SettingsValue::Number(10), controls[5].value());
    assert_eq!(
        SettingsValue::Text("selected".to_string()),
        controls[2].value()
    );
    assert!(!controls[0].set_value(SettingsValue::Text("invalid".to_string())));
}
