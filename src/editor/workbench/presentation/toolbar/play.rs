//! 主运行区仅展示当前会话可执行的操作，结束与取消准备共用宿主的切换命令。
use super::super::super::*;
use crate::SemanticIcon;

pub(super) fn project(items: &mut Vec<ToolbarItem>, state: &EditorWorkbenchState, en: bool) {
    if !items.iter().any(|i| i.key == "play") {
        return;
    }
    let label = |zh, en_text| if en { en_text } else { zh };
    let running = state.play_mode && !state.runtime_initializing;
    items.retain(|i| match i.key.as_str() {
        "play" => true,
        "pause" => running,
        "step" => running && state.runtime_paused,
        "fullscreen" => !state.runtime_initializing,
        _ => false,
    });
    for i in items.iter_mut() {
        i.primary = i.key == "play" && !state.play_mode;
        let (name, width) = match i.key.as_str() {
            "play" if state.runtime_initializing => {
                i.icon = Some(SemanticIcon::Loading);
                i.disabled = false;
                i.tooltip = Some(label("取消启动", "Cancel startup").into());
                (label("启动中 · 取消", "Starting · Cancel"), 158.)
            }
            "play" if running => {
                i.icon = Some(SemanticIcon::Stop);
                i.tooltip = Some(label("结束运行，返回编辑", "Stop and return to editing").into());
                (label("结束", "Stop"), 78.)
            }
            "play" => (label("编辑器内运行", "Play in editor"), 138.),
            "pause" if state.runtime_paused => (label("继续", "Resume"), 92.),
            "pause" => (label("暂停", "Pause"), 82.),
            "step" => (label("单步", "Step"), 74.),
            _ => (label("全屏", "Fullscreen"), if en { 114. } else { 76. }),
        };
        i.label = name.into();
        i.width = width;
    }
    if !running && !state.runtime_initializing && items.iter().any(|i| i.key == "fullscreen") {
        let slot = items.iter().position(|i| i.key == "play").unwrap() + 1;
        items.insert(
            slot,
            ToolbarItem::button("window_play", label("独立窗口", "New window"), 120.)
                .icon(SemanticIcon::FloatWindow)
                .placement(ToolbarItemPlacement::End)
                .tooltip(label(
                    "在独立游戏窗口运行，关窗结束",
                    "Play in a separate window. Close it to stop.",
                )),
        );
    }
}

impl EditorWorkbench {
    /// 在工具组与运行按钮之间独立绘制时钟，避免每帧重排按钮或打断正在按下的手势。
    pub(super) fn draw_play_clock(&self, ctx: &mut UIRenderContext) {
        if !self.profile.persistent_toolbar() {
            return;
        }
        let Some((paused, (frame, seconds, windowed))) = self.read_state(|s| {
            (s.play_mode && !s.runtime_initializing).then_some((s.runtime_paused, s.runtime_clock))
        }) else {
            return;
        };
        let Some(play) = self.toolbar.item_rect("play") else {
            return;
        };
        let left = self
            .toolbar
            .items
            .iter()
            .rev()
            .find(|i| i.placement != ToolbarItemPlacement::End)
            .and_then(|i| self.toolbar.item_rect(&i.key))
            .map_or(0., |rect| rect.right());
        let en = crate::current_language() == crate::Language::En;
        let mode = match (paused, windowed, en) {
            (true, _, false) => "已暂停",
            (true, _, true) => "Paused",
            (_, true, false) => "独立窗口",
            (_, true, true) => "Window",
            (_, _, false) => "运行中",
            _ => "Playing",
        };
        let time = seconds as u64;
        let mut label = format!("{mode}   {:02}:{:02}   #{frame}", time / 60, time % 60);
        let space = play.x - left - 22.;
        if ctx.measure_text(&label, 12.) > space {
            label = format!("#{frame}");
        }
        if ctx.measure_text(&label, 12.) > space {
            return;
        }
        let color = if paused {
            ctx.theme.colors.warning
        } else {
            ctx.theme.colors.success
        };
        ctx.draw_text(
            &label,
            Point::new(
                play.x - 12.,
                self.presented_toolbar_rect().y + play.y + play.height * 0.5,
            ),
            TextAlign::Right,
            TextBaseline::Middle,
            color,
            12.,
        );
    }
}
