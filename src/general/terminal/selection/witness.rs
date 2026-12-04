//! Cells自己的精确内容见证：只保存选中范围，不复制屏幕/历史，不使用概率摘要。
use super::{ordered_cells, row_columns};
use crate::general::terminal::TerminalBuffer;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(in crate::general::terminal) struct CellWitness {
    grid: (u16, u16),
    alternate: bool,
    cells: Vec<vt100::Cell>,
    wrapped: Vec<bool>,
    last_checked: AtomicUsize,
}

// 原Arc已要求指针宽度原子；只缓存核验资格，screen同步仍由原Mutex负责。
impl Clone for CellWitness {
    fn clone(&self) -> Self {
        Self {
            grid: self.grid,
            alternate: self.alternate,
            cells: self.cells.clone(),
            wrapped: self.wrapped.clone(),
            last_checked: AtomicUsize::new(self.last_checked.load(Ordering::Relaxed)),
        }
    }
}

fn cache_key(buffer: &TerminalBuffer) -> Option<usize> {
    usize::try_from(buffer.screen_stamp?)
        .ok()
        .filter(|key| *key != usize::MAX)
}

impl std::fmt::Debug for CellWitness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // TerminalView的调试输出不能因新增见证泄漏终端正文。
        f.debug_struct("CellWitness")
            .field("grid", &self.grid)
            .field("alternate", &self.alternate)
            .field("selected_cells", &self.cells.len())
            .finish()
    }
}

impl CellWitness {
    pub(super) fn capture(
        buffer: &TerminalBuffer,
        start: (u16, u16),
        end: (u16, u16),
    ) -> Option<Self> {
        let screen = buffer.parser.screen();
        let (start, end) = ordered_cells(start, end);
        let grid = screen.size();
        if end.0 >= grid.0 || start.1 >= grid.1 || end.1 >= grid.1 {
            return None;
        }
        let count = (usize::from(end.0 - start.0) + 1) * usize::from(grid.1)
            - usize::from(start.1)
            - usize::from(grid.1 - 1 - end.1);
        let mut cells = Vec::with_capacity(count);
        let mut wrapped = Vec::with_capacity(usize::from(end.0 - start.0));
        for row in start.0..=end.0 {
            if row < end.0 {
                wrapped.push(screen.row_wrapped(row));
            }
            let (left, right) = row_columns(row, start, end, grid.1);
            for col in left..=right {
                cells.push(screen.cell(row, col)?.clone());
            }
        }
        Some(Self {
            grid,
            alternate: screen.alternate_screen(),
            cells,
            wrapped,
            last_checked: AtomicUsize::new(cache_key(buffer).unwrap_or(usize::MAX)),
        })
    }

    /// 同原VT锁内，只有可表示且非MAX的同stamp才旁路重复精确比较。
    pub(super) fn matches(
        &self,
        buffer: &TerminalBuffer,
        start: (u16, u16),
        end: (u16, u16),
    ) -> bool {
        if let Some(key) = cache_key(buffer)
            && self.last_checked.load(Ordering::Relaxed) == key
        {
            return true;
        }
        if !self.matches_screen(buffer.parser.screen(), start, end) {
            return false;
        }
        self.last_checked
            .store(cache_key(buffer).unwrap_or(usize::MAX), Ordering::Relaxed);
        true
    }

    /// 比较无分配；忽略颜色/字重等属性，仅核文字及影响复制/宽格的事实。
    /// 相等不代表稳定RowID；观察前A→B→A或同文换行仍不可区分。
    fn matches_screen(&self, screen: &vt100::Screen, start: (u16, u16), end: (u16, u16)) -> bool {
        if self.grid != screen.size() || self.alternate != screen.alternate_screen() {
            return false;
        }
        let (start, end) = ordered_cells(start, end);
        let mut cells = self.cells.iter();
        let mut wrapped = self.wrapped.iter();
        for row in start.0..=end.0 {
            if row < end.0 && wrapped.next().copied() != Some(screen.row_wrapped(row)) {
                return false;
            }
            let (left, right) = row_columns(row, start, end, self.grid.1);
            for col in left..=right {
                let (Some(old), Some(current)) = (cells.next(), screen.cell(row, col)) else {
                    return false;
                };
                if old.contents() != current.contents()
                    || old.is_wide() != current.is_wide()
                    || old.is_wide_continuation() != current.is_wide_continuation()
                {
                    return false;
                }
            }
        }
        cells.next().is_none() && wrapped.next().is_none()
    }
}

#[cfg(test)]
mod tests;
