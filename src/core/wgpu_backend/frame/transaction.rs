//! 唯一帧事务：未提交输出由 Drop 归还；不持有自引用 RenderPass 或第二套渲染链。
use super::output::FrameOutput;
use super::{FrameStatus, WgpuBackend, WgpuExternalFrameError, WgpuFrameTarget, WgpuRenderError};
use crate::core::renderer::{RenderSegment, UIRenderContext};
use crate::core::wgpu_backend::draw::{TextureBatch, UiPass, UiShapePhase, prepare_texture_batch};
use crate::core::wgpu_backend::failure_frame::encode_frame_clear;

pub(super) struct FrameTransaction<'a> {
    backend: &'a mut WgpuBackend,
    ctx: &'a UIRenderContext,
    output: Option<FrameOutput>,
    view: Option<wgpu::TextureView>,
    encoder: Option<xor_gpu::GpuFrameEncoder>,
    text: Option<TextureBatch>,
    image: Option<TextureBatch>,
    segments: Vec<RenderSegment>,
    shape_break: u32,
}

impl<'a> FrameTransaction<'a> {
    pub(super) fn begin(
        backend: &'a mut WgpuBackend,
        ctx: &'a mut UIRenderContext,
        prepare: bool,
        defer_surface: bool,
    ) -> Result<Option<Self>, WgpuRenderError> {
        if backend.suspended {
            return Ok(None);
        }
        backend
            .gpu_context
            .ensure_available()
            .map_err(WgpuRenderError::DeviceLost)?;
        let output = FrameOutput::acquire(backend, prepare, defer_surface)?;
        let view = output.view();
        let mut encoder = backend
            .gpu_context
            .create_frame_encoder(Some("Render Encoder"));
        encode_frame_clear(
            &mut encoder,
            if backend.sample_count == 1 {
                &view
            } else {
                &backend.msaa_view
            },
            (backend.sample_count > 1).then_some(&view),
            ctx.theme.colors.bg_base,
        );
        let text = prepare_texture_batch(
            &backend.device,
            &backend.text_pipeline,
            ctx.text_renderer.font_view.as_ref(),
            ctx.text_renderer.font_sampler.as_ref(),
            &ctx.text_renderer.data,
        );
        let image = prepare_texture_batch(
            &backend.device,
            &backend.image_pipeline,
            ctx.image_renderer.view.as_ref(),
            ctx.image_renderer.sampler.as_ref(),
            &ctx.image_renderer.data,
        );
        let segments = ctx.ordered_render_segments();
        ctx.shape_renderer
            .update_buffers(&backend.device, &backend.queue);
        let shape_break = ctx
            .external_shape_break
            .unwrap_or(0)
            .min(ctx.shape_renderer.indices.len() as u32);
        let mut frame = Self {
            backend,
            ctx,
            output: Some(output),
            view: Some(view),
            encoder: Some(encoder),
            text,
            image,
            segments,
            shape_break,
        };
        if shape_break > 0 {
            frame.draw_ui(UiShapePhase::BeforeCanvas(shape_break), false);
        }
        Ok(Some(frame))
    }

