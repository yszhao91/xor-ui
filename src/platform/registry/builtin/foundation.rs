//! 原组件注册表的Foundation分区；描述公开API合同，不代替实际交互验收。
use super::super::*;
use ComponentCapability as C;
use ComponentCategory as G;
use ComponentRole as R;
pub(super) fn descriptors() -> Vec<ComponentDescriptor> {
    vec![
        component!(
            "runtime",
            "UiRuntime",
            G::Foundation,
            R::Infrastructure,
            [
                C::Pointer,
                C::Keyboard,
                C::Focus,
                C::TextInput,
                C::Overlay,
                C::DragDrop
            ]
        ),
        component!("theme", "Theme", G::Foundation, R::Infrastructure, []),
        component!(
            "i18n",
            "I18n",
            G::Foundation,
            R::Infrastructure,
            [C::Localization]
        ),
        component!("text", "TypographyText", G::Foundation, R::Primitive, []),
    ]
}
