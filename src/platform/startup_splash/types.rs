use std::fmt;

/// 启动背景、品牌及初始阶段；图片必须是有界 PNG，不含应用领域状态。
pub struct StartupSplashOptions {
    /// 主背景 PNG；保留原比例显示。
    pub image: &'static [u8],
    /// 可选透明品牌 PNG，叠加在左上角。
    pub logo: Option<&'static [u8]>,
    /// 品牌标题。
    pub title: String,
    /// 版本或产品副标题。
    pub subtitle: String,
    /// 当前实际启动阶段，不能用虚构百分比替代。
    pub status: String,
}

/// 平台启动图的可恢复错误；应用可记录后继续正常窗口启动。
#[derive(Debug)]
pub enum StartupSplashError {
    /// 当前平台没有无 GPU 启动窗口实现。
    UnsupportedPlatform,
    /// 图片无效或超过固定解码预算。
    InvalidImage(String),
    /// 原生窗口或线程创建失败。
    Platform(String),
    /// 启动图未在两秒内完成首次呈现。
    HandshakeTimeout,
}

impl fmt::Display for StartupSplashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => f.write_str("当前平台不支持独立启动画面"),
            Self::InvalidImage(error) => write!(f, "启动图片错误：{error}"),
            Self::Platform(error) => write!(f, "启动窗口错误：{error}"),
            Self::HandshakeTimeout => f.write_str("启动画面首次呈现超过两秒"),
        }
    }
}

impl std::error::Error for StartupSplashError {}
