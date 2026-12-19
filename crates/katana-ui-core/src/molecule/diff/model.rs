use super::{
    CodeDiffBuildError, CodeDiffDirection, CodeDiffLine, CodeDiffLineHighlight, CodeDiffMode,
    CodeDiffSource, CodeDiffSummary, CodeDiffTextSource, CodeDiffWhitespace, CollapsedBlock,
    HighlightRange, engine,
};

use crate::molecule::state::MoleculeState;

use crate::render_model::{UiNode, UiNodeKind};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeDiff {
    label: String,
    pub(super) state: MoleculeState,
    pub(super) source: Option<CodeDiffSource>,
    pub(super) mode: CodeDiffMode,
    pub(super) direction: CodeDiffDirection,
    pub(super) language: String,
    pub(super) lines: Vec<CodeDiffLine>,
    pub(super) highlights: Vec<HighlightRange>,
    pub(super) local_highlights: Vec<CodeDiffLineHighlight>,
    pub(super) collapsed_blocks: Vec<CollapsedBlock>,
    pub(super) expanded_blocks: Vec<CollapsedBlock>,
    pub(super) whitespace: Option<CodeDiffWhitespace>,
    pub(super) summary: CodeDiffSummary,
    pub(super) long_line_column: Option<usize>,
    pub(super) trailing_newline_difference: bool,
    pub(super) scroll_sync_enabled: bool,
    pub(super) children: Vec<UiNode>,
}

#[path = "model/child.rs"]
mod child;

#[path = "model/source_line_highlight.rs"]
mod source_line_highlight;
