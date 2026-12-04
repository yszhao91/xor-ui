//! 浏览器权限驱动的异步剪贴板；只回送原UiEvent，不建立第二编辑状态。
use crate::ComponentId;
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
use wasm_bindgen_futures::{JsFuture, spawn_local};

enum Command {
    Read(Option<ComponentId>),
    Write(String),
}

#[derive(Default)]
struct State {
    commands: VecDeque<Command>,
    completed: VecDeque<(Option<ComponentId>, String)>,
    running: bool,
    wakeup: Option<Rc<dyn Fn()>>,
}

pub(super) struct Clipboard {
    state: Rc<RefCell<State>>,
}

impl Clipboard {
    pub(super) fn new() -> Result<Self, &'static str> {
        let window = web_sys::window().ok_or("浏览器窗口不可用")?;
        if !window.is_secure_context() {
            return Err("浏览器剪贴板要求HTTPS或localhost安全上下文");
        }
        Ok(Self {
            state: Rc::default(),
        })
    }

    pub(super) fn set_wakeup(&mut self, wakeup: impl Fn() + 'static) {
        self.state.borrow_mut().wakeup = Some(Rc::new(wakeup));
    }

    pub(super) fn set_text(&mut self, text: String) -> Result<(), &'static str> {
        self.enqueue(Command::Write(text));
        Ok(())
    }

    pub(super) fn read(&mut self, owner: Option<ComponentId>) {
        self.enqueue(Command::Read(owner));
    }

    pub(super) fn take_completed(&mut self) -> Vec<(Option<ComponentId>, String)> {
        self.state.borrow_mut().completed.drain(..).collect()
    }

    fn enqueue(&mut self, command: Command) {
        let mut state = self.state.borrow_mut();
        state.commands.push_back(command);
        if state.running {
            return;
        }
        state.running = true;
        drop(state);
        let state = Rc::clone(&self.state);
        spawn_local(async move {
            // 同一队列串行读写，Promise完成顺序不能倒置连续复制/粘贴操作。
            loop {
                let command = state.borrow_mut().commands.pop_front();
                let Some(command) = command else {
                    state.borrow_mut().running = false;
                    break;
                };
                let Some(window) = web_sys::window() else {
                    state.borrow_mut().running = false;
                    break;
                };
                let clipboard = window.navigator().clipboard();
                let result = match command {
                    Command::Write(text) => JsFuture::from(clipboard.write_text(&text)).await,
                    Command::Read(owner) => {
                        let result = JsFuture::from(clipboard.read_text()).await;
                        if let Ok(value) = &result
                            && let Some(text) = value.as_string()
                        {
                            state.borrow_mut().completed.push_back((owner, text));
                        }
                        result
                    }
                };
                if let Err(error) = result {
                    // HTTPS/localhost、用户手势与浏览器授权均由浏览器决定，不伪造成功。
                    log::warn!("浏览器剪贴板操作失败：{error:?}");
                    web_sys::console::warn_2(&"浏览器剪贴板操作失败".into(), &error);
                }
                let wakeup = state.borrow().wakeup.clone();
                if let Some(wakeup) = wakeup {
                    wakeup();
                }
            }
        });
    }
}
