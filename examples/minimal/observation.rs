//! 只读真实组件状态与完成帧；不代发输入，不把JS启动等同于呈现成功。
use super::App;
use xor_ui::{Component, Input, LayoutContainer, UIRenderContext};

impl App {
    pub(super) fn observe_input(&mut self) {
        self.runtime.root_mut().visit_children_mut(&mut |child| {
            if let Some(input) = child.as_any_mut().downcast_mut::<Input>() {
                let value = input.value();
                if value != self.observed_input {
                    self.observed_input = value.to_owned();
                    report(&format!(
                        "XOR_UI_INPUT:{}",
                        serde_json::json!({"value": value})
                    ));
                }
            }
        });
    }

    pub(super) fn observe_gallery(&mut self) {
        let Some(gallery) = self
            .runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<crate::gallery::Gallery>()
        else {
            return;
        };
        let value = gallery.synchronize();
        if value != self.observed_gallery {
            self.observed_gallery = value.clone();
            report(&format!("XOR_UI_GALLERY_STATE:{value}"));
        }
    }
}

pub(super) fn presented(root: &mut dyn Component, context: &UIRenderContext) {
    if let Some(root) = root.as_any_mut().downcast_mut::<LayoutContainer>() {
        let rects: Vec<_> = root
            .get_child_rects()
            .iter()
            .map(|rect| [rect.x, rect.y, rect.width, rect.height])
            .collect();
        report(&format!(
            "XOR_UI_PRESENTED:{}",
            serde_json::json!({
                "logical_width": context.width, "logical_height": context.height,
                "scale_factor": context.scale_factor, "component_rects": rects,
            })
        ));
    } else if let Some(gallery) = root.as_any_mut().downcast_mut::<crate::gallery::Gallery>() {
        report(&format!(
            "XOR_UI_GALLERY_PRESENTED:{}",
            serde_json::json!({
                "category": gallery.category.key(), "scale_factor": context.scale_factor,
                "components": gallery.measurements(),
            })
        ));
    }
}

pub(crate) fn report(message: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{message}");
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&message.into());
}
