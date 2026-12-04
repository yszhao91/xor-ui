//! 原 AI 多行输入的候选目录、浮层与键盘交互装配。
use super::*;
use crate::core::{EventCtx, EventPropagation, KeyCode, PointerPhase, UiEvent};
use crate::editor::workbench::{EditorAiSuggestion, EditorAiSuggestionKind, EditorWorkbench};
#[path = "composer/catalog.rs"]
mod catalog;
#[path = "composer/geometry.rs"]
mod geometry;
#[path = "composer/interaction.rs"]
mod interaction;
#[path = "composer/rendering.rs"]
mod rendering;
#[path = "composer/scroll.rs"]
mod scroll;
pub(in crate::editor::workbench) use catalog::refresh;
#[cfg(test)]
#[path = "composer/tests.rs"]
mod tests;
