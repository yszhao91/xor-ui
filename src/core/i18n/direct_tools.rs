//! XDM工具名称、组名和真实能力缺口；英文缺省沿原中文回退。
use super::Language;
use std::collections::HashMap;
mod part0;
mod part1;
mod part2;
mod part3;
pub(super) fn messages(language: Language) -> HashMap<&'static str, &'static str> {
    [
        part0::MESSAGES,
        part1::MESSAGES,
        part2::MESSAGES,
        part3::MESSAGES,
    ]
    .into_iter()
    .flatten()
    .map(|&(key, zh, en)| {
        (
            key,
            if language == Language::En {
                en.unwrap_or(zh)
            } else {
                zh
            },
        )
    })
    .collect()
}
