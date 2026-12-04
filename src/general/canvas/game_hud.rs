//! 通用游戏信息显示，只消费文案快照，不持有任务或胜负状态。
use super::{Canvas, CanvasPaint};
use crate::{Point, Rect, TextAlign, TextBaseline, t};

/// 产品将只读运行状态投影为文案；Canvas 不依赖玩法或引擎实现。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameHudModel {
    pub title: String,
    pub progress: String,
    pub health_time: String,
    pub prompt: String,
    pub result: Option<String>,
    pub pointer_captured: bool,
}

impl Canvas {
    /// 原二维显示列表覆盖原三维视口；不创建第二套窗口、渲染或输入循环。
    pub fn set_game_hud(&mut self, model: Option<&GameHudModel>) {
        let width = self.config().width;
        let height = self.config().height;
        let ctx = self.context_2d_mut();
        ctx.clear();
        let Some(model) = model else {
            return;
        };
        ctx.set_fill_style(CanvasPaint::solid([0.015, 0.023, 0.035, 0.86]));
        ctx.fill_rect(Rect::new(
            12.0,
            12.0,
            (width - 24.0).clamp(100.0, 460.0),
            86.0,
        ));
        ctx.set_fill_style(CanvasPaint::solid([0.95, 0.87, 0.60, 1.0]));
        ctx.set_text_style(17.0, TextAlign::Left, TextBaseline::Middle);
        ctx.fill_text(&model.title, Point::new(26.0, 32.0));
        ctx.set_fill_style(CanvasPaint::solid([0.90, 0.93, 0.96, 1.0]));
        ctx.set_text_style(13.0, TextAlign::Left, TextBaseline::Middle);
        ctx.fill_text(&model.progress, Point::new(26.0, 56.0));
        ctx.fill_text(&model.health_time, Point::new(26.0, 79.0));
        ctx.set_fill_style(CanvasPaint::solid([0.015, 0.023, 0.035, 0.86]));
        ctx.fill_rect(Rect::new(
            12.0,
            (height - 68.0).max(104.0),
            (width - 24.0).max(100.0),
            54.0,
        ));
        ctx.set_fill_style(CanvasPaint::solid([0.94, 0.96, 1.0, 1.0]));
        ctx.set_text_style(12.0, TextAlign::Left, TextBaseline::Middle);
        let controls = t(if model.pointer_captured {
            "game.controls"
        } else {
            "game.capture_hint"
        });
        ctx.fill_text(controls, Point::new(26.0, (height - 48.0).max(122.0)));
        ctx.fill_text(&model.prompt, Point::new(26.0, (height - 27.0).max(145.0)));
        let center = Point::new(width * 0.5, height * 0.5);
        if let Some(result) = &model.result {
            ctx.set_fill_style(CanvasPaint::solid([0.015, 0.023, 0.035, 0.92]));
            ctx.fill_rect(Rect::new(
                (center.x - 155.0).max(0.0),
                center.y - 55.0,
                310.0,
                110.0,
            ));
            ctx.set_fill_style(CanvasPaint::solid([0.96, 0.89, 0.64, 1.0]));
            ctx.set_text_style(26.0, TextAlign::Center, TextBaseline::Middle);
            ctx.fill_text(result, Point::new(center.x, center.y - 16.0));
            ctx.set_text_style(14.0, TextAlign::Center, TextBaseline::Middle);
            ctx.fill_text(
                t("game.restart_hint"),
                Point::new(center.x, center.y + 23.0),
            );
        } else {
            ctx.set_stroke_style(CanvasPaint::solid([0.98, 0.98, 0.95, 0.85]));
            ctx.set_line_width(1.0);
            ctx.begin_path();
            ctx.move_to(center.x - 5.0, center.y);
            ctx.line_to(center.x + 5.0, center.y);
            ctx.move_to(center.x, center.y - 5.0);
            ctx.line_to(center.x, center.y + 5.0);
            ctx.stroke();
        }
    }
}
