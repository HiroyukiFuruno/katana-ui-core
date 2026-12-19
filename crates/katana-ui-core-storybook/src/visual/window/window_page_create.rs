use super::{
    Canvas, Duration, MAIN_WINDOW_TITLE, MODAL_WINDOW_TITLE, StorybookRuntimeReport,
    StorybookRuntimeWindow, StorybookVisual, StorybookVisualError, StorybookWindowRun,
    StorybookWindowRuntime, Window, command_chrome_runtime, main_window_options, modal,
    modal_window_options, render, render_frame_for_scale, run_single_window, run_window_pair,
    storybook_scale_factor, text_command_root_storybook, text_surface_runtime, thread,
    window_height_for_canvas, window_modal_plan, window_state_for_selected_page_and_preset,
    window_width_for_canvas,
};
#[cfg(test)]
use crate::visual::window_interaction::StorybookWindowState;

impl StorybookVisual {
    pub fn open_window(self, frames: usize) -> Result<(), StorybookVisualError> {
        self.open_window_for_page(frames, crate::DEFAULT_STORYBOOK_PAGE)
    }

    pub fn open_window_for_page(
        self,
        frames: usize,
        selected_page: &'static str,
    ) -> Result<(), StorybookVisualError> {
        self.open_window_for_page_and_preset(frames, selected_page, None)
    }

    pub fn open_window_for_page_and_preset(
        self,
        frames: usize,
        selected_page: &'static str,
        preset_index: Option<usize>,
    ) -> Result<(), StorybookVisualError> {
        match window_runtime_for_page(selected_page) {
            StorybookWindowRuntime::TextCommandRoot => {
                return text_command_root_storybook::open_window(frames)
                    .map_err(StorybookVisualError::Eframe);
            }
            StorybookWindowRuntime::CommandChrome => {
                return command_chrome_runtime::open_window(frames)
                    .map_err(StorybookVisualError::Eframe);
            }
            StorybookWindowRuntime::TextSurface => {
                return text_surface_runtime::open_window(frames)
                    .map_err(StorybookVisualError::Eframe);
            }
            StorybookWindowRuntime::Canvas => {}
        }
        let state = window_state_for_selected_page_and_preset(selected_page, preset_index);
        let mut renderer = render::StorybookFrameRenderer::new();
        let frame = render_frame_for_scale(&mut renderer, &state, storybook_scale_factor());
        let mut window = create_main_window(MAIN_WINDOW_TITLE, &frame)?;
        run_single_window(&mut window, &mut renderer, frame, frames, state)?;
        Ok(())
    }

    pub fn open_modal_window(
        self,
        frames: usize,
    ) -> Result<StorybookWindowRun, StorybookVisualError> {
        let runtime = self.runtime_report();
        let main_frame = render::render_storybook_canvas();
        let modal_frame = modal::render_modal_canvas();
        let mut main = create_window(MAIN_WINDOW_TITLE, &main_frame)?;
        main.update_with_buffer(main_frame.pixels(), main_frame.width(), main_frame.height())?;
        let plan = window_modal_plan::from_main_window(&main, &main_frame, &modal_frame)?;
        let mut modal_window = create_window(MODAL_WINDOW_TITLE, &modal_frame)?;
        modal_window.set_position(plan.position.x as isize, plan.position.y as isize);
        modal_window.topmost(plan.frontmost);
        let pair_result = run_window_pair(
            &mut main,
            &main_frame,
            &mut modal_window,
            &modal_frame,
            frames,
        );
        finish_modal_window_run(
            pair_result,
            frames,
            plan.same_display,
            plan.frontmost,
            runtime,
        )
    }

    #[must_use]
    pub fn runtime_report(self) -> StorybookRuntimeReport {
        let plan = window_modal_plan::sample();
        StorybookRuntimeReport {
            state_reflected: modal::state_reflected_after_operation(),
            overlay_rendered: modal::overlay_rendered(),
            modal_plan_same_display: plan.as_ref().map(|it| it.same_display).unwrap_or(false),
            modal_plan_frontmost: plan.as_ref().map(|it| it.frontmost).unwrap_or(false),
        }
    }
}

pub(super) fn finish_modal_window_run(
    pair_result: Result<(), minifb::Error>,
    frames: usize,
    same_display: bool,
    frontmost: bool,
    runtime: StorybookRuntimeReport,
) -> Result<StorybookWindowRun, StorybookVisualError> {
    pair_result?;
    Ok(StorybookWindowRun {
        frames,
        modal_window_opened: true,
        same_display,
        frontmost,
        state_reflected: runtime.state_reflected,
        overlay_rendered: runtime.overlay_rendered,
    })
}

pub(super) fn window_runtime_for_page(selected_page: &str) -> StorybookWindowRuntime {
    if text_command_root_storybook::handles_page(selected_page) {
        return StorybookWindowRuntime::TextCommandRoot;
    }
    if command_chrome_runtime::handles_page(selected_page) {
        return StorybookWindowRuntime::CommandChrome;
    }
    if text_surface_runtime::handles_page(selected_page) {
        return StorybookWindowRuntime::TextSurface;
    }
    StorybookWindowRuntime::Canvas
}

pub(super) fn create_window(title: &str, frame: &Canvas) -> Result<Window, minifb::Error> {
    let options = if title == MAIN_WINDOW_TITLE {
        main_window_options()
    } else {
        modal_window_options()
    };
    Window::new(title, frame.width(), frame.height(), options)
}

pub(super) fn create_main_window(title: &str, frame: &Canvas) -> Result<Window, minifb::Error> {
    let options = main_window_options();
    Window::new(
        title,
        window_width_for_canvas(frame),
        window_height_for_canvas(frame),
        options,
    )
}

impl StorybookRuntimeWindow for Window {
    type Error = minifb::Error;

    fn is_open(&self) -> bool {
        self.is_open()
    }

    fn update_frame(&mut self, frame: &Canvas) -> Result<(), Self::Error> {
        self.update_with_buffer(frame.pixels(), frame.width(), frame.height())
    }

    fn wait_for_next_frame(&mut self) {
        thread::sleep(Duration::from_millis(render::FRAME_DELAY_MS));
    }
}

#[cfg(test)]
pub(super) fn window_state_for_selected_page(selected_page: &'static str) -> StorybookWindowState {
    window_state_for_selected_page_and_preset(selected_page, None)
}
