//! layout：复用原类型和状态，保留原执行顺序。
use super::*;

impl AppState {
    pub(super) fn wrap_showcase_content(content: Box<dyn Component>) -> Box<dyn Component> {
        Self::wrap_showcase_content_with_padding(content, SHOWCASE_SHELL_PADDING)
    }

    pub(super) fn wrap_editor_content(content: Box<dyn Component>) -> Box<dyn Component> {
        Self::wrap_showcase_content_with_padding(content, 0.0)
    }

    pub(super) fn wrap_showcase_content_with_padding(
        content: Box<dyn Component>,
        padding: f32,
    ) -> Box<dyn Component> {
        use xor_ui::layout::{Dimension, FlexDirection, Padding, VBox};

        let mut shell = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Column)
            .gap(0.0)
            .padding(Padding::all(padding));
        shell.add_child(content);
        shell.layout_children();
        Box::new(shell)
    }

    pub(super) fn build_root_container(
        &mut self,
        window_width: f32,
        window_height: f32,
    ) -> xor_ui::layout::container::Container {
        let content = self.create_showcase_container(window_width, window_height);
        self.build_root_container_with_content(window_width, window_height, content)
    }

    pub(super) fn build_root_container_with_content(
        &mut self,
        window_width: f32,
        window_height: f32,
        content: Box<dyn Component>,
    ) -> xor_ui::layout::container::Container {
        use xor_ui::layout::container::{Container, LayoutDirection};

        let content_height = (window_height - TAB_BAR_HEIGHT).max(0.0);
        let mut root =
            Container::new(window_width, window_height).with_direction(LayoutDirection::Vertical);

        let tabs_config = TabsConfig {
            active_key: self.active_tab.clone(),
            tab_type: TabType::Line,
            size: Size::Middle,
            ..Default::default()
        };
        let mut tabs =
            Tabs::new(tabs_config, Self::main_tab_items()).with_theme(TabsTheme::default());
        tabs.size = (window_width, TAB_BAR_HEIGHT);
        root.add_child(Box::new(tabs));

        let mut scroll_config = ScrollViewConfig {
            direction: ScrollDirection::Vertical,
            smooth_scroll: false,
            ..Default::default()
        };
        scroll_config.scrollbar.always_show = true;

        let mut scroll =
            ScrollView::with_bounds(scroll_config, 0.0, 0.0, window_width, content_height);
        scroll.add_child(content);
        scroll.layout_children();
        root.add_child(Box::new(scroll));

        root.layout_children();
        root
    }

    pub(super) fn rebuild_root_for_window(&mut self) {
        let (window_width, window_height) = match self.window.as_ref() {
            Some(window) => {
                let size = window.inner_size();
                let scale = window.scale_factor() as f32;
                (size.width as f32 / scale, size.height as f32 / scale)
            }
            None => return,
        };

        let root = self.build_root_container(window_width, window_height);
        self.runtime = Some(UiRuntime::new(root));
        self.dirty = true;
    }
}
