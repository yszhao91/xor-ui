//! 工作台请求宿主打开项目文件对话框的稳定协议。

use serde::{Deserialize, Serialize};
use xor_ui::ApplicationAction;

use super::EditorWorkbenchCommand;

/// 宿主文件对话框请求对应的应用动作名称。
pub const EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION: &str = "editor.project_file_dialog.request";

/// 项目文件对话框操作，不泄漏桌面后端类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorProjectFileDialogOperation {
    OpenProject,
    SaveProjectAs,
}

/// xor-ui 工作台提交给原生宿主的项目文件选择请求。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorProjectFileDialogRequest {
    pub operation: EditorProjectFileDialogOperation,
    pub command_key: String,
}

impl EditorProjectFileDialogRequest {
    /// 只有尚未携带路径的项目命令才需要宿主显示文件选择器。
    pub fn from_command(command: &EditorWorkbenchCommand) -> Option<Self> {
        if command.payload.is_some() {
            return None;
        }
        let operation = match command.key.as_str() {
            "file/open_project" => EditorProjectFileDialogOperation::OpenProject,
            "file/save_project_as" => EditorProjectFileDialogOperation::SaveProjectAs,
            _ => return None,
        };
        Some(Self {
            operation,
            command_key: command.key.clone(),
        })
    }

    pub fn into_application_action(self) -> Option<ApplicationAction> {
        serde_json::to_string(&self).ok().map(|payload| {
            ApplicationAction::new(EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION).with_payload(payload)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pathless_open_project_command_becomes_typed_dialog_request() {
        let command = EditorWorkbenchCommand::new("file/open_project");
        let request = EditorProjectFileDialogRequest::from_command(&command).expect("request");
        let action = request.clone().into_application_action().expect("action");
        let decoded: EditorProjectFileDialogRequest =
            serde_json::from_str(action.payload.as_deref().expect("payload")).expect("decode");

        assert_eq!(action.name, EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION);
        assert_eq!(decoded, request);
    }

    #[test]
    fn open_project_with_path_does_not_request_another_dialog() {
        let command = EditorWorkbenchCommand::new("file/open_project")
            .with_payload(r#"{"path":"sample.xor"}"#);
        assert!(EditorProjectFileDialogRequest::from_command(&command).is_none());
    }

    #[test]
    fn pathless_save_as_command_becomes_typed_dialog_request() {
        let command = EditorWorkbenchCommand::new("file/save_project_as");
        let request = EditorProjectFileDialogRequest::from_command(&command).expect("request");

        assert_eq!(
            request.operation,
            EditorProjectFileDialogOperation::SaveProjectAs
        );
        assert_eq!(request.command_key, "file/save_project_as");
    }
}
