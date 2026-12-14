use crate::egui::text_command_surface::navigation_projection::{
    NavigationActionPort, NavigationPort, NavigationPortError, NavigationTarget,
};
use std::cell::Cell;
use std::rc::Rc;

struct NavigationRecorder;

impl NavigationActionPort for NavigationRecorder {
    fn activate(&mut self, _target: NavigationTarget) -> Result<(), NavigationPortError> {
        Ok(())
    }
}

struct RejectingNavigation;

impl NavigationActionPort for RejectingNavigation {
    fn activate(&mut self, _target: NavigationTarget) -> Result<(), NavigationPortError> {
        Err(NavigationPortError::Rejected)
    }
}

struct ChildDispatchProbe {
    calls: usize,
}

impl KucRootEventBatchDispatcher for ChildDispatchProbe {
    type Error = ();

    fn dispatch_text_events(&mut self, _events: Vec<TextSurfaceEvent>) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_toolbar_events(
        &mut self,
        _events: Vec<CommandChromeToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_floating_events(
        &mut self,
        _events: Vec<FloatingCommandToolbarEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_search_events(
        &mut self,
        _events: Vec<CommandChromeSearchEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }

    fn dispatch_context_menu_events(
        &mut self,
        _events: Vec<crate::molecule::selection::ContextMenuEvent>,
    ) -> Result<(), Self::Error> {
        self.calls += 1;
        Ok(())
    }
}

#[test]
fn stale_navigation_submission_rejects_transport_before_any_child_dispatch() {
    let active = Rc::new(Cell::new(true));
    let port = NavigationPort::new(&active, NavigationRecorder);
    let submission = port.submit(NavigationTarget::new("stale-root-navigation"));
    active.set(false);

    let mut payload = RootEventPayload::empty();
    payload.navigation_submissions.push(submission);
    let transport = EguiTextCommandSurfaceRootEventTransport {
        payload,
        global_guard: None,
        opaque_host_effect_batch: None,
        source_address_submission_port: None,
    };
    let mut dispatcher = ChildDispatchProbe { calls: 0 };

    assert_eq!(
        transport.dispatch_once(&mut dispatcher),
        Err(
            EguiTextCommandSurfaceRootEventBatchDispatchError::NavigationPort(
                NavigationPortError::StaleProjection
            )
        )
    );
    assert_eq!(dispatcher.calls, 0);
}

#[test]
fn rejected_navigation_submission_is_forwarded_as_a_typed_transport_error() {
    let active = Rc::new(Cell::new(true));
    let port = NavigationPort::new(&active, RejectingNavigation);
    let submission = port.submit(NavigationTarget::new("rejected-root-navigation"));

    let mut payload = RootEventPayload::empty();
    payload.navigation_submissions.push(submission);
    let transport = EguiTextCommandSurfaceRootEventTransport {
        payload,
        global_guard: None,
        opaque_host_effect_batch: None,
        source_address_submission_port: None,
    };
    let mut dispatcher = ChildDispatchProbe { calls: 0 };

    assert_eq!(
        transport.dispatch_once(&mut dispatcher),
        Err(EguiTextCommandSurfaceRootEventBatchDispatchError::NavigationPort(
            NavigationPortError::Rejected
        ))
    );
    assert_eq!(dispatcher.calls, 5);
}
