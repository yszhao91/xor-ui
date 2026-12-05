//! 原组件注册表的Workbench分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "terminal",
            "TerminalView",
            G::Workbench,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::TextInput, C::Scroll]
        ),
        component!(
            "window-chrome",
            "WindowChrome",
            G::Workbench,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Localization]
        ),
        component!(
            "dock",
            "DockLayout",
            G::Workbench,
            R::Infrastructure,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop]
        ),
        component!(
            "editor-workbench",
            "EditorWorkbench",
            G::Workbench,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop]
        ),
        component!(
            "editor-inspector",
            "EditorInspector",
            G::Workbench,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DataBinding]
        ),
    ]
}
