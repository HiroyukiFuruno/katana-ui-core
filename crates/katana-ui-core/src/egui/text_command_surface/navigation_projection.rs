use serde::Serialize;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicU64, Ordering};

/// ホストが意味を所有する安定した操作対象。KUCは内容を解釈しない。
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct NavigationTarget(String);

impl NavigationTarget {
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for NavigationTarget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("NavigationTarget(..)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationPortError {
    Rejected,
    StaleProjection,
}

pub trait NavigationActionPort {
    fn activate(&mut self, target: NavigationTarget) -> Result<(), NavigationPortError>;
}

#[derive(Clone)]
pub(super) struct NavigationPort {
    active: Weak<Cell<bool>>,
    callback: Rc<RefCell<Box<dyn NavigationActionPort>>>,
}

impl NavigationPort {
    pub(super) fn new(
        active: &Rc<Cell<bool>>,
        callback: impl NavigationActionPort + 'static,
    ) -> Self {
        Self {
            active: Rc::downgrade(active),
            callback: Rc::new(RefCell::new(Box::new(callback))),
        }
    }
    pub(super) fn submit(&self, target: NavigationTarget) -> NavigationSubmission {
        NavigationSubmission {
            target,
            port: self.clone(),
        }
    }
}

#[derive(Clone)]
pub(crate) struct NavigationSubmission {
    pub(super) target: NavigationTarget,
    port: NavigationPort,
}

impl NavigationSubmission {
    pub(super) fn same_route(&self, other: &Self) -> bool {
        self.target == other.target && Rc::ptr_eq(&self.port.callback, &other.port.callback)
    }

    pub(super) fn is_current(&self) -> bool {
        self.port
            .active
            .upgrade()
            .is_some_and(|active| active.get())
    }

    pub(super) fn forward(self) -> Result<(), NavigationPortError> {
        if !self
            .port
            .active
            .upgrade()
            .is_some_and(|active| active.get())
        {
            return Err(NavigationPortError::StaleProjection);
        }
        self.port.callback.borrow_mut().activate(self.target)
    }
}

impl std::fmt::Debug for NavigationSubmission {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("NavigationSubmission(..)")
    }
}

/// 階層化した候補。targetを持たない項目はメニューの親または受動ラベル。
#[derive(Clone)]
pub struct NavigationEntry {
    pub(super) key: String,
    pub(super) label: String,
    pub(super) accessibility_label: String,
    pub(super) target: Option<NavigationTarget>,
    pub(super) children: Vec<NavigationEntry>,
}

impl NavigationEntry {
    #[must_use]
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        accessibility_label: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            accessibility_label: accessibility_label.into(),
            target: None,
            children: Vec::new(),
        }
    }
    #[must_use]
    pub fn target(mut self, target: NavigationTarget) -> Self {
        self.target = Some(target);
        self
    }
    #[must_use]
    pub fn child(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }
}

/// 一つのルートに消費させる非wireのパンくず投影。
pub struct BreadcrumbProjectionLease {
    pub(super) identity: u64,
    pub(super) entries: Vec<NavigationEntry>,
    pub(super) port: NavigationPort,
    active: Rc<Cell<bool>>,
    pub(super) painter: super::navigation_paint::NavigationPainter,
    pub(super) open_path: Vec<String>,
}

impl BreadcrumbProjectionLease {
    #[must_use]
    pub fn new(entries: Vec<NavigationEntry>, port: impl NavigationActionPort + 'static) -> Self {
        let active = Rc::new(Cell::new(true));
        Self {
            entries,
            identity: next_projection_identity(),
            port: NavigationPort::new(&active, port),
            active,
            painter: super::navigation_paint::NavigationPainter::new(),
            open_path: Vec::new(),
        }
    }
}

impl Drop for BreadcrumbProjectionLease {
    fn drop(&mut self) {
        self.active.set(false);
    }
}

pub(super) fn next_projection_identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}
