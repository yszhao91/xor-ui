//! 工作台进阶交互合同的轻量聚合；实现按职责拆分。
use super::*;
use crate::editor::workbench::host::{
    EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION, EditorProjectFileDialogOperation,
    EditorProjectFileDialogRequest,
};
use xor_ui::core::{Component, PointerButton, PointerPhase, UiEvent};
use xor_ui::{Theme, Transform2D, UIRenderContext, UiRuntime};

mod commands;
mod context_menu;
mod docking;
mod fixture;
mod menu;
