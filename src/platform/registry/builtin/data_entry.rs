//! 原组件注册表的DataEntry分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "input",
            "Input",
            G::DataEntry,
            R::Primitive,
            [
                C::Pointer,
                C::Keyboard,
                C::Focus,
                C::TextInput,
                C::Localization
            ]
        ),
        component!(
            "input-number",
            "InputNumber",
            G::DataEntry,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::TextInput]
        ),
        component!(
            "checkbox",
            "Checkbox",
            G::DataEntry,
            R::Primitive,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "radio",
            "Radio",
            G::DataEntry,
            R::Primitive,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "select",
            "Select",
            G::DataEntry,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
        component!(
            "slider",
            "Slider",
            G::DataEntry,
            R::Primitive,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "switch",
            "Switch",
            G::DataEntry,
            R::Primitive,
            [C::Pointer, C::Keyboard, C::Focus]
        ),
        component!(
            "color-picker",
            "ColorPicker",
            G::DataEntry,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Overlay]
        ),
    ]
}
