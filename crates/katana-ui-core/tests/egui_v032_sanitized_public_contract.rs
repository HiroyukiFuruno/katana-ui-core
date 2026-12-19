#![cfg(feature = "egui")]

use katana_ui_core::egui::text_command_surface::{
    KucOpaqueHostEffectBatch, KucOpaqueHostEffectError, KucRootEventBatchDispatcher,
    SanitizedCommandDropdownItem, SanitizedCommandGroup, SanitizedCommandItem,
    SanitizedCommandProjection, SanitizedCommandTarget, SanitizedContextMenuItem,
    SanitizedContextMenuProjection, SanitizedContextMenuProjectionBuilder,
    SanitizedContextMenuTarget, SanitizedDocumentRootEventDispatchError,
    SanitizedDocumentRootEventForwardError, SanitizedDocumentRootEventForwarder,
    SanitizedDocumentRootEventTransport, SanitizedDocumentRootFactory,
    SanitizedDocumentRootFactoryError, SanitizedDocumentRootIdentity, SanitizedDocumentRootInput,
    SanitizedDocumentRootStyleKey, SanitizedSearchControlPresentation,
    SanitizedSearchLocalizedPresentation, SanitizedSearchOperationPresentation,
    SanitizedSearchOperationSlot, SanitizedSearchProjectionBuildError,
    SanitizedSearchProjectionBuilder, SanitizedSearchResultSummaryPresentation,
    SanitizedSearchTarget, SanitizedSearchTextPresentation, SanitizedSearchUnavailablePresentation,
    SanitizedTab, SanitizedTabCapabilities, SanitizedTabClosePresentation, SanitizedTabProjection,
    SanitizedTabTarget,
};

use katana_ui_core::render_model::UiIconProps;

#[derive(Default)]
struct CountingForwarder {
    calls: usize,
    reject_text: bool,
    reject_opaque: bool,
}

#[derive(Default)]
struct NullDispatcher {
    reject_text: bool,
    reject_opaque: bool,
}

impl KucRootEventBatchDispatcher for NullDispatcher {
    type Error = ();

    fn dispatch_text_events(
        &mut self,
        _events: Vec<katana_ui_core::text_surface::TextSurfaceEvent>,
    ) -> Result<(), Self::Error> {
        if self.reject_text { Err(()) } else { Ok(()) }
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::command_chrome::CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<katana_ui_core::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn consume_opaque_host_effect_batch(
        &mut self,
        effect_batch: KucOpaqueHostEffectBatch,
    ) -> Result<(), KucOpaqueHostEffectError> {
        if self.reject_opaque {
            Err(KucOpaqueHostEffectError)
        } else {
            effect_batch.consume_once()
        }
    }
}

impl SanitizedDocumentRootEventForwarder for CountingForwarder {
    type Error = ();

    fn forward_sanitized_document_root_event(
        &mut self,
        mut transport: SanitizedDocumentRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        let debug = format!("{transport:?}");
        assert_eq!(
            debug,
            "SanitizedDocumentRootEventTransport { payload: \"<opaque>\" }"
        );
        assert!(!debug.contains("本文"));
        let mut dispatcher = NullDispatcher {
            reject_text: self.reject_text,
            reject_opaque: self.reject_opaque,
        };
        if self.reject_text {
            assert_eq!(
                transport.dispatch_root_once(&mut dispatcher),
                Err(SanitizedDocumentRootEventDispatchError::Child(()))
            );
        } else if self.reject_opaque {
            assert_eq!(
                transport.dispatch_root_once(&mut dispatcher),
                Err(SanitizedDocumentRootEventDispatchError::OpaqueHostEffect)
            );
        } else {
            transport
                .dispatch_root_once(&mut dispatcher)
                .map_err(|_| ())?;
        }
        assert_eq!(
            transport.dispatch_root_once(&mut dispatcher),
            Err(SanitizedDocumentRootEventDispatchError::AlreadyConsumed)
        );
        Ok(())
    }
}

#[path = "egui_v032_sanitized_public_contract/projection_context_tab.rs"]
mod projection_context_tab;
use projection_context_tab::{context_projection, tab_projection};

#[path = "egui_v032_sanitized_public_contract/document_root_render_record.rs"]
mod document_root_render_record;

#[path = "egui_v032_sanitized_public_contract/search_projection_command.rs"]
mod search_projection_command;
use search_projection_command::{input_base, search_projection_full};
