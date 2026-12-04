//! HWND、GDI 和消息泵都由同一线程拥有；应用只共享安全的进度数据。
pub(super) mod chrome;
mod host;
mod paint;
mod resources;

pub(super) use host::run;
