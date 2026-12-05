//! 原组件注册表的Navigation分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "navigation-rail",
            "NavigationRail",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Scroll]
        ),
        component!(
            "command-palette",
            "CommandPalette",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::TextInput, C::Overlay]
        ),
        component!(
            "menu",
            "Menu",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
        component!(
            "dropdown",
            "Dropdown",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
        component!(
            "tabs",
            "Tabs",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop, C::Scroll]
        ),
    ]
}
