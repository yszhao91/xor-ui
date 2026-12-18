//! 原生Surface与封闭设备来源初始化；保持请求策略和既有错误映射。
use super::{WgpuBackend, WgpuInitError};
use std::sync::Arc;
use winit::window::Window;
mod features;
mod limits;
pub(super) use features::requested_device_features;
pub(super) use limits::requested_device_limits;

pub(super) fn select_srgb_surface_format(
    formats: &[wgpu::TextureFormat],
) -> Option<wgpu::TextureFormat> {
    formats.iter().copied().find(wgpu::TextureFormat::is_srgb)
}

/// 作用域必须先完整结束；保留已经取得的准备/构造错误，最后才做发布前设备检查。
/// 初始化与恢复复用同一优先序，不能让稍后到达的设备失效覆盖具体管线故障。
pub(super) fn finish_preparation<T, E>(
    preparation_error: Option<E>,
    context_result: Result<T, E>,
    ensure_available: impl FnOnce() -> Result<(), E>,
) -> Result<T, E> {
    if let Some(error) = preparation_error {
        return Err(error);
    }
    let context = context_result?;
    ensure_available()?;
    Ok(context)
}

impl WgpuBackend {
    /// 创建新的 WGPU 后端
    ///
    /// # 参数
    ///
    /// - `window`: winit 窗口引用
    ///
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(window: &Arc<Window>) -> Result<Self, WgpuInitError> {
        pollster::block_on(Self::new_async(window))
    }

