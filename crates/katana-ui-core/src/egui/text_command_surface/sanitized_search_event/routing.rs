use super::super::sanitized_search_projection::SanitizedSearchProjection;

use super::{
    SanitizedSearchCapability, SanitizedSearchCapabilityRejection, SanitizedSearchEventKind,
    SanitizedSearchEventTransport, SanitizedSearchOneShotText, SanitizedSearchRoutedTarget,
    SanitizedSearchTarget,
};

use crate::molecule::command_chrome::CommandChromeSearchEvent;

use crate::molecule::structured::{
    SearchControlStripEvent, SearchNavigationDirection, SearchOptionKind, SearchReplaceScope,
};

use sha2::{Digest, Sha256};

fn route_option(
    projection: &SanitizedSearchProjection,
    option: &SearchOptionKind,
    enabled: bool,
    revision: u64,
    correlation: &str,
) -> Result<Option<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    match option {
        SearchOptionKind::MatchCase => operation_event(
            projection.match_case.enabled,
            projection.match_case.target.as_ref(),
            SanitizedSearchEventKind::MatchCase,
            None,
            Some(enabled),
            revision,
            correlation,
        ),
        SearchOptionKind::WholeWord => operation_event(
            projection.whole_word.enabled,
            projection.whole_word.target.as_ref(),
            SanitizedSearchEventKind::WholeWord,
            None,
            Some(enabled),
            revision,
            correlation,
        ),
        SearchOptionKind::UseRegex => operation_event(
            projection.regex.enabled,
            projection.regex.target.as_ref(),
            SanitizedSearchEventKind::Regex,
            None,
            Some(enabled),
            revision,
            correlation,
        ),
    }
}

fn route_replacement(
    projection: &SanitizedSearchProjection,
    scope: &SearchReplaceScope,
    value: &str,
    revision: u64,
    correlation: &str,
) -> Result<Option<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection> {
    match scope {
        SearchReplaceScope::One => operation_event(
            projection.replace.enabled,
            projection.replace.target.as_ref(),
            SanitizedSearchEventKind::Replace,
            Some(SanitizedSearchOneShotText::new(value.to_owned())),
            None,
            revision,
            correlation,
        ),
        SearchReplaceScope::All => operation_event(
            projection.replace_all.enabled,
            projection.replace_all.target.as_ref(),
            SanitizedSearchEventKind::ReplaceAll,
            Some(SanitizedSearchOneShotText::new(value.to_owned())),
            None,
            revision,
            correlation,
        ),
    }
}

fn event_correlation(root_identity_fingerprint: &str, revision: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"kuc.sanitized-search-correlation/v1");
    hasher.update(root_identity_fingerprint.as_bytes());
    hasher.update(revision.to_le_bytes());
    hex::encode(hasher.finalize())
}

#[path = "routing/route_event.rs"]
mod route_event;
use route_event::operation_event;
pub(super) use route_event::route_search_events;
