//! 真实Surface失败与外部渲染错误分别保存，不在宿主边界提前字符串化。
use std::{error::Error, fmt};

/// Failures that can occur while creating the GPU backend.
#[derive(Debug)]
pub enum WgpuInitError {
    CreateSurface(wgpu::CreateSurfaceError),
    AdapterUnavailable,
    RequestDevice(wgpu::RequestDeviceError),
    /// 共享GPU入口保留原生Shader编译器依赖错误，不误报Adapter不可用。
    ShaderCompiler(xor_gpu::GpuContextError),
    NoSurfaceFormat,
    NoSrgbSurfaceFormat,
    NoAlphaMode,
    /// Surface 不支持本宿主必需的颜色附件用途。
    UnsupportedSurfaceUsage {
        required: wgpu::TextureUsages,
        supported: wgpu::TextureUsages,
    },
    /// 新设备创建过程中发生真实异步失效。
    DeviceLost(xor_gpu::GpuDeviceLostInfo),
    /// UI资源实际Validation/OOM/Internal scope失败。
    GpuPreparation(wgpu::Error),
}

impl fmt::Display for WgpuInitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateSurface(error) => write!(formatter, "failed to create surface: {error}"),
            Self::AdapterUnavailable => formatter.write_str("no compatible GPU adapter found"),
            Self::RequestDevice(error) => write!(formatter, "failed to create device: {error}"),
            Self::ShaderCompiler(error) => error.fmt(formatter),
            Self::NoSurfaceFormat => formatter.write_str("surface reports no supported format"),
            Self::NoSrgbSurfaceFormat => {
                formatter.write_str("surface reports no sRGB format for color-accurate UI output")
            }
            Self::DeviceLost(info) => info.fmt(formatter),
            Self::GpuPreparation(error) => write!(formatter, "UI GPU资源准备失败：{error}"),
            Self::NoAlphaMode => formatter.write_str("surface reports no supported alpha mode"),
            Self::UnsupportedSurfaceUsage {
                required,
                supported,
            } => write!(
                formatter,
                "Surface用途不满足呈现合同：需要 {required:?}，实际支持 {supported:?}"
            ),
        }
    }
}

impl Error for WgpuInitError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::CreateSurface(error) => Some(error),
            Self::RequestDevice(error) => Some(error),
            Self::ShaderCompiler(error) => Some(error),
            Self::DeviceLost(info) => Some(info),
            Self::GpuPreparation(error) => Some(error),
            _ => None,
        }
    }
}

/// Failures that can occur while acquiring or submitting a frame.
#[derive(Debug)]
pub enum WgpuRenderError {
    /// 原callback报告device loss，不能按Surface重新configure继续提交。
    DeviceLost(xor_gpu::GpuDeviceLostInfo),
    SurfaceTimeout,
    SurfaceOccluded,
    SurfaceOutdated,
    SurfaceLost,
    SurfaceValidation,
    ExternalPass(String),
    /// 共同帧尚未提交；原始Context/参与者错误保持typed来源。
    FrameSubmission(xor_gpu::GpuFrameSubmitError),
}

impl fmt::Display for WgpuRenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeviceLost(info) => info.fmt(formatter),
            Self::SurfaceTimeout => formatter.write_str("surface frame acquisition timed out"),
            Self::SurfaceOccluded => formatter.write_str("surface is currently occluded"),
            Self::SurfaceOutdated => formatter.write_str("surface configuration is outdated"),
            Self::SurfaceLost => formatter.write_str("surface was lost"),
            Self::SurfaceValidation => {
                formatter.write_str("surface frame acquisition failed validation")
            }
            Self::ExternalPass(message) => {
                write!(formatter, "external canvas render pass failed: {message}")
            }
            Self::FrameSubmission(error) => error.fmt(formatter),
        }
    }
}

impl Error for WgpuRenderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::DeviceLost(info) => Some(info),
            Self::FrameSubmission(error) => Some(error),
            _ => None,
        }
    }
}

/// 外部宿主保留真实错误E；UI不依赖具体渲染器，也不猜测哪些资源错误可重试。
#[derive(Debug)]
pub enum WgpuExternalFrameError<E> {
    Surface(WgpuRenderError),
    External(E),
}

impl<E: fmt::Display> fmt::Display for WgpuExternalFrameError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface(error) => error.fmt(formatter),
            Self::External(error) => {
                write!(formatter, "external canvas render pass failed: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for WgpuExternalFrameError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Surface(error) => Some(error),
            Self::External(error) => Some(error),
        }
    }
}

impl WgpuExternalFrameError<String> {
    /// 旧String入口保留原有Surface枚举和ExternalPass消息，不改变调用方语义。
    pub(super) fn into_legacy(self) -> WgpuRenderError {
        match self {
            Self::Surface(error) => error,
            Self::External(message) => WgpuRenderError::ExternalPass(message),
        }
    }
}
