use super::sanitized_search_projection::{
    SanitizedSearchCapability, SanitizedSearchCapabilityRejection, SanitizedSearchProjection,
    SanitizedSearchTarget, SanitizedSearchTextOperation, SanitizedSearchUnitOperation,
    TextCapability, UnitCapability,
};

use crate::molecule::command_chrome::CommandChromeSearchEvent;

use sha2::{Digest, Sha256};

#[path = "sanitized_search_event/routing.rs"]
mod routing;

type SearchEventRouter =
    fn(
        Option<&SanitizedSearchProjection>,
        &[CommandChromeSearchEvent],
        u64,
        &str,
    ) -> Result<Vec<SanitizedSearchEventTransport>, SanitizedSearchCapabilityRejection>;

#[allow(non_upper_case_globals)]
pub(crate) const route_search_events: SearchEventRouter = routing::route_search_events;

const SHA256_DIGEST_LENGTH: usize = 32;

const KIND_QUERY: u8 = 3;

const KIND_REPLACEMENT: u8 = 4;

const KIND_MATCH_CASE: u8 = 5;

const KIND_WHOLE_WORD: u8 = 6;

const KIND_REGEX: u8 = 7;

const KIND_REPLACE: u8 = 8;

const KIND_REPLACE_ALL: u8 = 9;

pub(crate) struct SanitizedSearchEventTransport {
    target: SanitizedSearchRoutedTarget,
    kind: SanitizedSearchEventKind,
    text: Option<SanitizedSearchOneShotText>,
    unit_value: Option<bool>,
    revision: u64,
    correlation: String,
}

pub(super) struct SanitizedSearchRoutedTarget {
    opaque: Box<[u8]>,
    capability: Option<SanitizedSearchCapabilityRef>,
}

#[derive(Clone)]
enum SanitizedSearchCapabilityRef {
    Text(TextCapability),
    Unit(UnitCapability),
}

pub(super) struct SanitizedSearchOneShotText {
    value: Option<String>,
}

#[derive(Clone, Copy)]
enum SanitizedSearchEventKind {
    Close,
    Previous,
    Next,
    Query,
    Replacement,
    MatchCase,
    WholeWord,
    Regex,
    Replace,
    ReplaceAll,
}

impl SanitizedSearchRoutedTarget {
    fn from_target(target: &SanitizedSearchTarget) -> Self {
        Self {
            opaque: target.opaque.to_vec().into_boxed_slice(),
            capability: target
                .capability
                .as_ref()
                .map(|capability| match capability {
                    SanitizedSearchCapability::Text(slot) => {
                        SanitizedSearchCapabilityRef::Text(slot.clone())
                    }
                    SanitizedSearchCapability::Unit(slot) => {
                        SanitizedSearchCapabilityRef::Unit(slot.clone())
                    }
                }),
        }
    }

    fn signature(&self) -> [u8; SHA256_DIGEST_LENGTH] {
        Sha256::digest(&self.opaque).into()
    }
}

impl std::fmt::Debug for SanitizedSearchOneShotText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self.value.as_ref().map(String::len);
        formatter.write_str("SanitizedSearchOneShotText(..)")
    }
}

#[cfg(test)]
#[path = "sanitized_search_event_inline_tests.rs"]
mod tests;

#[path = "sanitized_search_event/transport_access.rs"]
mod transport_access;
