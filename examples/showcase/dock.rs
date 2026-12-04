//! Dock showcase for professional multi-panel workspaces.

use std::sync::Arc;

use super::layout_helpers::*;
use xor_ui::Component;
use xor_ui::core::{
    DockLayout, DockNode, Point, Rect, SplitDirection, TextAlign, TextBaseline, UIRenderContext,
};
use xor_ui::layout::VBox;
use xor_ui::navigation::Tab;

pub struct DockShowcase {
    pub container: VBox,
}

impl DockShowcase {
    pub fn for_viewport(viewport_width: f32) -> Self {
        let width = (viewport_width - 136.0).clamp(280.0, 1100.0);
        let mut container = create_showcase_page(
            "Dock - Professional workspaces",
            "Review split resizing, tab activation and closing, drag thresholds, edge and center drop zones, and application-owned panel rendering.",
        );

        let mut workspace = create_example_section(
            "Tooling workspace",
            "Drag a tab to reveal docking targets, resize either split from its handle, or merge tabs into another panel. Editor uses this same DockLayout implementation.",
        );
        let mut workspace_stage = create_horizontal_example_container();
        workspace_stage.add_child(Box::new(review_dock(width, 420.0)));
        workspace_stage.layout_children();
        workspace.add_child(Box::new(workspace_stage));
        workspace.layout_children();
        container.add_child(Box::new(workspace));

        container.layout_children();
        Self { container }
    }
}

fn review_dock(width: f32, height: f32) -> DockLayout {
    let root = if width < 560.0 {
        let scene = DockNode::Panel {
            id: "scene".to_string(),
            tabs: vec![Tab::new("scene", "Scene"), Tab::new("game", "Game preview")],
            active_tab: 0,
            container: xor_ui::DockContainerMetadata::default(),
        };
        let tools = DockNode::Panel {
            id: "hierarchy".to_string(),
            tabs: vec![
                Tab::new("hierarchy", "Hierarchy"),
                Tab::new("inspector", "Inspector"),
            ],
            active_tab: 0,
            container: xor_ui::DockContainerMetadata::default(),
        };
        DockNode::new_split(
            "root".to_string(),
            SplitDirection::Vertical,
            0.68,
            scene,
            tools,
        )
    } else {
        let hierarchy = DockNode::new_panel(
            "hierarchy".to_string(),
            Tab::new("hierarchy", "Scene hierarchy"),
        );
        let scene = DockNode::Panel {
            id: "scene".to_string(),
            tabs: vec![Tab::new("scene", "Scene"), Tab::new("game", "Game preview")],
            active_tab: 0,
            container: xor_ui::DockContainerMetadata::default(),
        };
        let inspector =
            DockNode::new_panel("inspector".to_string(), Tab::new("inspector", "Inspector"));
        let center = DockNode::new_split(
            "main".to_string(),
            SplitDirection::Horizontal,
            0.70,
            scene,
            inspector,
        );
        DockNode::new_split(
            "root".to_string(),
            SplitDirection::Horizontal,
            0.24,
            hierarchy,
            center,
        )
    };

    let renderer = Arc::new(|panel_id: &str, rect: Rect, ctx: &mut UIRenderContext| {
        render_review_panel(panel_id, rect, ctx);
    });
    let mut dock = DockLayout::new(Rect::new(0.0, 0.0, width, height))
        .with_root(root)
        .with_panel_renderer(renderer);
    dock.layout();
    dock
}

#[cfg(test)]
mod tests;

#[path = "dock/panels.rs"]
mod panels;
use panels::render_review_panel;
