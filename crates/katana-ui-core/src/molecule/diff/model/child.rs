use super::{CodeDiff, UiNode, UiNodeKind};

impl CodeDiff {
    #[must_use]
    pub fn child(mut self, child: impl Into<UiNode>) -> Self {
        self.children.push(child.into());
        self
    }

    #[must_use]
    pub fn item_count(mut self, value: usize) -> Self {
        self.state.item_count = value;
        self
    }
}

impl From<CodeDiff> for UiNode {
    fn from(value: CodeDiff) -> Self {
        let mut node = value.state.node(UiNodeKind::CodeDiff, value.label);
        for child in value.children {
            node = node.child(child);
        }
        node
    }
}
