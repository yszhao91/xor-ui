//! Menu showcase.

use super::layout_helpers::*;
use xor_ui::VBox;
use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Point, Rect, TextAlign, TextBaseline, UIRenderContext, UiEvent};
use xor_ui::impl_component_layout_props;
use xor_ui::navigation::{Menu, MenuConfig, MenuItem, MenuMode, MenuTheme};

pub struct MenuShowcase {
    pub container: VBox,
}

#[derive(Debug, Clone, Copy)]
enum MenuDemoKind {
    Horizontal,
    Vertical,
}

struct MenuDemoSurface {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    size: (f32, f32),
    kind: MenuDemoKind,
    open_key: Option<String>,
    clicked_key: Option<String>,
}

impl MenuDemoSurface {
    fn horizontal() -> Self {
        Self::new(MenuDemoKind::Horizontal, 760.0, 170.0)
    }

    fn vertical() -> Self {
        Self::new(MenuDemoKind::Vertical, 320.0, 250.0)
    }

    fn new(kind: MenuDemoKind, width: f32, height: f32) -> Self {
        Self {
            transform: ComponentTransform::new(),
            layout_props: LayoutProps::default(),
            size: (width, height),
            kind,
            open_key: None,
            clicked_key: None,
        }
    }

    fn menu_items() -> Vec<MenuItem> {
        vec![
            MenuItem::new("file", "File").width(72.0).children(vec![
                MenuItem::new("new", "New"),
                MenuItem::new("open", "Open"),
                MenuItem::new("save", "Save"),
            ]),
            MenuItem::new("edit", "Edit").width(72.0).children(vec![
                MenuItem::new("undo", "Undo"),
                MenuItem::new("redo", "Redo"),
                MenuItem::new("duplicate", "Duplicate"),
            ]),
            MenuItem::new("view", "View").width(72.0).children(vec![
                MenuItem::new("layout", "Reset Layout"),
                MenuItem::new("zoom", "Zoom To Fit"),
            ]),
            MenuItem::new("window", "Window").width(92.0).children(vec![
                MenuItem::new("hierarchy", "Hierarchy"),
                MenuItem::new("project", "Project"),
                MenuItem::new("console", "Console"),
            ]),
        ]
    }

    fn menu(&self) -> Menu {
        let (mode, theme, x, y, width, height) = match self.kind {
            MenuDemoKind::Horizontal => (
                MenuMode::Horizontal,
                MenuTheme::Dark,
                16.0,
                18.0,
                520.0,
                36.0,
            ),
            MenuDemoKind::Vertical => (
                MenuMode::Vertical,
                MenuTheme::Light,
                16.0,
                16.0,
                220.0,
                34.0,
            ),
        };

        let mut menu = Menu::new(
            MenuConfig {
                mode,
                theme,
                selectable: true,
                item_height: height,
                dropdown_width: 184.0,
            },
            Self::menu_items(),
        )
        .position(x, y)
        .size(width, height);
        menu.set_open_key(self.open_key.clone());
        menu.update_transform(&Transform2D::identity());
        menu
    }
}

impl Component for MenuDemoSurface {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.fill_rounded_rect(
            Rect::new(0.0, 0.0, self.size.0, self.size.1),
            self.size.0,
            self.size.1,
            6.0,
            [0.965, 0.97, 0.982, 1.0],
        );

        if matches!(self.kind, MenuDemoKind::Horizontal) {
            ctx.fill_rounded_rect(
                Rect::new(16.0, 18.0, self.size.0 - 32.0, 36.0),
                self.size.0 - 32.0,
                36.0,
                4.0,
                [0.08, 0.09, 0.11, 1.0],
            );
        }

        let mut menu = self.menu();
        Component::render(&mut menu, ctx);

        let text = self.clicked_key.as_deref().unwrap_or("click a menu item");
        ctx.draw_text(
            text,
            Point::new(16.0, self.size.1 - 22.0),
            TextAlign::Left,
            TextBaseline::Middle,
            [0.22, 0.26, 0.34, 0.76],
            12.0,
        );
    }

    fn handle_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let mut menu = self.menu();
        let result = Component::handle_event(&mut menu, ctx, event);
        if result == EventPropagation::Stop {
            self.open_key = menu.current_open_key().map(str::to_string);
            if let Some(clicked) = menu.take_clicked_key() {
                self.clicked_key = Some(clicked);
            }
        }
        result
    }
}

impl MenuShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Menu",
            "Interactive navigation menus for editor commands and panel navigation.",
        );

        let mut horizontal_section = create_example_section(
            "Horizontal Menu",
            "Click a top-level command to open a menu.",
        );
        horizontal_section.add_child(Box::new(MenuDemoSurface::horizontal()));
        container.add_child(Box::new(horizontal_section));

        let mut vertical_section = create_example_section(
            "Vertical Menu",
            "Use a vertical menu for settings and panels.",
        );
        vertical_section.add_child(Box::new(MenuDemoSurface::vertical()));
        container.add_child(Box::new(vertical_section));

        container.layout_children();
        Self { container }
    }
}
