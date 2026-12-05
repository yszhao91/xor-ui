//! 原组件注册表的Layout分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!("container", "LayoutContainer", G::Layout, R::Composite, []),
        component!("flexbox", "FlexBox", G::Layout, R::Composite, []),
        component!("grid", "Grid", G::Layout, R::Composite, []),
        component!(
            "scroll-view",
            "ScrollView",
            G::Layout,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Scroll]
        ),
        component!(
            "splitter",
            "Splitter",
            G::Layout,
            R::Infrastructure,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
    ]
}
