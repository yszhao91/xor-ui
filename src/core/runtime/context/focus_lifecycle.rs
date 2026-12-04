//! 原FocusManager一次转换的事件资格；不保存当前/历史焦点，不接受普通派发伪造。
use super::{ComponentId, EventCtx};
use crate::UiEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FocusLifecycleReceipt {
    target: ComponentId,
    focus: bool,
    /// 仅本次Runtime派发借入的来源；不保存当前/历史焦点或待处理请求。
    pointer_origin: bool,
}

fn identity(event: &UiEvent) -> Option<FocusLifecycleReceipt> {
    let (target, focus) = match event {
        UiEvent::Focus(event) => (&event.target_id, true),
        UiEvent::Blur(event) => (&event.target_id, false),
        _ => return None,
    };
    Some(FocusLifecycleReceipt {
        target: ComponentId::parse_str(target).ok()?,
        focus,
        pointer_origin: false,
    })
}

impl EventCtx {
    /// 仅原Runtime在FocusManager真实转换的同一调用栈签发，普通事件上下文始终无资格。
    pub(in crate::core::runtime) fn authorize_runtime_focus_lifecycle(
        &mut self,
        event: &UiEvent,
        pointer_origin: bool,
    ) {
        self.runtime_focus_lifecycle = identity(event).map(|mut receipt| {
            receipt.pointer_origin = pointer_origin;
            receipt
        });
    }

    /// 读取本次原事件资格，只用于迁出后已不可见的原输入生命周期补达。
    pub fn is_runtime_focus_lifecycle(&self, event: &UiEvent) -> bool {
        self.runtime_focus_lifecycle.is_some_and(|actual| {
            identity(event).is_some_and(|expected| {
                actual.target == expected.target && actual.focus == expected.focus
            })
        })
    }

    /// 只读同栈原Focus/Blur的指针来源；普通事件、Tab与原生焦点通知不具该资格。
    pub(crate) fn is_runtime_pointer_focus_lifecycle(&self, event: &UiEvent) -> bool {
        self.is_runtime_focus_lifecycle(event)
            && self
                .runtime_focus_lifecycle
                .is_some_and(|receipt| receipt.pointer_origin)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BlurEvent, FocusEvent};

    #[test]
    fn runtime_input_lifecycle_default_and_ordinary_context_have_no_receipt() {
        let target = ComponentId::new_v4();
        let blur = UiEvent::Blur(BlurEvent {
            target_id: target.to_string(),
        });
        assert!(!EventCtx::default().is_runtime_focus_lifecycle(&blur));
        let ordinary = EventCtx::new(Some(target), Some(target), Vec::new(), Vec::new());
        assert!(!ordinary.is_runtime_focus_lifecycle(&blur));
    }

    #[test]
    fn runtime_input_lifecycle_receipt_matches_event_kind_and_exact_original_uuid() {
        let target = ComponentId::new_v4();
        let blur = UiEvent::Blur(BlurEvent {
            target_id: target.to_string(),
        });
        let focus = UiEvent::Focus(FocusEvent {
            target_id: target.to_string(),
        });
        let foreign = UiEvent::Blur(BlurEvent {
            target_id: ComponentId::new_v4().to_string(),
        });
        let mut context = EventCtx::default();
        context.authorize_runtime_focus_lifecycle(&blur, false);
        assert!(context.is_runtime_focus_lifecycle(&blur));
        assert!(!context.is_runtime_focus_lifecycle(&focus));
        assert!(!context.is_runtime_focus_lifecycle(&foreign));
        assert!(!EventCtx::default().is_runtime_focus_lifecycle(&blur));
    }
}
