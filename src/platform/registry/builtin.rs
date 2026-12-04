//! 共享公共组件的能力目录；只描述已经存在的真实交互。
use super::*;
/// 返回 xor-ui 当前稳定公共组件的事实目录。
pub fn builtin_component_descriptors() -> Vec<ComponentDescriptor> {
    use ComponentCapability as C;
    use ComponentCategory as G;
    use ComponentRole as R;
    use ComponentStability::Stable as S;

    macro_rules! component {
        ($id:literal, $name:literal, $category:expr, $role:expr, [$($capability:expr),*]) => {
            ComponentDescriptor::new(
                concat!("xor-ui.", $id), $name, $category, $role, S, [$($capability),*],
            )
        };
    }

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
            "navigation-rail",
            "NavigationRail",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::Scroll]
        ),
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
        component!(
            "command-palette",
            "CommandPalette",
            G::Navigation,
            R::Composite,
            [C::Pointer, C::Keyboard, C::TextInput, C::Overlay]
        ),
        component!("container", "Container", G::Layout, R::Composite, []),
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
        component!(
            "dock",
            "DockLayout",
            G::Workbench,
            R::Infrastructure,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop]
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
            "AssetItem",
            G::DataDisplay,
            R::Composite,
            [C::Pointer, C::Keyboard, C::Focus, C::DragDrop]
        ),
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
        component!(
            "canvas",
            "Canvas",
            G::Visualization,
            R::Infrastructure,
            [
                C::Pointer,
                C::Keyboard,
                C::Focus,
                C::DragDrop,
                C::Scroll,
                C::Canvas
            ]
        ),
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
    ]
}
