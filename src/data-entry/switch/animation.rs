//! 动画时间适配；唯一插值正文仍为 Switch::update。
use super::Switch;
use web_time::Instant;

impl Switch {
    pub(super) fn advance_switch_animation(&mut self, now: Instant) -> bool {
        let target = if self.config.checked { 1.0 } else { 0.0 };
        if self.animation_progress == target {
            self.animation_last_tick = None;
            return false;
        }
        let before = self.animation_progress;
        // 首次活动帧只建立基准，不能把空闲数分钟的 Runtime delta 算进新动画。
        let last = self.animation_last_tick.unwrap_or(now);
        let now = now.max(last);
        self.update(now.duration_since(last).as_secs_f32());
        let active = self.animation_progress != target;
        self.animation_last_tick = active.then_some(now);
        // 最终一帧即使不再活动，也必须把变化画出来；下一 tick 不再请求重绘。
        before != self.animation_progress || active
    }
}