    /// 同一设备/管线初始化的异步入口；浏览器必须await，不能阻塞JS事件循环。
    pub async fn new_async(window: &Arc<Window>) -> Result<Self, WgpuInitError> {
        let instance = xor_gpu::GpuInstance::new(wgpu::InstanceDescriptor {
            // 显式设备验收/诊断沿wgpu标准选择；未设置时保持原全部后端策略。
            backends: wgpu::Backends::from_env().unwrap_or(wgpu::Backends::all()),
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            backend_options: wgpu::BackendOptions::default(),
            display: None,
        });

        let surface_instance = instance.instance().clone();
        let surface = instance
            .instance()
            .create_surface(window.clone())
            .map_err(WgpuInitError::CreateSurface)?;

        // 工厂内部从该Instance请求Adapter/Device，不能额外传裸设备配一个来源标记。
        let gpu_context = xor_gpu::GpuContext::request_owned(
            instance,
            &wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            },
            |adapter| wgpu::DeviceDescriptor {
                required_features: requested_device_features(adapter.features()),
                required_limits: requested_device_limits(adapter.limits()),
                // 工作台的小/空文档不预留大块；验证、上限和原资源预算保持原合同。
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                experimental_features: wgpu::ExperimentalFeatures::default(),
                trace: wgpu::Trace::Off,
                label: None,
            },
        )
        .await
        .map_err(|error| match error {
            xor_gpu::GpuContextError::RequestAdapter(_) => WgpuInitError::AdapterUnavailable,
            xor_gpu::GpuContextError::RequestDevice(error) => WgpuInitError::RequestDevice(error),
            error @ xor_gpu::GpuContextError::ShaderCompiler(_) => {
                WgpuInitError::ShaderCompiler(error)
            }
        })?;
        let window_wakeup = Arc::downgrade(window);
        gpu_context.set_device_loss_wakeup(move || {
            if let Some(window) = window_wakeup.upgrade() {
                window.request_redraw();
            }
        });
        gpu_context
            .ensure_available()
            .map_err(WgpuInitError::DeviceLost)?;
        Self::for_surface(window, surface_instance, surface, gpu_context).await
    }

    /// 同一实例与设备的新原生交换链。保留主窗口的设备丢失回调及所有驻留资源。
    pub async fn shared_window_async(&self, window: &Arc<Window>) -> Result<Self, WgpuInitError> {
        let surface = self
            .surface_instance
            .create_surface(window.clone())
            .map_err(WgpuInitError::CreateSurface)?;
        Self::for_surface(
            window,
            self.surface_instance.clone(),
            surface,
            self.gpu_context.clone(),
        )
        .await
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn shared_window(&self, window: &Arc<Window>) -> Result<Self, WgpuInitError> {
        pollster::block_on(self.shared_window_async(window))
    }

    async fn for_surface(
        window: &Arc<Window>,
        surface_instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
        gpu_context: Arc<xor_gpu::GpuContext>,
    ) -> Result<Self, WgpuInitError> {
        let adapter = gpu_context.adapter();
        let device = gpu_context.device().clone();
        let queue = gpu_context.queue().clone();

        let size = window.inner_size();
        let suspended = size.width == 0 || size.height == 0;
        let surface_width = size.width.max(1);
        let surface_height = size.height.max(1);
        let scale_factor = window.scale_factor().max(0.1);

        let surface_caps = surface.get_capabilities(adapter);
        if surface_caps.formats.is_empty() {
            return Err(WgpuInitError::NoSurfaceFormat);
        }
        let formats = super::surface_format::SurfaceFormats::select(
            &surface_caps.formats,
            cfg!(target_arch = "wasm32"),
        )
        .ok_or(WgpuInitError::NoSrgbSurfaceFormat)?;
        let render_format = formats.render;
        let alpha_mode = surface_caps
            .alpha_modes
            .first()
            .copied()
            .ok_or(WgpuInitError::NoAlphaMode)?;
        let present_mode = if surface_caps
            .present_modes
            .contains(&wgpu::PresentMode::AutoVsync)
        {
            wgpu::PresentMode::AutoVsync
        } else {
            wgpu::PresentMode::Fifo
        };
        let sample_count = if gpu_context.format_features(render_format).flags.contains(
            wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4
                | wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE,
        ) {
            4
        } else {
            1
        };

        // 异步帧不跨 await 持有 Surface：末尾全屏绘制传递，只要求真实附件能力。
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        if !surface_caps.usages.contains(usage) {
            return Err(WgpuInitError::UnsupportedSurfaceUsage {
                required: usage,
                supported: surface_caps.usages,
            });
        }
        let config = wgpu::SurfaceConfiguration {
            usage,
            format: formats.base,
            width: surface_width,
            height: surface_height,
            present_mode,
            alpha_mode,
            view_formats: formats.view_formats(),
            desired_maximum_frame_latency: 2,
        };
        let scope = xor_gpu::GpuErrorScope::begin(&device);
        surface.configure(&device, &config);
        let deferred_frame_blit = xor_gpu::GpuTextureBlit::new(&device, render_format);

        let logical_width = surface_width as f32 / scale_factor as f32;
        let logical_height = surface_height as f32 / scale_factor as f32;

        let super::pipelines::PipelineResources {
            pipeline,
            text_pipeline,
            image_pipeline,
            uniform_buffer,
            bind_group,
        } = super::pipelines::create(
            &device,
            render_format,
            sample_count,
            logical_width,
            logical_height,
        );
        // 创建 MSAA 纹理
        let msaa_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("MSAA Texture"),
            size: wgpu::Extent3d {
                width: surface_width,
                height: surface_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: render_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        let msaa_view = msaa_texture.create_view(&wgpu::TextureViewDescriptor::default());

        // 公共GPU Owner在首次await前弹出全部Guard，浏览器让出时不串作用域。
        let preparation_error = scope.finish().await.err().map(|error| error.into_primary());
        finish_preparation(
            preparation_error.map(WgpuInitError::GpuPreparation),
            Ok(()),
            || {
                gpu_context
                    .ensure_available()
                    .map_err(WgpuInitError::DeviceLost)
            },
        )?;
        Ok(Self {
            surface_instance,
            surface,
            gpu_context,
            device,
            queue,
            config,
            render_format,
            deferred_frame_texture: None,
            deferred_frame_blit,
            pipeline,
            text_pipeline,
            image_pipeline,
            uniform_buffer,
            bind_group,
            msaa_texture,
            msaa_view,
            sample_count,
            scale_factor,
            suspended,
        })
    }
}
