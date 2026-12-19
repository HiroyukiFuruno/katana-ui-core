use super::{
    DropdownMotionTransition, FindMotionTransition, FullTextCommandSurfaceMotionFrame,
    FullTextCommandSurfaceMotionPlanError, KucInteractionActionClass, KucInteractionLocator,
    KucInteractionSelector, KucOpaqueMotionContinuation, SelectionMotionTransition,
};

impl FullTextCommandSurfaceMotionFrame {
    /// Captures the KUC-owned continuation required after this current root frame.
    pub fn capture_continuation(
        &self,
        locator: &KucInteractionLocator,
        continuation: &mut Option<KucOpaqueMotionContinuation>,
    ) -> Result<(), FullTextCommandSurfaceMotionPlanError> {
        if self.capture_dropdown_continuation(locator, continuation)? {
            return Ok(());
        }
        match (self.selection_transition, self.find_transition) {
            (SelectionMotionTransition::None, FindMotionTransition::None) => {
                if continuation.is_some() {
                    return Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation);
                }
            }
            (SelectionMotionTransition::Begin, FindMotionTransition::None) => {
                if continuation.is_some() {
                    return Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation);
                }
                *continuation = Some(KucOpaqueMotionContinuation::selection(
                    locator
                        .begin_text_selection()
                        .map_err(FullTextCommandSurfaceMotionPlanError::Selection)?,
                ));
            }
            (SelectionMotionTransition::Advance, FindMotionTransition::None)
            | (SelectionMotionTransition::None, FindMotionTransition::Advance) => {
                let current = continuation
                    .take()
                    .ok_or(FullTextCommandSurfaceMotionPlanError::MissingContinuation)?;
                *continuation = current
                    .advance(locator)
                    .map_err(FullTextCommandSurfaceMotionPlanError::Continuation)?;
            }
            (SelectionMotionTransition::None, FindMotionTransition::Begin) => {
                if continuation.is_some() {
                    return Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation);
                }
                *continuation = Some(KucOpaqueMotionContinuation::search(
                    locator
                        .begin_search_trace()
                        .map_err(FullTextCommandSurfaceMotionPlanError::Search)?,
                ));
            }
            _ => return Err(FullTextCommandSurfaceMotionPlanError::InvalidTransition),
        }
        Ok(())
    }

    pub(super) fn capture_dropdown_continuation(
        &self,
        locator: &KucInteractionLocator,
        continuation: &mut Option<KucOpaqueMotionContinuation>,
    ) -> Result<bool, FullTextCommandSurfaceMotionPlanError> {
        match self.dropdown_transition {
            DropdownMotionTransition::None => {}
            transition @ (DropdownMotionTransition::BeginTrigger
            | DropdownMotionTransition::BeginItem) => {
                if continuation.is_some() {
                    return Err(FullTextCommandSurfaceMotionPlanError::UnexpectedContinuation);
                }
                let selector = if matches!(transition, DropdownMotionTransition::BeginTrigger) {
                    KucInteractionSelector::new(
                        "kuc.rich.block-code",
                        KucInteractionActionClass::DropdownTrigger,
                    )
                } else {
                    KucInteractionSelector::new(
                        "kuc.generic-language-00",
                        KucInteractionActionClass::DropdownItem,
                    )
                };
                *continuation = Some(KucOpaqueMotionContinuation::click(
                    locator
                        .begin_click(selector)
                        .map_err(FullTextCommandSurfaceMotionPlanError::Dropdown)?,
                ));
                return Ok(true);
            }
            DropdownMotionTransition::Advance => {
                let current = continuation
                    .take()
                    .ok_or(FullTextCommandSurfaceMotionPlanError::MissingContinuation)?;
                *continuation = current
                    .advance(locator)
                    .map_err(FullTextCommandSurfaceMotionPlanError::Continuation)?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}
