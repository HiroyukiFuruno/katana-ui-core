use super::{
    COLOR_SWATCH_ALPHA, COLOR_SWATCH_BLUE, COLOR_SWATCH_GREEN, COLOR_SWATCH_HUE, COLOR_SWATCH_RED,
    ComponentAction, LOADING_PHASE, PROGRESS_PERCENT, REDUCED_MOTION_LAST_LINE_RATIO,
    REDUCED_MOTION_LINE_COUNT, REDUCED_MOTION_RADIUS_PX, RgbaActionValue, SKELETON_HEIGHT_PX,
    SKELETON_WIDTH_PX, SLIDE_VALUE, SPINNER_PHASE, SkeletonAnimation, StoryCatalog, StoryExample,
    UiAction, UiAnimationState, UiCallbackLog, UiTone, UiVisualRole, atom, skeleton_preset,
};

pub(super) fn reduced_motion_skeleton() -> (atom::Skeleton, Vec<UiCallbackLog>) {
    let mut reduced_motion = skeleton_preset(
        "reduced motion shape=Text size=220x44 animation=Shimmer tone=Neutral radius=6 reduced_motion=true accessibility_label=Reduced loading text",
        atom::SkeletonShape::Text {
            lines: REDUCED_MOTION_LINE_COUNT,
            last_line_ratio: REDUCED_MOTION_LAST_LINE_RATIO,
        },
        SKELETON_WIDTH_PX,
        SKELETON_HEIGHT_PX,
        SkeletonAnimation::Shimmer,
        UiTone::Neutral,
        REDUCED_MOTION_RADIUS_PX,
    );
    let reduced_motion_target = reduced_motion.state_id().clone();
    let reduced_motion_result = reduced_motion.apply_action(&UiAction::reduced_motion(
        reduced_motion_target.clone(),
        true,
    ));
    let shape_target = reduced_motion_target;
    let mut logs = reduced_motion_result.callback_log;
    logs.push(UiCallbackLog::new(
        shape_target,
        "skeleton_shape_changed",
        "shape=Rect size=160x80 animation=Pulse tone=Neutral radius=4 reduced_motion=false accessibility_label=Loading block",
        "shape=Line thickness=12 size=220x44 animation=Wave tone=Success radius=4 reduced_motion=true accessibility_label=Reduced loading text",
    ));
    logs.push(UiCallbackLog::new(
        reduced_motion.state_id().clone(),
        "skeleton_animation_changed",
        "animation=Shimmer reduced_motion=false",
        "animation=None reduced_motion=true event=skeleton_animation_changed",
    ));
    (reduced_motion, logs)
}

pub(super) fn skeleton_preset_with_size(
    label: &'static str,
    shape: atom::SkeletonShape,
    size: atom::SkeletonSize,
    animation: SkeletonAnimation,
    tone: UiTone,
    radius_px: u16,
) -> atom::Skeleton {
    atom::Skeleton::new(label, shape)
        .size(size)
        .animation(animation)
        .tone(tone)
        .radius_px(radius_px)
        .accessibility_label(label)
}

pub(in super::super) fn loading_dots() -> StoryExample {
    let mut loading = atom::LoadingDots::new("Loading dots")
        .visual_role(UiVisualRole::Loading)
        .loading(true)
        .animation_state(UiAnimationState::Running);
    let target = loading.state_id().clone();
    let result = loading.apply_action(&UiAction::animation_tick(target, LOADING_PHASE));
    StoryCatalog::interactive_story("loading-dots", loading, result.callback_log)
}

pub(in super::super) fn spinner() -> StoryExample {
    let mut spinner = atom::Spinner::new("Spinner")
        .accessibility_label("Loading")
        .visual_role(UiVisualRole::Loading)
        .loading(true);
    let target = spinner.state_id().clone();
    let result = spinner.apply_action(&UiAction::animation_tick(target, SPINNER_PHASE));
    StoryCatalog::interactive_story("spinner", spinner, result.callback_log)
}

pub(in super::super) fn progress_bar() -> StoryExample {
    let mut progress = atom::ProgressBar::new("Progress bar").visual_role(UiVisualRole::Progress);
    let target = progress.state_id().clone();
    let result = progress.apply_action(&UiAction::progress_changed(target, true, PROGRESS_PERCENT));
    StoryCatalog::interactive_story("progress-bar", progress, result.callback_log)
}

pub(in super::super) fn color_swatch() -> StoryExample {
    let mut color = atom::ColorSwatch::new("Color swatch").visual_role(UiVisualRole::Control);
    let target = color.state_id().clone();
    let result = color.apply_action(&UiAction::color_drag(
        target,
        RgbaActionValue::new(
            COLOR_SWATCH_RED,
            COLOR_SWATCH_GREEN,
            COLOR_SWATCH_BLUE,
            COLOR_SWATCH_ALPHA,
        ),
        COLOR_SWATCH_HUE,
        false,
    ));
    StoryCatalog::interactive_story("color-swatch", color, result.callback_log)
}

pub(in super::super) fn toggle() -> StoryExample {
    let mut toggle = atom::Toggle::new("Toggle")
        .visual_role(UiVisualRole::Control)
        .selected(false);
    let target = toggle.state_id().clone();
    let result = toggle.apply_action(&UiAction::toggle_checked(target, true));
    StoryCatalog::interactive_story("toggle", toggle, result.callback_log)
}

pub(in super::super) fn slide_control() -> StoryExample {
    let mut slide = atom::SlideControl::new("Slide control").visual_role(UiVisualRole::Control);
    let target = slide.state_id().clone();
    let result = slide.apply_action(&UiAction::slide_changed(target, SLIDE_VALUE));
    StoryCatalog::interactive_story("slide-control", slide, result.callback_log)
}
