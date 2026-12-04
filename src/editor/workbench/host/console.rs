//! Console transcript 与 Output Log 共用的结构化记录契约。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorConsoleLevel {
    Info,
    Warning,
    Error,
}

/// 控制台记录的语义类型；命令回显与宿主输出必须保持可区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorConsoleEntryKind {
    Command,
    Output,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorConsoleEntry {
    pub source: String,
    pub message: String,
    pub level: EditorConsoleLevel,
    pub kind: EditorConsoleEntryKind,
}

impl EditorConsoleEntry {
    pub fn new(
        source: impl Into<String>,
        message: impl Into<String>,
        level: EditorConsoleLevel,
    ) -> Self {
        Self {
            source: source.into(),
            message: message.into(),
            level,
            kind: EditorConsoleEntryKind::Output,
        }
    }

    /// 创建一条用户实际提交的命令记录。
    pub fn command(command: impl Into<String>) -> Self {
        Self {
            source: "xor>".to_string(),
            message: command.into(),
            level: EditorConsoleLevel::Info,
            kind: EditorConsoleEntryKind::Command,
        }
    }
}
