//! 菜单、快捷键与宿主请求共用的命令出口。

use super::super::*;
use crate::editor::workbench::host::{
    EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION, EditorProjectFileDialogOperation,
    EditorProjectFileDialogRequest,
};

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn dispatch_host_command(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        command: EditorWorkbenchCommand,
    ) {
        if let Some(request) = EditorProjectFileDialogRequest::from_command(&command) {
            let supported = matches!(
                request.operation,
                EditorProjectFileDialogOperation::OpenProject
                    | EditorProjectFileDialogOperation::SaveProjectAs
            );
            if let Some(action) = request.into_application_action()
                && action.name == EDITOR_PROJECT_FILE_DIALOG_REQUEST_ACTION
                && supported
            {
                ctx.submit_action(action);
            }
        }
        self.dispatch_action(EditorAction::QueueHostCommand(command));
    }
}
