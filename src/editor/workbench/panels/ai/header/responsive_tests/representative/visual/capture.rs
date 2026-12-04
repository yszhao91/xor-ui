//! 只观察原Runtime/GPU帧；文件与元数据不参与产品交互状态。
use super::super::super::{
    fixture::{bounds_for, root},
    pixels::{frame, save},
};
use super::super::fixture::KEY;
use crate::{UIRenderContext, UiRuntime};
use std::path::Path;
pub(super) struct Capture<'a> {
    output: &'a Path,
    case: &'a str,
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    pub records: Vec<serde_json::Value>,
}
impl<'a> Capture<'a> {
    pub(super) fn new(
        output: &'a Path,
        case: &'a str,
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
    ) -> Self {
        Self {
            output,
            case,
            device,
            queue,
            records: Vec::new(),
        }
    }
    pub(super) fn take(
        &mut self,
        runtime: &mut UiRuntime,
        ctx: &mut UIRenderContext,
        state: &str,
    ) -> Vec<u8> {
        runtime.synchronize();
        let pixels = frame(runtime, ctx, self.device, self.queue);
        let name = format!("{}-{state}", self.case);
        save(self.output, &format!("{name}.png"), ctx, &pixels);
        std::fs::write(self.output.join(format!("{name}.rgba")), &pixels).unwrap();
        let panel = bounds_for(runtime, KEY);
        let send_enabled = root(runtime)
            .with_chat_editor(KEY, |wb| {
                wb.read_state(crate::editor::workbench::panels::ai::can_submit)
            })
            .unwrap();
        let owner = root(runtime).component_id;
        let tab = root(runtime).panel_tab_instance(KEY).unwrap();
        let (busy, hover, hover_source) = root(runtime).read_state(|s| {
            let view = &s.chat_editors[KEY];
            let source = view.transcript.workbench.hovered_action.as_ref().map(|hover| {
                assert_eq!(hover.source.owner, owner);
                assert_eq!(hover.source.tab, tab);
                assert_eq!(hover.panel, KEY);
                serde_json::json!({"owner":owner.to_string(),"tab":tab.to_string(),"panel":hover.panel})
            });
            (view.model.busy, view.transcript.workbench.action_hover(), source)
        });
        self.records.push(serde_json::json!({"state":state,"png":format!("{name}.png"),"rgba":format!("{name}.rgba"),
            "physical_size":[ctx.width,ctx.height],"scale":ctx.scale_factor,"panel":[panel.x,panel.y,panel.width,panel.height],
            "main_action":if busy {"stop"} else {"send"},"main_enabled":busy || send_enabled,
            "send_enabled":send_enabled,"actual_busy":busy,"actual_hover":hover,"main_primary":!busy,
            "root_id":owner.to_string(),"actual_hover_source":hover_source,
            "tooltip_expected_kind":hover,"tooltip_text_requires_pixel_review":true}));
        pixels
    }
}
