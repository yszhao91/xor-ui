//! Cells核验选中内容见证；All仍读取原VT有界缓冲，不复制整个屏幕或历史。
use super::*;
mod witness;
use witness::CellWitness;

#[derive(Debug, Clone)]
pub(super) enum TerminalSelection {
    Cells {
        start: (u16, u16),
        end: (u16, u16),
        witness: CellWitness,
    },
    All,
}

impl TerminalSelection {
    pub(super) fn cells(
        buffer: &TerminalBuffer,
        start: (u16, u16),
        end: (u16, u16),
    ) -> Option<Self> {
        Some(Self::Cells {
            start,
            end,
            witness: CellWitness::capture(buffer, start, end)?,
        })
    }

    fn valid_in(&self, buffer: &TerminalBuffer) -> bool {
        match self {
            Self::All => true,
            Self::Cells {
                start,
                end,
                witness,
            } => witness.matches(buffer, *start, *end),
        }
    }

    pub(super) fn contains(&self, cell: (u16, u16)) -> bool {
        match self {
            Self::All => true,
            Self::Cells { start, end, .. } => {
                let (start, end) = ordered_cells(*start, *end);
                cell >= start && cell <= end
            }
        }
    }
}

impl TerminalView {
    pub(crate) fn has_text_selection(&self) -> bool {
        match self.selection.as_ref() {
            Some(selection @ TerminalSelection::Cells { start, end, .. }) => {
                start != end && selection.valid_in(&self.handle.lock())
            }
            Some(TerminalSelection::All) => true,
            None => false,
        }
    }

    pub(crate) fn select_all_text(&mut self, ctx: &mut EventCtx) {
        self.selection = Some(TerminalSelection::All);
        self.selecting = false;
        ctx.request_focus(self.id);
        ctx.request_redraw();
    }

    /// 菜单/剪贴板 Copy 绝不发送 ETX；中断只属于无选区的 Ctrl+C 键。
    pub(crate) fn copy_selected_text(&mut self, ctx: &mut EventCtx) {
        if let Some(text) = self.selected_text() {
            ctx.write_clipboard_text(text);
        }
        if self.selecting && self.selection.is_none() {
            self.cancel_pointer_interaction(ctx);
            ctx.request_redraw();
        }
    }

    /// 仅比较当前可观察选中内容，不授予稳定RowID或观察前ABA保证。
    pub(super) fn revoke_stale_cells(&mut self, buffer: &TerminalBuffer) -> bool {
        let stale = self
            .selection
            .as_ref()
            .is_some_and(|selection| !selection.valid_in(buffer));
        if stale {
            self.selection = None;
        }
        stale
    }

    pub(super) fn selected_text(&mut self) -> Option<String> {
        if matches!(self.selection, Some(TerminalSelection::All)) {
            return Some(self.all_text());
        }
        self.selection.as_ref()?;
        let handle = self.handle.clone();
        let buffer = handle.lock();
        let screen = buffer.parser.screen();
        // 校验、失效撤销和读取在同一把原VT锁下，不能使用reconcile的旧结论。
        self.revoke_stale_cells(&buffer);
        match self.selection.as_ref()? {
            TerminalSelection::All => unreachable!("All已沿原缓冲路径处理"),
            TerminalSelection::Cells { start, end, .. } if start != end => {
                let (start, end) = ordered_cells(*start, *end);
                let mut text = String::new();
                for row in start.0..=end.0 {
                    let (left, right) = row_columns(row, start, end, screen.size().1);
                    append_row(&mut text, screen, row, left, right, row < end.0);
                }
                Some(text)
            }
            _ => None,
        }
    }

    fn all_text(&self) -> String {
        let mut buffer = self.handle.lock();
        let screen = buffer.screen_mut();
        let previous = screen.scrollback();
        screen.set_scrollback(usize::MAX);
        let history = screen.scrollback();
        let (rows, cols) = screen.size();
        let mut text = String::new();
        // 每条回滚行读取一次；恢复原滚动位置，期间 PTY 泵不能修改屏幕。
        for offset in (1..=history).rev() {
            screen.set_scrollback(offset);
            append_row(&mut text, screen, 0, 0, cols - 1, true);
        }
        screen.set_scrollback(0);
        for row in 0..rows {
            append_row(&mut text, screen, row, 0, cols - 1, row + 1 < rows);
        }
        screen.set_scrollback(previous);
        text.truncate(text.trim_end_matches('\n').len());
        text
    }
}

fn append_row(
    text: &mut String,
    screen: &vt100::Screen,
    row: u16,
    left: u16,
    right: u16,
    newline: bool,
) {
    let start = text.len();
    for col in left..=right {
        if let Some(cell) = screen.cell(row, col)
            && !cell.is_wide_continuation()
        {
            text.push_str(if cell.contents().is_empty() {
                " "
            } else {
                cell.contents()
            });
        }
    }
    let end = text[start..].trim_end().len() + start;
    text.truncate(end);
    if newline && !screen.row_wrapped(row) {
        text.push('\n');
    }
}

fn ordered_cells(start: (u16, u16), end: (u16, u16)) -> ((u16, u16), (u16, u16)) {
    if start <= end {
        (start, end)
    } else {
        (end, start)
    }
}

fn row_columns(row: u16, start: (u16, u16), end: (u16, u16), cols: u16) -> (u16, u16) {
    (
        if row == start.0 { start.1 } else { 0 },
        if row == end.0 { end.1 } else { cols - 1 },
    )
}
