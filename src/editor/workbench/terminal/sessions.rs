//! 多终端仅持有独立VT屏幕；PTY所有者仍在宿主，切换不复制屏幕。
use crate::{TerminalHandle, TerminalView};
use std::ops::{Deref, DerefMut};

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct TerminalSessions {
    pub active: usize,
    pub entries: Vec<(u64, TerminalView)>,
    next: u64,
    pub presented: std::collections::HashSet<u64>,
}
impl Default for TerminalSessions {
    fn default() -> Self {
        Self {
            active: 0,
            entries: vec![(1, TerminalView::default())],
            next: 2,
            presented: Default::default(),
        }
    }
}
impl TerminalSessions {
    pub fn create(&mut self) {
        let id = self.next;
        self.next += 1;
        self.entries.push((id, TerminalView::default()));
        self.active = self.entries.len() - 1;
        self.handle().request_start();
    }
    pub fn close(&mut self) {
        self.handle().request_stop();
        self.entries.remove(self.active);
        self.active = self.active.saturating_sub(1);
        if self.entries.is_empty() {
            let id = self.next;
            self.next += 1;
            self.entries.push((id, TerminalView::default()));
        }
    }
    pub fn cycle(&mut self, forward: bool) {
        let count = self.entries.len();
        self.active = (self.active + if forward { 1 } else { count - 1 }) % count;
    }
    pub fn handles(&self) -> Vec<(u64, TerminalHandle)> {
        self.entries
            .iter()
            .map(|(id, view)| (*id, view.handle()))
            .collect()
    }
}
impl Deref for TerminalSessions {
    type Target = TerminalView;
    fn deref(&self) -> &Self::Target {
        &self.entries[self.active].1
    }
}
impl DerefMut for TerminalSessions {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.entries[self.active].1
    }
}
