//! 游戏生产能力的中文文案；英文默认回落同一中文键，不以文案判断规则。
use std::collections::HashMap;
pub(super) fn messages() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("editor.terrain_source_resolution", "高度源分辨率（XZ）"),
        ("game.authoring_category", "玩法"),
        ("game.first_person_character", "第一人称角色"),
        (
            "game.first_person_character_description",
            "含胶囊碰撞、刚体、玩家移动与第一人称视角；Play 后点击 Game 使用 WASD、鼠标、空格和 Shift",
        ),
        ("game.first_person", "第一人称视角"),
        (
            "game.first_person_description",
            "物理身体与只读游戏视角分离；鼠标观察、朝向移动与冲刺",
        ),
        ("game.session", "探索任务"),
        (
            "game.session_description",
            "可配置玩家、目标数量、生命和时间，运行状态归唯一宿主",
        ),
        ("game.trigger", "任务触发器"),
        (
            "game.trigger_description",
            "真实物理触发：收集、危险或出口；支持E交互",
        ),
        (
            "game.controls",
            "WASD 移动 · 鼠标观察 · Shift 冲刺 · 空格跳跃 · E 交互 · Esc 释放鼠标",
        ),
        (
            "game.capture_hint",
            "点击游戏画面进入控制 · WASD 移动 · E 交互 · R 重开",
        ),
        ("game.restart_hint", "按 R 重新开始 · Esc 释放鼠标"),
        ("game.won", "探索成功"),
        ("game.lost", "探索失败"),
        ("game.collect_prompt", "按 E 收集遗物"),
        ("game.exit_prompt", "按 E 离开遗迹"),
        ("game.exit_locked", "出口尚未开启，继续寻找遗物"),
        (
            "game.explore_prompt",
            "寻找遗物，避开红色危险区域，完成后前往金色出口",
        ),
        ("game.progress", "目标"),
        ("game.health", "生命"),
        ("game.time", "剩余时间"),
        ("game.title", "遗迹探索"),
    ])
}
