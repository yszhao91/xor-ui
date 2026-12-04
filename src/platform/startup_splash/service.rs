use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::JoinHandle;
#[cfg(windows)]
use std::{sync::atomic::AtomicUsize, time::Instant};

use super::{StartupSplashError, StartupSplashOptions};
use parking_lot::Mutex;

pub(super) struct Shared {
    pub status: Mutex<String>,
    pub cancelled: AtomicBool,
    pub failed: AtomicBool,
    pub close: AtomicBool,
    #[cfg(windows)]
    pub started: Instant,
    #[cfg(windows)]
    pub hwnd: AtomicUsize,
    #[cfg(windows)]
    pub paints: AtomicUsize,
}

/// 可跨线程更新的启动阶段句柄；不暴露原生 HWND 或业务服务。
#[derive(Clone)]
pub struct StartupProgress(pub(super) Arc<Shared>);

impl StartupProgress {
    /// 更新真实阶段。限制文字长度，避免启动期间不断增长的 UI 数据。
    pub fn set_status(&self, status: impl Into<String>) {
        *self.0.status.lock() = bounded_text(&status.into(), 512);
        self.0.failed.store(false, Ordering::Release);
    }

    /// 显示启动失败并停止忙碌动画；用户仍可关闭窗口，错误不会伪装成继续加载。
    pub fn set_error(&self, status: impl Into<String>) {
        *self.0.status.lock() = bounded_text(&status.into(), 512);
        self.0.failed.store(true, Ordering::Release);
    }

    /// 用户关闭启动窗口后返回 true；应用应在阶段边界取消启动。
    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::Acquire)
    }
}

/// 无 GPU 启动窗口的所有者。完成或丢弃时关闭窗口并回收消息线程。
pub struct StartupSplash {
    progress: StartupProgress,
    thread: Option<JoinHandle<()>>,
}

impl StartupSplash {
    /// 在独立平台消息线程创建窗口，最多等待两秒首次呈现。
    pub fn show(options: StartupSplashOptions) -> Result<Self, StartupSplashError> {
        #[cfg(not(windows))]
        {
            let _ = options;
            Err(StartupSplashError::UnsupportedPlatform)
        }
        #[cfg(windows)]
        {
            use std::sync::mpsc;
            use std::time::Duration;
            let progress = StartupProgress(Arc::new(Shared {
                status: Mutex::new(bounded_text(&options.status, 512)),
                cancelled: AtomicBool::new(false),
                failed: AtomicBool::new(false),
                close: AtomicBool::new(false),
                started: Instant::now(),
                hwnd: AtomicUsize::new(0),
                paints: AtomicUsize::new(0),
            }));
            let (sender, receiver) = mpsc::sync_channel(1);
            let worker_progress = progress.clone();
            let thread = std::thread::Builder::new()
                .name("xor-ui-startup".into())
                .spawn(move || super::windows::run(options, worker_progress, sender))
                .map_err(|error| StartupSplashError::Platform(error.to_string()))?;
            match receiver.recv_timeout(Duration::from_secs(2)) {
                Ok(Ok(())) => Ok(Self {
                    progress,
                    thread: Some(thread),
                }),
                Ok(Err(error)) => {
                    let _ = thread.join();
                    Err(error)
                }
                Err(error) => {
                    progress.0.close.store(true, Ordering::Release);
                    // 超时线程仍可在有界解码后退出；不能再等待阻塞正常 App 启动。
                    // 线程在创建窗口前与首次显示前都检查 close，不会留下窗口。
                    drop(thread);
                    if matches!(error, mpsc::RecvTimeoutError::Timeout) {
                        Err(StartupSplashError::HandshakeTimeout)
                    } else {
                        Err(StartupSplashError::Platform("消息线程异常结束".into()))
                    }
                }
            }
        }
    }

    /// 获取可克隆的阶段和用户取消句柄。
    pub fn progress(&self) -> StartupProgress {
        self.progress.clone()
    }

    /// 主窗口实际呈现成功后调用；不把 CPU/GPU 初始化完成当首帧。
    pub fn finish(mut self) {
        self.close();
    }

    fn close(&mut self) {
        self.progress.0.close.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            eprintln!("启动窗口消息线程异常结束");
        }
    }
}

impl Drop for StartupSplash {
    fn drop(&mut self) {
        self.close();
    }
}

pub(super) fn bounded_text(text: &str, maximum: usize) -> String {
    text.chars()
        .filter(|character| *character != '\0')
        .take(maximum)
        .collect()
}
