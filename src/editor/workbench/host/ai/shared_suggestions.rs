//! 仅此字段共享不可变建议；序列化仍是既有JSON数组，不启用全workspace serde rc。
use super::EditorAiSuggestion;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::Arc;

pub(super) fn serialize<S: Serializer>(
    value: &Arc<[EditorAiSuggestion]>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    value.as_ref().serialize(serializer)
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Arc<[EditorAiSuggestion]>, D::Error> {
    Vec::<EditorAiSuggestion>::deserialize(deserializer).map(Into::into)
}

#[cfg(test)]
#[path = "shared_suggestions/tests.rs"]
mod tests;
