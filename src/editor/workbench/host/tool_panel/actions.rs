//! 工具面板操作描述与宿主请求快照。

use std::collections::BTreeMap;

use super::{
    EditorToolActionId, EditorToolPanelId, EditorToolRowId, EditorToolTableId, EditorToolValue,
    EditorToolValueId,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EditorToolActionStyle {
    Primary,
    #[default]
    Secondary,
}

/// 按钮只公开稳定 action id，不携带宿主命令名称。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolActionSpec {
    pub id: EditorToolActionId,
    pub label: String,
    pub style: EditorToolActionStyle,
    pub enabled: bool,
    pub visible: bool,
}

impl EditorToolActionSpec {
    pub fn new(id: impl Into<EditorToolActionId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            style: EditorToolActionStyle::Secondary,
            enabled: true,
            visible: true,
        }
    }
}

pub type EditorToolValues = BTreeMap<EditorToolValueId, EditorToolValue>;
pub type EditorToolTableSelections = BTreeMap<EditorToolTableId, Vec<EditorToolRowId>>;

/// UI 在触发操作时生成的完整、可审计快照。
///
/// 宿主根据 `(panel_id, action_id)` 自行映射命令，xor-ui 不解释其业务含义。
#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolActionRequest {
    pub panel_id: EditorToolPanelId,
    pub action_id: EditorToolActionId,
    pub revision: u64,
    pub values: EditorToolValues,
    pub table_selections: EditorToolTableSelections,
}

/// 单个 retained 字段发生有效变化时提交给宿主的请求。
#[derive(Debug, Clone, PartialEq)]
pub struct EditorToolValueChangeRequest {
    pub panel_id: EditorToolPanelId,
    pub value_id: EditorToolValueId,
    pub revision: u64,
    pub value: Option<EditorToolValue>,
}

/// 表格选择变化请求。行 ID 与表格 ID 均来自宿主发布的稳定模型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorToolTableSelectionRequest {
    pub panel_id: EditorToolPanelId,
    pub table_id: EditorToolTableId,
    pub revision: u64,
    pub selected_rows: Vec<EditorToolRowId>,
}

/// xor-ui 输出的统一工具面板事件，不包含任何宿主命令语义。
#[derive(Debug, Clone, PartialEq)]
pub enum EditorToolPanelRequest {
    ValueChanged(EditorToolValueChangeRequest),
    TableSelectionChanged(EditorToolTableSelectionRequest),
    Action(EditorToolActionRequest),
}
