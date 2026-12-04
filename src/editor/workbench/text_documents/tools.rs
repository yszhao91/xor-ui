//! 文件工具贡献仅是命令投影，不携带编辑状态或业务算法。
use super::*;
impl EditorWorkbench {
    /// 焦点只选择工具上下文，不切换或复制任何领域作者。
    pub fn activate_text_document_context(&self, path: &str) {
        self.with_state(|s| s.active_text_path = Some(path.into()));
    }
    /// 活动文本必须仍然可见；场景页激活后返回None，恢复该领域的工具。
    pub fn active_text_document_path(&self) -> Option<String> {
        let surfaces = self.text_document_surfaces();
        self.read_state(|s| {
            s.active_text_path
                .as_ref()
                .filter(|p| surfaces.iter().any(|d| &d.path == *p))
                .cloned()
        })
        .or_else(|| surfaces.first().map(|d| d.path.clone()))
    }
    /// 同一工具贡献同时驱动Sidebar工具库和Ribbon；更新按内容去重。
    pub fn set_document_tool_contribution(
        &self,
        contribution: Option<(String, Vec<crate::CommandPaletteItem>)>,
    ) -> bool {
        self.with_state(|s| {
            if s.document_tools == contribution {
                return false;
            }
            s.document_tools = contribution;
            s.document_tools_revision = s.document_tools_revision.wrapping_add(1);
            true
        })
    }
}
