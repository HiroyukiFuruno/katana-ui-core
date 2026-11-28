use super::ConsumerArtifactLeafId;

/// Generic clipboard operation requested by a consumer artifact stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsumerArtifactClipboardOperation {
    Copy,
    Cut,
    Paste,
}

impl ConsumerArtifactClipboardOperation {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Cut => "cut",
            Self::Paste => "paste",
        }
    }
}

/// One opaque, revision-bound clipboard request delivered to the host exactly once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerArtifactClipboardRequest {
    leaf: ConsumerArtifactLeafId,
    operation: ConsumerArtifactClipboardOperation,
    selection_start: usize,
    selection_end: usize,
    root_revision: u64,
    nonce: u64,
}

impl ConsumerArtifactClipboardRequest {
    pub(super) fn new(
        leaf: ConsumerArtifactLeafId,
        operation: ConsumerArtifactClipboardOperation,
        selection_start: usize,
        selection_end: usize,
        root_revision: u64,
        nonce: u64,
    ) -> Self {
        Self {
            leaf,
            operation,
            selection_start,
            selection_end,
            root_revision,
            nonce,
        }
    }

    #[must_use]
    pub fn leaf(&self) -> &ConsumerArtifactLeafId {
        &self.leaf
    }

    #[must_use]
    pub const fn operation(&self) -> ConsumerArtifactClipboardOperation {
        self.operation
    }

    #[must_use]
    pub const fn selection_start(&self) -> usize {
        self.selection_start
    }

    #[must_use]
    pub const fn selection_end(&self) -> usize {
        self.selection_end
    }

    #[must_use]
    pub const fn root_revision(&self) -> u64 {
        self.root_revision
    }

    #[must_use]
    pub const fn nonce(&self) -> u64 {
        self.nonce
    }
}

/// Typed host reply for a clipboard request. Paste text is accepted only by KUC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerArtifactClipboardResponse {
    operation: ConsumerArtifactClipboardOperation,
    request_nonce: u64,
    paste_text: Option<String>,
}

impl ConsumerArtifactClipboardResponse {
    #[must_use]
    pub fn acknowledged(request: &ConsumerArtifactClipboardRequest) -> Self {
        Self {
            operation: request.operation,
            request_nonce: request.nonce,
            paste_text: None,
        }
    }

    #[must_use]
    pub fn paste(request: &ConsumerArtifactClipboardRequest, value: impl Into<String>) -> Self {
        Self {
            operation: ConsumerArtifactClipboardOperation::Paste,
            request_nonce: request.nonce,
            paste_text: Some(value.into()),
        }
    }

    pub(super) const fn operation(&self) -> ConsumerArtifactClipboardOperation {
        self.operation
    }

    pub(super) const fn request_nonce(&self) -> u64 {
        self.request_nonce
    }

    pub(super) fn take_paste_text(&mut self) -> Option<String> {
        self.paste_text.take()
    }
}

/// Host-owned clipboard boundary for consumer artifact stages.
///
/// The request carries only operation and selection coordinates. The host reads and writes
/// its own document and clipboard stores; KUC never exposes document plaintext as evidence.
pub trait ConsumerArtifactClipboardPort {
    fn deliver(
        &mut self,
        request: ConsumerArtifactClipboardRequest,
    ) -> Result<ConsumerArtifactClipboardResponse, ConsumerArtifactClipboardPortError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerArtifactClipboardPortError(String);

impl ConsumerArtifactClipboardPortError {
    #[must_use]
    pub fn rejected(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::fmt::Display for ConsumerArtifactClipboardPortError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ConsumerArtifactClipboardPortError {}

/// Closed stage record proving one typed clipboard exchange without disclosing plaintext.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerArtifactClipboardReceipt {
    operation: ConsumerArtifactClipboardOperation,
    selection_start: usize,
    selection_end: usize,
    document_changed: bool,
}

impl ConsumerArtifactClipboardReceipt {
    pub(super) const fn new(
        operation: ConsumerArtifactClipboardOperation,
        selection_start: usize,
        selection_end: usize,
        document_changed: bool,
    ) -> Self {
        Self {
            operation,
            selection_start,
            selection_end,
            document_changed,
        }
    }

    #[must_use]
    pub const fn operation(&self) -> ConsumerArtifactClipboardOperation {
        self.operation
    }

    #[must_use]
    pub const fn selection_start(&self) -> usize {
        self.selection_start
    }

    #[must_use]
    pub const fn selection_end(&self) -> usize {
        self.selection_end
    }

    #[must_use]
    pub const fn document_changed(&self) -> bool {
        self.document_changed
    }
}
