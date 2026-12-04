//! 只测试宿主错误类型的传输；不以CPU合同声称真实Surface恢复。
use super::{WgpuExternalFrameError, WgpuRenderError};

#[test]
fn typed_external_error_preserves_original_owner_and_payload() {
    let original = Box::new([3_u32, 7, 11]);
    let address = original.as_ptr();
    let failure = WgpuExternalFrameError::External(original);
    let WgpuExternalFrameError::External(recovered) = failure else {
        panic!("不得变成Surface/String错误");
    };
    assert_eq!(recovered.as_ptr(), address);
    assert_eq!(*recovered, [3, 7, 11]);
}

#[test]
fn legacy_wrapper_preserves_surface_kind_and_exact_external_message() {
    for error in [
        WgpuRenderError::SurfaceOutdated,
        WgpuRenderError::SurfaceTimeout,
        WgpuRenderError::SurfaceOccluded,
        WgpuRenderError::SurfaceLost,
        WgpuRenderError::SurfaceValidation,
    ] {
        let before = std::mem::discriminant(&error);
        let wrapped = WgpuExternalFrameError::<String>::Surface(error).into_legacy();
        assert_eq!(std::mem::discriminant(&wrapped), before);
    }
    let message = "不是关键词匹配：超额原因、换行\n与原消息".to_owned();
    let legacy = WgpuExternalFrameError::External(message.clone()).into_legacy();
    let WgpuRenderError::ExternalPass(actual) = legacy else {
        panic!("旧String外部失败variant必须保持");
    };
    assert_eq!(actual, message);
}

#[test]
fn typed_error_source_chain_keeps_original_domain_without_string_matching() {
    use std::error::Error;
    let failure = std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        "SurfaceTimeout is text",
    );
    let typed = WgpuExternalFrameError::External(failure);
    let source = typed.source().expect("真实外部错误必须可沿source检查");
    assert_eq!(
        source.downcast_ref::<std::io::Error>().unwrap().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    let surface =
        WgpuExternalFrameError::<std::io::Error>::Surface(WgpuRenderError::SurfaceTimeout);
    assert!(matches!(
        surface.source().unwrap().downcast_ref::<WgpuRenderError>(),
        Some(WgpuRenderError::SurfaceTimeout)
    ));
}

#[test]
fn frame_submission_failure_keeps_typed_source_and_legacy_variant() {
    use std::error::Error;
    let typed = WgpuExternalFrameError::<String>::Surface(WgpuRenderError::FrameSubmission(
        xor_gpu::GpuFrameSubmitError::ContextMismatch,
    ));
    let legacy = typed.into_legacy();
    assert!(matches!(&legacy, WgpuRenderError::FrameSubmission(_)));
    assert_eq!(
        legacy
            .source()
            .unwrap()
            .downcast_ref::<xor_gpu::GpuFrameSubmitError>(),
        Some(&xor_gpu::GpuFrameSubmitError::ContextMismatch),
    );
}

#[test]
fn preparation_and_context_faults_precede_later_device_loss_without_replacing_payload() {
    // 注入已经取得的错误对象，调用初始化/恢复共同生产收口，不模拟 GPU 验证器。
    for scope_failed in [true, false] {
        let original = Box::new([3_u32, 7]);
        let address = original.as_ptr();
        let (preparation, context) = if scope_failed {
            (Some(original), Err(Box::new([11, 13])))
        } else {
            (None, Err(original))
        };
        let error =
            super::initialization::finish_preparation::<(), _>(preparation, context, || {
                panic!("已有准备或 Context 错误，不能以稍后的设备故障替换")
            })
            .unwrap_err();
        assert_eq!(error.as_ptr(), address);
        assert_eq!(*error, [3, 7]);
    }
}

#[test]
fn successful_preparation_requires_device_health_before_publishing_context() {
    let health_calls = std::cell::Cell::new(0);
    let result = super::initialization::finish_preparation(None, Ok(42), || {
        health_calls.set(health_calls.get() + 1);
        Err("late device loss")
    });
    assert_eq!(result, Err("late device loss"));
    assert_eq!(health_calls.get(), 1);
    let result = super::initialization::finish_preparation(None, Ok(42), || {
        health_calls.set(health_calls.get() + 1);
        Ok::<_, &'static str>(())
    });
    assert_eq!(result, Ok(42));
    assert_eq!(health_calls.get(), 2);
}
