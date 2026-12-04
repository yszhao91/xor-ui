//! 类 HTML Canvas 2D 的持久显示列表 API。

use crate::core::{
    ImageHandle, Point, Rect, TextAlign, TextBaseline, Transform2D, UIRenderContext,
};

use super::paint::CanvasPaint;
use super::path::{CanvasFillRule, CanvasPath, CanvasPathQueryError};

mod measurement;

/// 线帽样式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasLineCap {
    #[default]
    Butt,
    Round,
    Square,
}

/// 线段连接样式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasLineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Debug, Clone)]
pub(crate) struct CanvasDrawState {
    pub transform: Transform2D,
    pub fill: CanvasPaint,
    pub stroke: CanvasPaint,
    pub global_alpha: f32,
    pub line_width: f32,
    pub line_cap: CanvasLineCap,
    pub line_join: CanvasLineJoin,
    pub text_align: TextAlign,
    pub text_baseline: TextBaseline,
    pub font_size: f32,
    pub clip_rect: Option<Rect>,
}

impl Default for CanvasDrawState {
    fn default() -> Self {
        Self {
            transform: Transform2D::identity(),
            fill: CanvasPaint::solid([0.0, 0.0, 0.0, 1.0]),
            stroke: CanvasPaint::solid([0.0, 0.0, 0.0, 1.0]),
            global_alpha: 1.0,
            line_width: 1.0,
            line_cap: CanvasLineCap::Butt,
            line_join: CanvasLineJoin::Miter,
            text_align: TextAlign::Left,
            text_baseline: TextBaseline::Top,
            font_size: 14.0,
            clip_rect: None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum CanvasCommand {
    FillPath {
        path: CanvasPath,
        state: CanvasDrawState,
        rule: CanvasFillRule,
    },
    StrokePath {
        path: CanvasPath,
        state: CanvasDrawState,
    },
    FillText {
        text: String,
        position: Point,
        state: CanvasDrawState,
    },
    DrawImage {
        handle: ImageHandle,
        rect: Rect,
        tint: [f32; 4],
        state: CanvasDrawState,
    },
}

#[derive(Debug, Clone)]
struct CanvasHitRegion {
    id: String,
    path: CanvasPath,
    transform: Transform2D,
    rule: CanvasFillRule,
}

/// Canvas 显示列表统计。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Canvas2DStats {
    pub commands: usize,
    pub hit_regions: usize,
    pub dropped_commands: u64,
    pub version: u64,
}

/// 持久的 Canvas 2D 绘图上下文。
///
/// API 与浏览器 Canvas 的核心状态模型一致：路径、画笔、变换与裁剪状态
/// 可以 `save/restore`；绘制调用被录制为显示列表并在后续帧重放。
pub struct Canvas2DContext {
    pub(crate) commands: Vec<CanvasCommand>,
    current_path: CanvasPath,
    state: CanvasDrawState,
    stack: Vec<CanvasDrawState>,
    hit_regions: Vec<CanvasHitRegion>,
    max_commands: usize,
    dropped_commands: u64,
    version: u64,
}

impl Canvas2DContext {
    pub fn new(max_commands: usize) -> Self {
        Self {
            commands: Vec::new(),
            current_path: CanvasPath::new(),
            state: CanvasDrawState::default(),
            stack: Vec::new(),
            hit_regions: Vec::new(),
            max_commands: max_commands.max(1),
            dropped_commands: 0,
            version: 0,
        }
    }

    pub fn clear(&mut self) {
        self.commands.clear();
        self.hit_regions.clear();
        self.current_path.clear();
        self.version = self.version.wrapping_add(1);
    }

    pub fn stats(&self) -> Canvas2DStats {
        Canvas2DStats {
            commands: self.commands.len(),
            hit_regions: self.hit_regions.len(),
            dropped_commands: self.dropped_commands,
            version: self.version,
        }
    }

    pub fn set_command_limit(&mut self, max_commands: usize) {
        self.max_commands = max_commands.max(1);
        if self.commands.len() > self.max_commands {
            let remove_count = self.commands.len() - self.max_commands;
            self.commands.drain(0..remove_count);
            self.dropped_commands += remove_count as u64;
            self.version = self.version.wrapping_add(1);
        }
    }

    pub fn add_hit_region(&mut self, id: impl Into<String>, rule: CanvasFillRule) {
        let id = id.into();
        self.hit_regions.retain(|region| region.id != id);
        self.hit_regions.push(CanvasHitRegion {
            id,
            path: self.current_path.clone(),
            transform: self.state.transform,
            rule,
        });
        self.version = self.version.wrapping_add(1);
    }

    pub fn remove_hit_region(&mut self, id: &str) -> bool {
        let previous = self.hit_regions.len();
        self.hit_regions.retain(|region| region.id != id);
        let removed = previous != self.hit_regions.len();
        if removed {
            self.version = self.version.wrapping_add(1);
        }
        removed
    }

    /// 原 Option 兼容入口；需要区分无命中与无效几何的宿主使用 checked。
    pub fn hit_test(&self, local_point: Point) -> Option<&str> {
        self.hit_regions
            .iter()
            .rev()
            .find(|region| {
                region
                    .path
                    .contains(local_point, region.transform, region.rule)
            })
            .map(|region| region.id.as_str())
    }

    /// 复用原命中区域与逆序优先级；未认证的顶层区域不会穿透为下层命中。
    pub fn hit_test_checked(
        &self,
        local_point: Point,
    ) -> Result<Option<&str>, CanvasPathQueryError> {
        if !local_point.x.is_finite() || !local_point.y.is_finite() {
            return Err(CanvasPathQueryError::NonFiniteInput);
        }
        for region in self.hit_regions.iter().rev() {
            if region
                .path
                .contains_checked(local_point, region.transform, region.rule)?
            {
                return Ok(Some(region.id.as_str()));
            }
        }
        Ok(None)
    }

    pub(crate) fn render(&self, ctx: &mut UIRenderContext) {
        super::display_list::render_display_list(ctx, &self.commands);
    }

    fn record(&mut self, command: CanvasCommand) -> bool {
        if self.commands.len() >= self.max_commands {
            self.dropped_commands = self.dropped_commands.saturating_add(1);
            return false;
        }
        self.commands.push(command);
        self.version = self.version.wrapping_add(1);
        true
    }
}

impl Default for Canvas2DContext {
    fn default() -> Self {
        Self::new(16_384)
    }
}

fn transform_rect_bounds(rect: Rect, transform: Transform2D) -> Rect {
    let points = [
        transform.transform_point(rect.x, rect.y),
        transform.transform_point(rect.right(), rect.y),
        transform.transform_point(rect.right(), rect.bottom()),
        transform.transform_point(rect.x, rect.bottom()),
    ];
    let min_x = points
        .iter()
        .map(|point| point.0)
        .fold(f32::INFINITY, f32::min);
    let max_x = points
        .iter()
        .map(|point| point.0)
        .fold(f32::NEG_INFINITY, f32::max);
    let min_y = points
        .iter()
        .map(|point| point.1)
        .fold(f32::INFINITY, f32::min);
    let max_y = points
        .iter()
        .map(|point| point.1)
        .fold(f32::NEG_INFINITY, f32::max);
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

#[cfg(test)]
mod tests;

#[path = "context_2d/drawing.rs"]
mod drawing;

#[path = "context_2d/transforms.rs"]
mod transforms;

#[path = "context_2d/styles.rs"]
mod styles;
