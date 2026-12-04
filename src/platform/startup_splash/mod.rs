//! 无 GPU 启动呈现；业务阶段由应用提供，平台只管理窗口和取消。

#[cfg(any(windows, test))]
mod image;
mod service;
#[cfg(test)]
mod tests;
mod types;
#[cfg(windows)]
mod windows;

pub use service::{StartupProgress, StartupSplash};
pub use types::{StartupSplashError, StartupSplashOptions};
