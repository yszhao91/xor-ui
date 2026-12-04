//! 设置窗口既有类型化宿主协议；保持动作名称和序列化形状。
use super::*;

pub const EDITOR_SETTINGS_OPEN_ACTION: &str = "editor.window.settings.open";
pub const EDITOR_SETTINGS_APPLY_ACTION: &str = "editor.window.settings.apply";
pub const EDITOR_SETTINGS_CLOSE_ACTION: &str = "editor.window.settings.close";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorSettingsWindowRequest {
    pub kind: EditorSettingKind,
}

impl EditorSettingsWindowRequest {
    pub fn new(kind: EditorSettingKind) -> Self {
        Self { kind }
    }

    pub fn into_application_action(self) -> ApplicationAction {
        ApplicationAction::new(EDITOR_SETTINGS_OPEN_ACTION).with_payload(
            serde_json::to_string(&self).expect("settings window request is serializable"),
        )
    }
}
