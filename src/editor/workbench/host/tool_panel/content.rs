//! 工具面板 section、内容项与顶层快照。

use super::{
    EditorToolActionId, EditorToolActionRequest, EditorToolActionSpec, EditorToolField,
    EditorToolPanelId, EditorToolSectionId, EditorToolTable, EditorToolTableSelections,
    EditorToolValues,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorToolTextStyle {
    #[default]
    Plain,
    Muted,
    Monospace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolReadOnlyText {
    pub label: String,
    pub text: String,
    pub style: EditorToolTextStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorToolDiagnosticSeverity {
    Information,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolDiagnostic {
    pub code: String,
    pub severity: EditorToolDiagnosticSeverity,
    pub message: String,
    pub detail: String,
    pub target_value_id: Option<super::EditorToolValueId>,
}

/// 通用长任务的可视化阶段；宿主负责执行与状态推进。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorToolTaskState {
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

/// 工具面板中的结构化任务进度，不携带任何领域命令。
#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolTask {
    pub id: String,
    pub label: String,
    pub message: String,
    /// `None` 表示不确定进度，`Some` 必须位于 `0.0..=1.0`。
    pub progress: Option<f32>,
    pub state: EditorToolTaskState,
    pub cancellable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EditorToolPanelItem {
    ReadOnlyText(EditorToolReadOnlyText),
    Field(EditorToolField),
    Table(EditorToolTable),
    Diagnostics(Vec<EditorToolDiagnostic>),
    Task(EditorToolTask),
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolSection {
    pub id: EditorToolSectionId,
    pub title: String,
    pub description: String,
    pub collapsible: bool,
    pub collapsed: bool,
    pub visible: bool,
    pub items: Vec<EditorToolPanelItem>,
}

impl EditorToolSection {
    pub fn new(id: impl Into<EditorToolSectionId>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: String::new(),
            collapsible: false,
            collapsed: false,
            visible: true,
            items: Vec::new(),
        }
    }
}

/// 宿主权威的工具面板快照；revision 用于拒绝过期交互。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorToolPanelPresentation {
    #[default]
    Form,
    /// 紧凑源码管理视图；输入、表格与动作仍沿同一强类型请求合同。
    SourceControl,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolPanelModel {
    pub panel_id: EditorToolPanelId,
    pub revision: u64,
    pub title: String,
    pub summary: String,
    pub sections: Vec<EditorToolSection>,
    pub actions: Vec<EditorToolActionSpec>,
    pub presentation: EditorToolPanelPresentation,
}

impl EditorToolPanelModel {
    pub fn new(panel_id: impl Into<EditorToolPanelId>, title: impl Into<String>) -> Self {
        Self {
            panel_id: panel_id.into(),
            revision: 0,
            title: title.into(),
            summary: String::new(),
            sections: Vec::new(),
            actions: Vec::new(),
            presentation: EditorToolPanelPresentation::Form,
        }
    }

    pub fn current_values(&self) -> EditorToolValues {
        self.sections
            .iter()
            .flat_map(|section| section.items.iter())
            .filter_map(|item| match item {
                EditorToolPanelItem::Field(field) => {
                    field.value.clone().map(|value| (field.id.clone(), value))
                }
                _ => None,
            })
            .collect()
    }

    pub fn current_table_selections(&self) -> EditorToolTableSelections {
        self.sections
            .iter()
            .flat_map(|section| section.items.iter())
            .filter_map(|item| match item {
                EditorToolPanelItem::Table(table) => {
                    Some((table.id.clone(), table.selection.selected_rows.clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// 为可见且可用的 action 生成当前值快照，不产生宿主命令。
    pub fn action_request(
        &self,
        action_id: &EditorToolActionId,
    ) -> Option<EditorToolActionRequest> {
        self.actions
            .iter()
            .any(|action| &action.id == action_id && action.visible && action.enabled)
            .then(|| EditorToolActionRequest {
                panel_id: self.panel_id.clone(),
                action_id: action_id.clone(),
                revision: self.revision,
                values: self.current_values(),
                table_selections: self.current_table_selections(),
            })
    }
}
