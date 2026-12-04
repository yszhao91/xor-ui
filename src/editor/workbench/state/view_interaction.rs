//! 原视图瞬态值携带一次来源资格；仍是同一原值，不保存焦点或布局副本。
use crate::ComponentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::editor::workbench) struct ViewSource {
    pub(in crate::editor::workbench) owner: ComponentId,
    pub(in crate::editor::workbench) tab: ComponentId,
}
#[derive(Debug, Clone, PartialEq)]
pub(in crate::editor::workbench) struct ViewHover<T> {
    pub(in crate::editor::workbench) source: ViewSource,
    pub(in crate::editor::workbench) panel: String,
    pub(in crate::editor::workbench) value: T,
}
impl<T> ViewHover<T> {
    pub(in crate::editor::workbench) fn for_panel(&self, panel: &str) -> Option<&T> {
        (self.panel == panel).then_some(&self.value)
    }
}
impl<T: std::ops::Deref> std::ops::Deref for ViewHover<T> {
    type Target = T::Target;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
/// 没有命中只清本宿主原值；另一个宿主的Move不能用None覆盖来源。
pub(in crate::editor::workbench) fn replace_from<T: PartialEq>(
    value: &mut Option<ViewHover<T>>,
    next: Option<ViewHover<T>>,
    owner: ComponentId,
) -> bool {
    if next.is_none() && value.as_ref().is_some_and(|old| old.source.owner != owner) {
        return false;
    }
    if *value == next {
        return false;
    }
    *value = next;
    true
}
pub(in crate::editor::workbench) fn clear_from<T>(
    value: &mut Option<ViewHover<T>>,
    owner: ComponentId,
) -> bool {
    if value.as_ref().is_some_and(|old| old.source.owner == owner) {
        *value = None;
        true
    } else {
        false
    }
}
