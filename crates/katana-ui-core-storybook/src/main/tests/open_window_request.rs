use super::*;

#[test]
fn open_window_request_accepts_frame_count_and_page() {
    let args = args(&["bin", "--open-window", "12", "progress-bar"]);
    let request = open_window_request(&args);
    assert!(matches!(
        request,
        Ok(request)
            if request.frames == 12
                && request.page == Some("progress-bar")
                && request.preset_index.is_none()
    ));
}

#[test]
fn open_window_request_accepts_page_without_frame_count() {
    let args = args(&["bin", "--open-window", "progress-bar"]);
    let request = open_window_request(&args);
    assert!(matches!(
        request,
        Ok(request)
            if request.frames == DEFAULT_WINDOW_FRAMES
                && request.page == Some("progress-bar")
                && request.preset_index.is_none()
    ));
}

#[test]
fn open_window_request_accepts_page_frame_count_and_preset() {
    let args = args(&[
        "bin",
        "--open-window",
        "12",
        "progress-bar",
        "--preset",
        "4",
    ]);
    let request = open_window_request(&args);
    assert!(matches!(
        request,
        Ok(request)
            if request.frames == 12
                && request.page == Some("progress-bar")
                && request.preset_index == Some(4)
    ));
}

#[test]
fn open_window_request_accepts_preset_without_frame_count() {
    let args = args(&["bin", "--open-window", "progress-bar", "--preset", "4"]);
    let request = open_window_request(&args);
    assert!(matches!(
        request,
        Ok(request)
            if request.frames == DEFAULT_WINDOW_FRAMES
                && request.page == Some("progress-bar")
                && request.preset_index == Some(4)
    ));
}

#[test]
fn open_window_request_keeps_default_frames_without_page() {
    let args = args(&["bin", "--open-window"]);
    let request = open_window_request(&args);
    assert!(matches!(
        request,
        Ok(request)
            if request.frames == DEFAULT_WINDOW_FRAMES
                && request.page.is_none()
                && request.preset_index.is_none()
    ));
}

#[test]
fn open_window_request_rejects_invalid_page_preset_and_extra_arguments() {
    for (values, expected) in [
        (
            vec!["bin", "--open-window", "unknown"],
            "unknown Storybook page",
        ),
        (
            vec!["bin", "--open-window", "1", "unknown"],
            "unknown Storybook page",
        ),
        (
            vec!["bin", "--open-window", "--preset"],
            "missing value for --preset",
        ),
        (
            vec!["bin", "--open-window", "--preset", "bad"],
            "invalid --preset value",
        ),
        (
            vec!["bin", "--open-window", "button", "extra"],
            "unexpected --open-window argument",
        ),
    ] {
        let result = open_window_request(&args(&values));
        assert!(matches!(result, Err(error) if error.contains(expected)));
    }
}

#[test]
fn open_window_and_modal_commands_are_headless_through_injected_openers() {
    let window_args = args(&["bin", "--open-window", "3", "button", "--preset", "2"]);
    assert!(
        open_window_with(&window_args, |frames, page, preset| {
            assert_eq!((3, "button", Some(2)), (frames, page, preset));
            Ok(())
        })
        .is_ok()
    );
    assert_eq!(
        Err("failed to open storybook window: unavailable".to_string()),
        open_window_with(&window_args, |_, _, _| Err("unavailable".to_string()))
    );

    let modal_args = args(&["bin", "--open-modal-window", "4"]);
    assert!(
        open_modal_window_with(&modal_args, |frames| {
            assert_eq!(4, frames);
            Ok(window_run(frames))
        })
        .is_ok()
    );
    assert_eq!(
        Err("failed to open storybook modal window: unavailable".to_string()),
        open_modal_window_with(&modal_args, |_| Err("unavailable".to_string()))
    );
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires an X11 display such as the strict coverage Xvfb session"]
fn native_xvfb_cli_wrappers_open_main_and_modal_windows() -> Result<(), String> {
    open_window(&args(&["bin", "--open-window", "1", "button"]))?;
    open_modal_window(&args(&["bin", "--open-modal-window", "1"]))?;
    Ok(())
}

pub(super) fn window_run(frames: usize) -> StorybookWindowRun {
    StorybookWindowRun {
        frames,
        modal_window_opened: true,
        same_display: true,
        frontmost: true,
        state_reflected: true,
        overlay_rendered: true,
    }
}

pub(super) fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}
