use super::{
    Digest, KIND_MATCH_CASE, KIND_QUERY, KIND_REGEX, KIND_REPLACE, KIND_REPLACE_ALL,
    KIND_REPLACEMENT, KIND_WHOLE_WORD, SanitizedSearchCapabilityRef,
    SanitizedSearchCapabilityRejection, SanitizedSearchEventKind, SanitizedSearchEventTransport,
    SanitizedSearchOneShotText, SanitizedSearchRoutedTarget, SanitizedSearchTextOperation,
    SanitizedSearchUnitOperation, Sha256,
};

impl SanitizedSearchEventTransport {
    pub(in super::super) fn read_for_transport(&self) {
        let _ = self.target.opaque.len();
        let _ = self.kind.discriminant();
        let _ = self.revision;
        let _ = self.correlation.as_bytes();
        let _ = self.unit_value;
        if let Some(text) = &self.text {
            let _ = text.value.as_ref().map(String::len);
        }
    }

    pub(in super::super) fn fingerprint_into(&self, hasher: &mut Sha256) {
        hasher.update(b"sanitized-search-event");
        hasher.update(self.target.signature());
        hasher.update([self.kind.discriminant()]);
        hasher.update(self.revision.to_le_bytes());
        hasher.update(self.correlation.as_bytes());
        if let Some(text) = &self.text {
            hasher.update([1]);
            if let Some(value) = &text.value {
                hasher.update(value.len().to_le_bytes());
                hasher.update(value.as_bytes());
            }
        } else {
            hasher.update([0]);
        }
        hasher.update([self.unit_value.is_some() as u8]);
        if let Some(value) = self.unit_value {
            hasher.update([value as u8]);
        }
    }

    pub(in super::super) fn invoke_once(
        &mut self,
    ) -> Result<(), SanitizedSearchCapabilityRejection> {
        let capability = self
            .target
            .capability
            .take()
            .ok_or(SanitizedSearchCapabilityRejection::AlreadyConsumed)?;
        let text_operation = self.kind.text_operation();
        match (
            capability,
            self.kind,
            text_operation,
            self.text.take(),
            self.unit_value,
        ) {
            (
                SanitizedSearchCapabilityRef::Text(slot),
                _,
                Some(operation),
                Some(mut text),
                None,
            ) => {
                let callback = slot
                    .try_borrow_mut()
                    .map_err(|_| SanitizedSearchCapabilityRejection::Reentrant)?
                    .take()
                    .ok_or(SanitizedSearchCapabilityRejection::AlreadyConsumed)?;
                let callback = callback;
                callback(
                    operation,
                    text.value
                        .take()
                        .ok_or(SanitizedSearchCapabilityRejection::AlreadyConsumed)?,
                )
            }
            (SanitizedSearchCapabilityRef::Unit(slot), kind, _, None, value) => {
                let operation = kind.unit_operation(value)?;
                let callback = slot
                    .try_borrow_mut()
                    .map_err(|_| SanitizedSearchCapabilityRejection::Reentrant)?
                    .take()
                    .ok_or(SanitizedSearchCapabilityRejection::AlreadyConsumed)?;
                let callback = callback;
                callback(operation)
            }
            _ => Err(SanitizedSearchCapabilityRejection::WrongOperation),
        }
    }
}

impl std::fmt::Debug for SanitizedSearchEventTransport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SanitizedSearchEventTransport")
            .field("payload", &"<opaque>")
            .finish()
    }
}

impl std::fmt::Debug for SanitizedSearchRoutedTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = self.opaque.len();
        formatter.write_str("SanitizedSearchRoutedTarget(..)")
    }
}

impl SanitizedSearchOneShotText {
    pub(super) fn new(value: String) -> Self {
        Self { value: Some(value) }
    }
}

impl SanitizedSearchEventKind {
    pub(super) fn text_operation(self) -> Option<SanitizedSearchTextOperation> {
        match self {
            SanitizedSearchEventKind::Query => Some(SanitizedSearchTextOperation::Query),
            SanitizedSearchEventKind::Replacement => {
                Some(SanitizedSearchTextOperation::Replacement)
            }
            SanitizedSearchEventKind::Replace => Some(SanitizedSearchTextOperation::Replace),
            SanitizedSearchEventKind::ReplaceAll => Some(SanitizedSearchTextOperation::ReplaceAll),
            _ => None,
        }
    }

    pub(super) fn unit_operation(
        self,
        value: Option<bool>,
    ) -> Result<SanitizedSearchUnitOperation, SanitizedSearchCapabilityRejection> {
        let operation = match self {
            SanitizedSearchEventKind::Close => SanitizedSearchUnitOperation::Close,
            SanitizedSearchEventKind::Previous => SanitizedSearchUnitOperation::Previous,
            SanitizedSearchEventKind::Next => SanitizedSearchUnitOperation::Next,
            SanitizedSearchEventKind::MatchCase => SanitizedSearchUnitOperation::MatchCase(
                value.ok_or(SanitizedSearchCapabilityRejection::WrongOperation)?,
            ),
            SanitizedSearchEventKind::WholeWord => SanitizedSearchUnitOperation::WholeWord(
                value.ok_or(SanitizedSearchCapabilityRejection::WrongOperation)?,
            ),
            SanitizedSearchEventKind::Regex => SanitizedSearchUnitOperation::Regex(
                value.ok_or(SanitizedSearchCapabilityRejection::WrongOperation)?,
            ),
            _ => return Err(SanitizedSearchCapabilityRejection::WrongOperation),
        };
        Ok(operation)
    }

    pub(super) const fn discriminant(self) -> u8 {
        match self {
            Self::Close => 0,
            Self::Previous => 1,
            Self::Next => 2,
            Self::Query => KIND_QUERY,
            Self::Replacement => KIND_REPLACEMENT,
            Self::MatchCase => KIND_MATCH_CASE,
            Self::WholeWord => KIND_WHOLE_WORD,
            Self::Regex => KIND_REGEX,
            Self::Replace => KIND_REPLACE,
            Self::ReplaceAll => KIND_REPLACE_ALL,
        }
    }
}
