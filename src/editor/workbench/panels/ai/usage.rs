//! 费用可见性只投影服务已返回的累计计量，缺用量不等同免费。
use super::*;
pub(super) fn summary(activity: &crate::EditorAiActivity) -> String {
    let requests =
        t("editor.ai_usage_requests").replace("{count}", &activity.model_requests.to_string());
    if activity.usage_reported_requests == 0 {
        if activity.input_tokens != 0 || activity.output_tokens != 0 {
            return format!("{requests} · {}", t("editor.ai_usage_legacy"));
        }
        return format!("{requests} · {}", t("editor.ai_usage_missing"));
    }
    let tokens = t("editor.ai_usage_tokens")
        .replace("{input}", &activity.input_tokens.to_string())
        .replace("{output}", &activity.output_tokens.to_string());
    if activity.usage_reported_requests < activity.model_requests {
        let partial = t("editor.ai_usage_partial")
            .replace("{reported}", &activity.usage_reported_requests.to_string())
            .replace("{requests}", &activity.model_requests.to_string());
        format!("{requests} · {tokens} · {partial}")
    } else {
        format!("{requests} · {tokens}")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_and_partial_usage_are_not_presented_as_zero_cost() {
        let mut activity = crate::EditorAiActivity {
            model_requests: 3,
            ..Default::default()
        };
        assert!(summary(&activity).contains(&t("editor.ai_usage_missing")));
        activity.usage_reported_requests = 1;
        activity.input_tokens = 42;
        activity.output_tokens = 8;
        let text = summary(&activity);
        assert!(text.contains("42") && text.contains("8") && text.contains("1/3"));
    }
}
