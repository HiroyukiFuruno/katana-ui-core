use serde::{Deserialize, Serialize as DeriveSerialize};

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, DeriveSerialize, Deserialize)]
pub struct SourceAddressPresentation {
    visible: String,
    tooltip: String,
    accessibility: String,
}

/// host target をKUC内部だけで保持する選択項目。
pub struct SourceAddressEntry {
    presentation: SourceAddressPresentation,
    target: Vec<u8>,
}

pub struct SourceAddressStrip {
    presentation: SourceAddressPresentation,
    draft: String,
    submission_policy: SourceAddressSubmissionPolicy,
    history: Vec<SourceAddressEntry>,
    candidates: Vec<SourceAddressEntry>,
    selected_history: Option<usize>,
    selected_candidate: Option<usize>,
    history_open: bool,
    candidates_open: bool,
    focused: bool,
    enabled: bool,
}

/// 提出前に draft を受け入れる条件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceAddressSubmissionPolicy {
    /// 空欄を含むすべての draft を提出する既存の互換動作。
    AllowBlank,
    /// 空欄または空白だけの draft を提出前に抑止する。
    RequireNonBlank,
}

#[path = "model_debug.rs"]
mod model_debug;

#[path = "model_query.rs"]
mod model_query;

#[path = "model/candidates_candidate_focused.rs"]
mod candidates_candidate_focused;

#[path = "model/history_open_address.rs"]
mod history_open_address;