    /// 重新借出原字段；目标不能比事务活得更久，也不能在 await 外泄露。
    pub(super) fn target(&mut self) -> WgpuFrameTarget<'_> {
        let view = self.view.as_ref().expect("未完成事务持有颜色视图");
        WgpuFrameTarget {
            gpu_context: &self.backend.gpu_context,
            device: &self.backend.device,
            queue: &self.backend.queue,
            encoder: self.encoder.as_mut().expect("未完成事务持有共同帧"),
            color_view: if self.backend.sample_count == 1 {
                view
            } else {
                &self.backend.msaa_view
            },
            resolve_target: (self.backend.sample_count > 1).then_some(view),
            format: self.backend.render_format,
            width: self.backend.config.width,
            height: self.backend.config.height,
            sample_count: self.backend.sample_count,
            scale_factor: self.backend.scale_factor,
        }
    }

    fn draw_ui(&mut self, phase: UiShapePhase, textures: bool) {
        let view = self.view.as_ref().expect("未完成事务持有颜色视图");
        let pass = UiPass {
            attachment_view: if self.backend.sample_count == 1 {
                view
            } else {
                &self.backend.msaa_view
            },
            resolve_target: (self.backend.sample_count > 1).then_some(view),
            pipeline: &self.backend.pipeline,
            bind_group: &self.backend.bind_group,
            renderer: &self.ctx.shape_renderer,
            target_size: (self.backend.config.width, self.backend.config.height),
            image: self
                .image
                .as_ref()
                .filter(|_| textures)
                .map(|batch| (&self.backend.image_pipeline, batch)),
            text: self
                .text
                .as_ref()
                .filter(|_| textures)
                .map(|batch| (&self.backend.text_pipeline, batch)),
        };
        pass.draw_segments(
            self.encoder.as_mut().expect("未完成事务持有共同帧"),
            self.ctx,
            &self.segments,
            phase,
            if textures {
                "Xor UI layered pass"
            } else {
                "Xor UI pre-Canvas shapes"
            },
        );
    }

    pub(super) fn finish<E>(
        mut self,
        external: Result<(), E>,
    ) -> Result<FrameStatus, WgpuExternalFrameError<E>> {
        // 外部原错误优先；Drop 回收整个候选，不发布参与者或半帧 UI。
        external.map_err(WgpuExternalFrameError::External)?;
        self.ensure_available()?;
        // 可选墙钟诊断。仅观测原提交链，不插入 GPU 等待或改变交换链深度。
        static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let started = TRACE
            .get_or_init(|| std::env::var_os("XOR_GPU_FRAME_TIMING").is_some())
            .then(web_time::Instant::now);
        self.draw_ui(UiShapePhase::AfterCanvas(self.shape_break), true);
        self.ensure_available()?;
        // 异步路径到这里才获取 Surface；从获取到唯一提交/呈现之间绝不 await。
        self.output
            .as_mut()
            .expect("完成前事务持有输出")
            .prepare_submit(
                self.backend,
                self.encoder.as_mut().expect("完成前事务持有共同帧"),
            )
            .map_err(WgpuExternalFrameError::Surface)?;
        let encoder = self.encoder.take().expect("完成前共同帧只消费一次");
        let prepared = started.map(|_| web_time::Instant::now());
        let commands = encoder.finish();
        let encoded = started.map(|_| web_time::Instant::now());
        self.backend
            .gpu_context
            .submit_frame(commands)
            .map_err(|error| {
                WgpuExternalFrameError::Surface(match error {
                    xor_gpu::GpuFrameSubmitError::DeviceLost(info) => {
                        WgpuRenderError::DeviceLost(info)
                    }
                    error => WgpuRenderError::FrameSubmission(error),
                })
            })?;
        // 唯一提交已成功，移交 output 后 Drop 不再走失败清屏。
        let submitted = started.map(|_| web_time::Instant::now());
        let status = self.output.take().expect("成功事务持有输出").finish();
        if let (Some(a), Some(b), Some(c), Some(d)) = (started, prepared, encoded, submitted) {
            eprintln!(
                "[FrameTail] prepare_us={} finish_us={} submit_us={} present_us={}",
                (b - a).as_micros(),
                (c - b).as_micros(),
                (d - c).as_micros(),
                d.elapsed().as_micros()
            );
        }
        Ok(status)
    }

    fn ensure_available<E>(&self) -> Result<(), WgpuExternalFrameError<E>> {
        self.backend
            .gpu_context
            .ensure_available()
            .map_err(|info| WgpuExternalFrameError::Surface(WgpuRenderError::DeviceLost(info)))
    }
}

impl Drop for FrameTransaction<'_> {
    fn drop(&mut self) {
        // 包含 pending 外部 future 被取消：先销毁原共同帧和视图。
        // 异步等待期间只有自有纹理；同步已取 Surface 仍沿原 failed/clear-only。
        drop(self.encoder.take());
        drop(self.view.take());
        if let Some(output) = self.output.take() {
            output.failed(self.backend, self.ctx.theme.colors.bg_base);
        }
    }
}
