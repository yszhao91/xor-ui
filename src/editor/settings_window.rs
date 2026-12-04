//! 编辑器设置独立窗口及其宿主协议。
//!
//! xor-ui 定义可复用内容与类型化动作，原生窗口的创建、定位和生命周期由
//! 宿主负责，避免把系统窗口错误实现成父画布内浮层。

use serde::{Deserialize, Serialize};

use super::{
    EditorInspector, EditorSettingKind, EditorSettingValue, EditorSettingsModel,
    InspectorComponent, InspectorDocument, InspectorEditorKind, InspectorProperty,
    InspectorSession, InspectorValue,
};
use crate::core::{
    ApplicationAction, Component, ComponentTransform, EventCtx, EventPropagation, LayoutProps,
    PointerPhase, Rect, Transform2D, UIRenderContext, UiEvent, t,
};
use crate::impl_component_layout_props;

#[cfg(test)]
mod action_tests;
mod actions;
#[cfg(test)]
mod choice_tests;
#[cfg(test)]
mod keyboard_save_tests;
mod lifecycle;
mod model;
mod presentation;
mod protocol;
mod rendering;
mod secret;
#[cfg(test)]
mod secret_tests;
mod settings_chrome;
mod settings_render;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod tests;
mod window;

use model::{inspector_from_model, model_from_inspector};

pub use protocol::{
    EDITOR_SETTINGS_APPLY_ACTION, EDITOR_SETTINGS_CLOSE_ACTION, EDITOR_SETTINGS_OPEN_ACTION,
    EditorSettingsWindowRequest,
};
pub use secret::EditorSecretEdit;

/// 原生设置窗口的根内容组件。
pub struct EditorSettingsWindow {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    model: EditorSettingsModel,
    chrome: settings_chrome::SettingsChrome,
    actions: crate::Toolbar,
    inspector: EditorInspector,
    presentation: Option<(String, String)>,
    feedback: Option<String>,
    secret: Option<secret::SecretField>,
    model_change: Option<secret::ModelChange>,
    leading_choice: Option<presentation::LeadingChoice>,
    advanced_fields: Vec<String>,
    advanced_title: String,
}
