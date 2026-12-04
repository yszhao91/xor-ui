//! 会话控制与单一时间线只保存瞬时视图状态；会话、工具与消息均由宿主发布。
use super::super::view_interaction::ViewHover;
use crate::core::{Rect, Transform2D};
use std::collections::HashSet;
/// 同一hover值的原目标资格；Context几何只用于撤销旧命中，不是布局/位置表。
#[derive(Debug, Clone, PartialEq)]
pub(in crate::editor::workbench) enum AiHoverTarget {
    Action(&'static str),
    Context {
        key: &'static str,
        bounds: Rect,
        parent: Transform2D,
        source: super::context_source::AiContextSource,
    },
}
impl AiHoverTarget {
    pub(in crate::editor::workbench) fn key(&self) -> &'static str {
        match self {
            Self::Action(key) | Self::Context { key, .. } => key,
        }
    }
}
impl std::ops::Deref for AiHoverTarget {
    type Target = str;
    fn deref(&self) -> &str {
        self.key()
    }
}

#[derive(Debug, Clone, Default)]
pub(in crate::editor::workbench) struct AiWorkbenchView {
    pub session_select: crate::Select,
    pub agent_select: crate::Select,
    pub actions: super::action_controls::AiActionControls,
    pub expanded_tools: HashSet<String>,
    /// 仅记录用户折叠的模型公开思考消息，原文仍归宿主消息。
    pub collapsed_reasoning: HashSet<String>,
    pub append_messages: HashSet<String>,
    pub restore_top: Option<f32>,
    pub source_conversation_id: String,
    /// 唯一hover来源receipt；Action仍由原Toolbar，Context由同一事实几何命中。
    pub hovered_action: Option<ViewHover<AiHoverTarget>>,
}

impl AiWorkbenchView {
    #[cfg(test)]
    pub(in crate::editor::workbench) fn action_hover(&self) -> Option<&'static str> {
        self.hovered_action.as_ref().map(|hover| hover.value.key())
    }
}
