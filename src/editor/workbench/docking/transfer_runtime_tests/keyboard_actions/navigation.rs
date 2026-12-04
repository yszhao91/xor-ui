//! 名称来自原控件语义；记录只是测试观测值，不注册或伪造任何焦点。
use super::*;

#[derive(Debug)]
struct Slot {
    id: ComponentId,
    right_steps: usize,
}

impl Action {
    fn labels(self) -> Vec<String> {
        let keys: &[&str] = match self {
            Self::New => &[
                "editor.ai_new_chat",
                "editor.ai_new_short",
                "editor.ai_new_session",
            ],
            Self::Settings => &["editor.ai_open_settings"],
            Self::More => &["toolbar.more"],
            Self::Send => &["editor.ai_composer_hint", "editor.ai_send_hint"],
            Self::Stop => &["editor.ai_stop_generation"],
        };
        keys.iter().map(|key| t(key)).collect()
    }
    fn matches_name(self, name: &str, tooltip: &str) -> bool {
        self.labels()
            .iter()
            .any(|label| !label.is_empty() && (name == label || tooltip.contains(label.as_str())))
    }
}

fn slots(runtime: &mut UiRuntime, action: Action) -> Vec<Slot> {
    let mut slots = Vec::new();
    wb(runtime).with_state(|s| {
        s.with_chat_editor(KEY, |s| {
            panels::ai::header::visit_controls(s, &mut |component| {
                let Some(registration) = component.focus_registration() else {
                    return;
                };
                if let Some(toolbar) = component.as_any_mut().downcast_mut::<crate::Toolbar>() {
                    for (right_steps, item) in toolbar
                        .accessible_actions()
                        .into_iter()
                        .filter(|item| !item.disabled)
                        .enumerate()
                    {
                        if action.matches_name(item.name, item.tooltip) {
                            slots.push(Slot {
                                id: registration.id,
                                right_steps,
                            });
                        }
                    }
                } else if let Some(button) = component.as_any_mut().downcast_mut::<crate::Button>()
                    && !button.config.disabled
                    && !button.config.loading
                    && action.matches_name(&button.config.text, "")
                {
                    slots.push(Slot {
                        id: registration.id,
                        right_steps: 0,
                    });
                }
            });
        })
        .expect("原 Chat 作者存在");
    });
    slots
}

fn input_focus(runtime: &mut UiRuntime) -> ComponentId {
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Escape));
    let rect = panel(runtime, KEY, false);
    click(runtime, rect);
    let id = snapshot(runtime, KEY).input;
    assert_eq!(
        runtime.focused(),
        Some(id),
        "必须先由原 Input 真实点击取得焦点"
    );
    assert!(runtime.overlays().is_empty());
    id
}

/// 走完原 FocusManager 的真实一轮 Tab；没有直接 FocusEvent 或 request_focus。
fn tab_cycle(runtime: &mut UiRuntime) -> Vec<ComponentId> {
    let start = input_focus(runtime);
    let mut seen = vec![start];
    // 防止产品环路故障让 Before 永久运行；不是第二份产品焦点顺序。
    for _ in 0..256 {
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
        let current = runtime
            .focused()
            .expect("可见原 Input 保证至少一个原焦点目标");
        if current == start {
            return seen;
        }
        assert!(!seen.contains(&current), "原 Tab 在回到 Input 前异常循环");
        seen.push(current);
    }
    panic!("原 Tab 在 256 次内未闭环");
}

pub(super) fn focus_action(runtime: &mut UiRuntime, action: Action) -> ComponentId {
    let observed = tab_cycle(runtime);
    let slots = slots(runtime, action);
    let slot = slots.iter().find(|slot| observed.contains(&slot.id))
        .unwrap_or_else(|| panic!(
            "真实可见 Chat 的 {action:?} 动作没有可达的原控件焦点；实际 Tab={observed:?}，原语义候选={slots:?}"
        ));
    input_focus(runtime);
    for _ in 0..observed.len() {
        if runtime.focused() == Some(slot.id) {
            break;
        }
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Tab));
    }
    assert_eq!(
        runtime.focused(),
        Some(slot.id),
        "动作必须由真实 Tab 取得焦点"
    );
    // Button 忽略 Home/Right；Toolbar 使用原单焦点 roving，不伪造 item 焦点。
    runtime.dispatch_event(&UiEvent::key_down(KeyCode::Home));
    for _ in 0..slot.right_steps {
        runtime.dispatch_event(&UiEvent::key_down(KeyCode::Right));
    }
    assert_eq!(runtime.focused(), Some(slot.id));
    assert_ne!(
        slot.id,
        snapshot(runtime, KEY).input,
        "不能借 Input Enter 冒充按钮键盘支持"
    );
    wb(runtime).take_host_commands();
    slot.id
}
