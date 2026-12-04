//! 混合文档入口及作者保护提示，跟随共有界面的语言选择。
use super::Language;
use std::collections::HashMap;
pub(super) fn messages(language: Language) -> HashMap<&'static str, &'static str> {
    [
        ("editor.documents.file_mutation_docking", "文件移动或删除尚未完成，请等待后再将文本移到其他窗口", "A file move or delete is still in progress; wait before moving text to another window"),
        ("editor.documents.cross_window_file_mutation", "文件在其他窗口或正在停靠；请先移回当前窗口并完成停靠，再移动或删除。跨窗移动和删除尚未支持", "This file is in another window or is being docked. Move it back to this window and finish docking before moving or deleting it; cross-window move and delete are not supported yet"),
        ("editor.documents.suspended_text", "文件仍由其他工作区的文本缓冲持有，请切回该工作区处理", "This file belongs to a text buffer in another workspace; activate that workspace first"),
        ("editor.documents.already_open", "文档已打开，请在当前编辑器切换工作流", "The document is open; change its workflow in the current editor"),
        ("editor.documents.reader_busy", "正在打开文件或排空已取消的Reader，请完成后重试", "A document is loading or draining after cancellation; wait before retrying"),
        ("editor.documents.reader_stopped", "文件编辑器加载任务已中断", "The document loading task was interrupted"),
        ("editor.documents.query_limit", "文档查询limit必须在1..256之间", "The document query limit must be between 1 and 256"),
        ("editor.documents.buffer_missing", "文本缓冲尚未打开，请先打开文件", "The text buffer is not open; open the file first"),
        ("editor.documents.text_limit", "文本超过64KiB UTF-8预算，请在文本编辑区处理更大的文件", "The text exceeds the 64 KiB UTF-8 budget"),
        ("editor.documents.buffer_conflict", "文本已有新修改，请重新读取当前缓冲再提交", "The buffer changed; read its current content before retrying"),
        ("editor.clipboard.selection_limit", "选文超过2MiB剪贴板预算，请缩小选区", "The selection exceeds the 2 MiB clipboard limit"),
        ("editor.clipboard.selection_invalid", "选区位置已失效，请重新选择", "The selection no longer matches this text; select again"),
        ("editor.documents.finish_ime", "请先完成或取消输入法组合，再修改此文本", "Finish or cancel IME composition before modifying this text"),
        ("editor.documents.ambiguous_project", "此文件属于多个已打开项目，请激活目标项目后使用项目相对路径打开", "The file belongs to multiple open projects; activate the target project and open its relative path"),
        ("editor.documents.file_in_use", "请先关闭对应领域文档或完成文件加载，再移动、删除或覆盖文件", "Close the owning document or finish loading before moving, deleting, or overwriting the file"),
        ("editor.documents.unsaved_text", "请先保存或关闭相应文本，再移动或删除", "Save or close the unsaved text before moving or deleting it"),
        ("editor.documents.text_owner_write", "打开的文本请通过原编辑缓冲修改后保存，不能绕过作者覆盖文件", "Edit and save the open text buffer instead of overwriting its file"),
        ("editor.documents.activate_first", "请先切回对应文档编辑区再执行领域操作", "Activate the owning document editor before using this command"),
        ("editor.documents.busy", "正在准备文件工作区，请完成或取消后重试", "A file workspace is being prepared; finish or cancel it before retrying"),
        ("editor.documents.relative_project", "相对文件路径需要已打开的项目", "Relative file paths require an open project"),
        ("editor.documents.utf8_path", "文件路径必须是UTF-8", "The file path must be UTF-8"),
        ("editor.documents.file_only", "文件打开只接受真实文件；目录请使用项目打开", "Open File requires a file; use Open Project for directories"),
        ("editor.documents.parent_missing", "文件没有可用父目录", "The file has no usable parent directory"),
        ("editor.documents.file_transaction", "文件事务尚未完成，请完成后再打开领域文档", "Finish the pending file transaction before opening a document"),
        ("editor.documents.options_unsupported", "当前文件编辑器不支持这些启动选项", "This editor does not support these startup options"),
        ("editor.documents.project_not_ready", "文件目录会话未准备", "The file workspace is not ready"),
        ("editor.documents.outside_project", "文件不属于当前项目", "The file is outside the current project"),
        ("editor.documents.route_missing", "文件路由未注册", "No file route is registered"),
        ("editor.documents.scope_changed", "文件工作区未完成或上下文已变化，打开意图已取消", "The workspace failed or its context changed; the file open was cancelled"),
    ].into_iter().map(|(key, zh, en)| (key, if language == Language::ZhCn { zh } else { en })).collect()
}
