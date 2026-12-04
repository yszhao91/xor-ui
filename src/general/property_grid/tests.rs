//! 原PropertyGrid回归测试的公共夹具装配。
use super::*;
use crate::core::Theme;
use crate::core::component::Component;
use crate::core::transform::Transform2D;

fn inspector_grid() -> PropertyGrid {
    PropertyGrid::new(vec![PropertyGridSection::new(
        "render",
        "Render",
        vec![
            PropertyGridItem::boolean("visible", "Visible", true),
            PropertyGridItem::select("mode", "Mode", "Lit", ["Lit", "Wireframe"]),
            PropertyGridItem::color("tint", "Tint", [0.3, 0.5, 0.9, 1.0]),
            PropertyGridItem::vector("position", "Position", [1.0, 2.0, 3.0]),
        ],
    )])
    .position(20.0, 30.0)
}

mod interaction;
mod layout;
mod render;
