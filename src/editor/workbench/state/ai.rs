//! AI 正文的临时布局与滚动状态；消息事实仍只归宿主模型。
use crate::core::Rect;
use crate::editor::workbench::EditorAiSuggestion;
use std::collections::HashMap;
mod action_controls;
mod completion_press;
mod context_source;
mod text_drag;
mod text_editing;
mod text_target;
mod workbench;
pub(in crate::editor::workbench) use completion_press::AiCompletionPress;
pub(in crate::editor::workbench) use context_source::{AiContextFact, AiContextSource};
pub(in crate::editor::workbench) use workbench::{AiHoverTarget, AiWorkbenchView};

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) enum AiPanelAction {
    Copy(String),
    CopyArguments(String),
    Approve(String),
    Reject(String),
    ExpandTool(String),
    ToggleReasoning(String),
    Prompt(usize),
    AddContext,
    CopyCode {
        message_id: String,
        source_range: std::ops::Range<usize>,
    },
}

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct AiPanelHit {
    pub rect: Rect,
    pub action: AiPanelAction,
}
#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct AiMarkdownHit {
    pub message_id: String,
    pub cache_key: String,
    pub origin: crate::core::Point,
    pub viewport: Rect,
}

#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) struct AiTranscriptViewState {
    edit_target: text_target::AiTranscriptEditTarget,
    pub workbench: AiWorkbenchView,
    pub offset_from_bottom: f32,
    pub max_offset: f32,
    pub drag: Option<(f32, f32)>,
    pub cache: HashMap<String, crate::MarkdownCache>,
    pub hits: Vec<AiPanelHit>,
    pub markdown_hits: Vec<AiMarkdownHit>,
    pub selection: Option<AiTextSelection>,
    pub suppress_selection_click: bool,
}

#[derive(Debug, Clone)]
pub(in crate::editor::workbench) struct AiTextSelection {
    pub cache_key: String,
    pub range: crate::data_display::MarkdownSelection,
    pub dragging: bool,
}

/// 补全仅缓存当前输入词段和候选投影；选择插入仍通过原 Input 的安全范围 API。
#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) struct AiComposerViewState {
    pub trigger: Option<(usize, usize, String)>,
    pub candidates: Vec<EditorAiSuggestion>,
    pub selected: usize,
    pub scroll_row: usize,
    pub dismissed: Option<(usize, usize, String)>,
    pub popup: Rect,
    pub row_capacity: usize,
    pub catalog_dirty: bool,
    pub source_revisions: (u64, u64),
    pub drag: Option<(f32, f32)>,
    pub suppress_click: bool,
}
