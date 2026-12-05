//! 原组件注册表的Feedback分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "tooltip",
            "Tooltip",
            G::Feedback,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Overlay, C::Localization]
        ),
        component!(
            "popover",
            "Popover",
            G::Feedback,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
        component!(
            "modal",
            "Modal",
            G::Feedback,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
        component!(
            "drawer",
            "Drawer",
            G::Feedback,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
        component!(
            "status-bar",
            "StatusBar",
            G::Feedback,
            R::Composite,
            [C::Pointer, C::Localization]
        ),
        component!("alert", "Alert", G::Feedback, R::Primitive, [C::Pointer]),
    ]
}
