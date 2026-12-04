//! 命令记录与持续日志的原有界存储；错误的双通道发布只有此归属。
use super::{EditorConsoleEntry, EditorConsoleLevel, EditorWorkbench};

impl EditorWorkbench {
    /// 追加命令结果；Console 只保留最近的有界 transcript。
    pub fn push_console_entry(&self, entry: EditorConsoleEntry) {
        self.with_state(|state| state.console.push_output(entry));
    }

    /// 清空可见输出但保留命令历史，行为与常见开发者控制台一致。
    pub fn clear_console(&self) {
        self.with_state(|state| state.console.clear_entries());
    }

    /// 返回当前会话的有界命令历史，供 `history` 命令和工具扩展使用。
    pub fn console_history(&self) -> Vec<String> {
        self.read_state(|state| state.console.history().to_vec())
    }

    /// 返回当前有界输出快照，便于测试、插件和诊断工具读取。
    pub fn console_entries(&self) -> Vec<EditorConsoleEntry> {
        self.read_state(|state| state.console.entries().to_vec())
    }

    /// 写入持续日志流；该流与命令 transcript 分离。
    pub fn push_log_entry(&self, entry: EditorConsoleEntry) {
        self.with_state(|state| state.output_log.push(entry));
    }

    pub fn clear_output_log(&self) {
        self.with_state(|state| state.output_log.clear());
    }

    pub fn output_log_entries(&self) -> Vec<EditorConsoleEntry> {
        self.read_state(|state| state.output_log.entries().to_vec())
    }

    /// 仅复制最新错误用于屏幕提示，不逐帧克隆整个日志。
    pub fn latest_output_error(&self) -> Option<EditorConsoleEntry> {
        self.read_state(|state| {
            state
                .output_log
                .entries()
                .iter()
                .rev()
                .find(|entry| entry.level == EditorConsoleLevel::Error)
                .cloned()
        })
    }

    /// 同一次领域错误写入可见日志与命令记录，屏幕提示复用原日志真值。
    /// 单独的日志/命令写入入口保持原语义；这里不创建额外缓存或错误队列。
    pub fn report_error(&self, source: impl Into<String>, message: impl Into<String>) {
        let entry = EditorConsoleEntry::new(source, message, EditorConsoleLevel::Error);
        self.with_state(|state| {
            state.console.push_output(entry.clone());
            state.output_log.push(entry);
        });
    }
}
