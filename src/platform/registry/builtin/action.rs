//! 原组件注册表的Action分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "button",
            "Button",
            G::Action,
            R::Primitive,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "button-group",
            "ButtonGroup",
            G::Action,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "toolbar",
            "Toolbar",
            G::Action,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "context-menu",
            "ContextMenu",
            G::Action,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
    ]
}
