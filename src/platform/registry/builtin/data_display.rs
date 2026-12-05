//! 原组件注册表的DataDisplay分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "list",
            "List",
            G::DataDisplay,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Scroll]
        ),
        component!(
            "tree",
            "Tree",
            G::DataDisplay,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop, C::Scroll]
        ),
        component!(
            "table",
            "Table",
            G::DataDisplay,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Scroll, C::DataBinding]
        ),
        component!(
            "property-grid",
            "PropertyGrid",
            G::DataDisplay,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DataBinding]
        ),
        component!("tag", "Tag", G::DataDisplay, R::Primitive, [C::Pointer]),
        component!(
            "asset-item",
            "AssetItemView",
            G::DataDisplay,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop]
        ),
    ]
}
