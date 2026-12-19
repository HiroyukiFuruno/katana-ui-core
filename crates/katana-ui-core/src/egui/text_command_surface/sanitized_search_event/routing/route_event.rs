use super::{
    CommandChromeSearchEvent, SanitizedSearchCapability, SanitizedSearchCapabilityRejection,
    SanitizedSearchEventKind, SanitizedSearchEventTransport, SanitizedSearchOneShotText,
    SanitizedSearchProjection, SanitizedSearchRoutedTarget, SanitizedSearchTarget,
    SearchControlStripEvent, SearchNavigationDirection, event_correlation, route_option,
    route_replacement,
};

pub(in super::super) fn route_search_events(
    projection: Option<&SanitizedSearchProjection>,
    events: &[CommandChromeSearchEvent],
    revision: u64,
    root_identity_fingerprint: &str,
) -> Result<Vec<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    let Some(projection) = projection else {
        return Ok(Vec::new());
    };
    let correlation = event_correlation(root_identity_fingerprint, revision);
    events
        .iter()
        .map(|event| route_event(projection, event, revision, &correlation))
        .filter_map(Result::transpose)
        .collect()
}

pub(super) fn route_event(
    projection: &SanitizedSearchProjection,
    event: &CommandChromeSearchEvent,
    revision: u64,
    correlation: &str,
) -> Result<Option<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    match event {
        CommandChromeSearchEvent::CloseRequested => operation_event(
            projection.close.enabled,
            projection.close.target.as_ref(),
            SanitizedSearchEventKind::Close,
            None,
            None,
            revision,
            correlation,
        ),
        CommandChromeSearchEvent::Strip { event } => {
            route_strip_event(projection, event, revision, correlation)
        }
    }
}

pub(super) fn route_strip_event(
    projection: &SanitizedSearchProjection,
    event: &SearchControlStripEvent,
    revision: u64,
    correlation: &str,
) -> Result<Option<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    match event {
        SearchControlStripEvent::SearchQueryChanged(value) => operation_event(
            true,
            projection.query.target.as_ref(),
            SanitizedSearchEventKind::Query,
            Some(SanitizedSearchOneShotText::new(value.clone())),
            None,
            revision,
            correlation,
        ),
        SearchControlStripEvent::ReplaceValueChanged(value) => operation_event(
            true,
            projection.replacement.target.as_ref(),
            SanitizedSearchEventKind::Replacement,
            Some(SanitizedSearchOneShotText::new(value.clone())),
            None,
            revision,
            correlation,
        ),
        SearchControlStripEvent::SearchNavigationRequested { direction } => {
            route_navigation(projection, direction, revision, correlation)
        }
        SearchControlStripEvent::SearchOptionChanged { option, enabled } => {
            route_option(projection, option, *enabled, revision, correlation)
        }
        SearchControlStripEvent::ReplaceRequested { scope, value } => {
            route_replacement(projection, scope, value, revision, correlation)
        }
        SearchControlStripEvent::ReplaceModeChanged(_)
        | SearchControlStripEvent::SearchResultPositionChanged { .. } => Ok(None),
    }
}

pub(super) fn route_navigation(
    projection: &SanitizedSearchProjection,
    direction: &SearchNavigationDirection,
    revision: u64,
    correlation: &str,
) -> Result<Option<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    match direction {
        SearchNavigationDirection::Previous => operation_event(
            projection.previous.enabled,
            projection.previous.target.as_ref(),
            SanitizedSearchEventKind::Previous,
            None,
            None,
            revision,
            correlation,
        ),
        SearchNavigationDirection::Next => operation_event(
            projection.next.enabled,
            projection.next.target.as_ref(),
            SanitizedSearchEventKind::Next,
            None,
            None,
            revision,
            correlation,
        ),
    }
}

pub(super) fn operation_event(
    enabled: bool,
    target: Option<&SanitizedSearchTarget>,
    kind: SanitizedSearchEventKind,
    text: Option<SanitizedSearchOneShotText>,
    unit_value: Option<bool>,
    revision: u64,
    correlation: &str,
) -> Result<Option<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    if !enabled {
        return Ok(None);
    }
    let target = target.ok_or(SanitizedSearchCapabilityRejection::Missing)?;
    let capability = target
        .capability
        .as_ref()
        .ok_or(SanitizedSearchCapabilityRejection::Missing)?;
    let compatible = matches!(
        (kind, capability),
        (
            SanitizedSearchEventKind::Query
                | SanitizedSearchEventKind::Replacement
                | SanitizedSearchEventKind::Replace
                | SanitizedSearchEventKind::ReplaceAll,
            SanitizedSearchCapability::Text(_),
        ) | (
            SanitizedSearchEventKind::Close
                | SanitizedSearchEventKind::Previous
                | SanitizedSearchEventKind::Next
                | SanitizedSearchEventKind::MatchCase
                | SanitizedSearchEventKind::WholeWord
                | SanitizedSearchEventKind::Regex,
            SanitizedSearchCapability::Unit(_),
        )
    );
    if !compatible {
        return Err(SanitizedSearchCapabilityRejection::WrongOperation);
    }
    Ok(Some(SanitizedSearchEventTransport {
        target: SanitizedSearchRoutedTarget::from_target(target),
        kind,
        text,
        unit_value,
        revision,
        correlation: correlation.to_owned(),
    }))
}
