//! catalog：复用原类型和状态，保留原执行顺序。
use super::*;

impl AppState {
    /// 根据 active_tab 创建对应的 showcase 容器
    pub(super) fn create_showcase_container(
        &self,
        window_width: f32,
        window_height: f32,
    ) -> Box<dyn Component> {
        use showcase::*;
        match self.active_tab.as_str() {
            "button" => {
                let showcase = ButtonShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "checkbox" => {
                let showcase = CheckboxShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "radio" => {
                let showcase = RadioShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "select" => {
                let showcase = SelectShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "input" => {
                let showcase = InputShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "alert" => {
                let showcase = AlertShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "tag" => {
                let showcase = TagShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "menu" => {
                let showcase = MenuShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "dropdown" => {
                let showcase = DropdownShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "tooltip" => {
                let showcase = TooltipShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "popover" => {
                let showcase = PopoverShowcase::for_viewport(window_width);
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "drawer" => {
                let showcase = DrawerShowcase::for_viewport(window_width);
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "slider" => {
                let showcase = SliderShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "switch" => {
                let showcase = SwitchShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "card" => {
                let showcase = CardShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "tabs" => {
                let showcase = TabsShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "layout" => {
                let showcase = LayoutShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "scrollview" => {
                let showcase = ScrollViewShowcase::for_viewport(window_width);
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "list" => {
                let showcase = ListShowcase::for_viewport(window_width);
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "style" => {
                let showcase = StyleShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "text" => {
                let showcase = TextShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "icon" => {
                let showcase = IconShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "modal" => {
                let showcase = ModalShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "canvas" => {
                let showcase = CanvasShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "tree" => {
                let showcase = TreeShowcase::new();
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "table" => {
                let showcase = TableShowcase::for_viewport(window_width);
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "dock" => {
                let showcase = DockShowcase::for_viewport(window_width);
                Self::wrap_showcase_content(Box::new(showcase.container))
            }
            "editor" => {
                let available_width = window_width.max(320.0);
                let editor_height = (window_height - TAB_BAR_HEIGHT).max(560.0);
                let showcase = EditorShowcase::for_viewport(available_width, editor_height);
                Self::wrap_editor_content(Box::new(showcase.container))
            }
            _ => {
                let available_width = window_width.max(320.0);
                let editor_height = (window_height - TAB_BAR_HEIGHT).max(560.0);
                let showcase = EditorShowcase::for_viewport(available_width, editor_height);
                Self::wrap_editor_content(Box::new(showcase.container))
            }
        }
    }

    pub(super) fn main_tab_items() -> Vec<Tab> {
        vec![
            Tab::new("editor", t("showcase.editor")),
            Tab::new("button", t("showcase.button")),
            Tab::new("checkbox", t("showcase.checkbox")),
            Tab::new("radio", t("showcase.radio")),
            Tab::new("select", t("showcase.select")),
            Tab::new("input", t("showcase.input")),
            Tab::new("alert", t("showcase.alert")),
            Tab::new("tag", t("showcase.tag")),
            Tab::new("menu", t("showcase.menu")),
            Tab::new("dropdown", t("showcase.dropdown")),
            Tab::new("tooltip", t("showcase.tooltip")),
            Tab::new("popover", t("showcase.popover")),
            Tab::new("drawer", t("showcase.drawer")),
            Tab::new("tabs", t("showcase.tabs")),
            Tab::new("layout", t("showcase.layout")),
            Tab::new("scrollview", t("showcase.scrollview")),
            Tab::new("list", t("showcase.list")),
            Tab::new("style", t("showcase.style")),
            Tab::new("text", t("showcase.text")),
            Tab::new("icon", t("showcase.icon")),
            Tab::new("modal", t("showcase.modal")),
            Tab::new("slider", t("showcase.slider")),
            Tab::new("switch", t("showcase.switch")),
            Tab::new("card", t("showcase.card")),
            Tab::new("canvas", t("showcase.canvas")),
            Tab::new("tree", t("showcase.tree")),
            Tab::new("table", t("showcase.table")),
            Tab::new("dock", t("showcase.dock")),
        ]
    }
}
