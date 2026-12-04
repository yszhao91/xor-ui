//! 按需测量原工作台布局与绘制；不保存帧历史或第二套UI模型。
use std::sync::OnceLock;
use web_time::Instant;

pub(super) struct UiFrameTiming {
    mode: &'static str,
    phase: Option<Instant>,
}
pub(super) fn begin(mode: &'static str) -> UiFrameTiming {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    UiFrameTiming {
        mode,
        phase: ENABLED
            .get_or_init(|| std::env::var_os("XOR_UI_FRAME_TIMING").is_some())
            .then(Instant::now),
    }
}
impl UiFrameTiming {
    pub(super) fn checkpoint(&mut self, phase: &str) {
        if let Some(started) = self.phase {
            eprintln!(
                "{}",
                serde_json::json!({"domain":"UiWorkbench", "mode":self.mode,
                    "phase":phase, "wall_ms":started.elapsed().as_secs_f64()*1000.0})
            );
            self.phase = Some(Instant::now());
        }
    }
}
