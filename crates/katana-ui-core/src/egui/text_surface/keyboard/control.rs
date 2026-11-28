//! macOSのControl文字キーを本文の移動キーへ正規化する。
pub(super) fn normalize_event(mut event: egui::Event, macos: bool) -> egui::Event {
    if let egui::Event::Key { key, modifiers, .. } = &mut event
        && macos
        && modifiers.ctrl
        && !modifiers.command
        && !modifiers.mac_cmd
        && !modifiers.alt
    {
        let navigation = match key {
            egui::Key::A => Some(egui::Key::Home),
            egui::Key::E => Some(egui::Key::End),
            egui::Key::P => Some(egui::Key::ArrowUp),
            egui::Key::N => Some(egui::Key::ArrowDown),
            egui::Key::B => Some(egui::Key::ArrowLeft),
            egui::Key::F => Some(egui::Key::ArrowRight),
            _ => None,
        };
        if let Some(navigation) = navigation {
            *key = navigation;
            /* WHY: Control+B/Fを単語移動と再解釈せず、Shiftによる選択拡張だけを維持する。 */
            modifiers.ctrl = false;
        }
    }
    event
}

#[cfg(test)]
mod tests {
    use super::normalize_event;

    #[test]
    fn only_mac_control_navigation_is_translated_and_shift_is_preserved() {
        for (source, target) in [
            (egui::Key::A, egui::Key::Home),
            (egui::Key::E, egui::Key::End),
            (egui::Key::P, egui::Key::ArrowUp),
            (egui::Key::N, egui::Key::ArrowDown),
            (egui::Key::B, egui::Key::ArrowLeft),
            (egui::Key::F, egui::Key::ArrowRight),
        ] {
            let event = key(
                source,
                egui::Modifiers {
                    ctrl: true,
                    shift: true,
                    ..egui::Modifiers::NONE
                },
            );
            assert_eq!(normalize_event(event.clone(), false), event);
            let normalized = normalize_event(event, true);
            assert!(
                matches!(normalized, egui::Event::Key { key, modifiers, physical_key: Some(physical), .. }
                if key == target && physical == source && modifiers.shift && !modifiers.ctrl)
            );
        }
    }

    #[test]
    fn command_alt_and_other_control_keys_are_not_reinterpreted() {
        for modifiers in [
            egui::Modifiers::COMMAND,
            egui::Modifiers {
                ctrl: true,
                alt: true,
                ..egui::Modifiers::NONE
            },
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..egui::Modifiers::NONE
            },
        ] {
            let event = key(egui::Key::A, modifiers);
            assert_eq!(normalize_event(event.clone(), true), event);
        }
        let event = key(egui::Key::Z, egui::Modifiers::CTRL);
        assert_eq!(normalize_event(event.clone(), true), event);
        let text = egui::Event::Text("日本語⭐️".into());
        assert_eq!(normalize_event(text.clone(), true), text);
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }
    }
}
