//! 只声明工具菜单范围；命令资格、基础菜单及作者状态继续由原宿主持有。
use super::*;

impl SceneEditModeDescriptor {
    /// 明确限定Ribbon/Shelf分类，并关闭未声明的静态工具兜底。
    /// 未声明则继承模式栈内最近的明确范围；空集合明确只显示贡献工具。
    pub fn tool_menu_scope<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'static, str>>,
    {
        self.tool_menu_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    pub(in crate::editor::workbench) fn declared_tool_menus(&self) -> Option<&[Cow<'static, str>]> {
        self.tool_menu_keys.as_deref()
    }
}
