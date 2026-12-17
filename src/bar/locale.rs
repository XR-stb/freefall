//! Native UI only. Never translate prompts, model output, configuration or wire data.
use super::default_state_dir;
use std::io::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Language {
    En,
    Zh,
}

impl Language {
    pub(crate) fn load() -> Self {
        if cfg!(test) {
            return Self::En;
        }
        let saved = default_state_dir()
            .and_then(|dir| std::fs::read_to_string(dir.join("bar-language.txt")).ok());
        match saved.as_deref().map(str::trim) {
            Some("zh-CN") => Self::Zh,
            Some("en") => Self::En,
            _ => Self::system(),
        }
    }

    fn system() -> Self {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetUserDefaultUILanguage() -> u16;
            }
            // SAFETY: no arguments, no ownership transfer.
            if unsafe { GetUserDefaultUILanguage() } & 0x3ff == 4 {
                return Self::Zh;
            }
        }
        #[cfg(not(windows))]
        if ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|k| std::env::var(k).ok().filter(|s| !s.is_empty()))
            .is_some_and(|s| s.starts_with("zh"))
        {
            return Self::Zh;
        }
        Self::En
    }

    pub(super) fn save(self) -> anyhow::Result<()> {
        let dir = default_state_dir().ok_or_else(|| anyhow::anyhow!("Missing state directory"))?;
        std::fs::create_dir_all(&dir)?;
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(if self == Self::Zh { b"zh-CN" } else { b"en" })?;
        file.persist(dir.join("bar-language.txt"))?;
        Ok(())
    }

    pub(super) fn monitor(self, label: String) -> String {
        if self == Self::En {
            return label;
        }
        label
            .replacen("Monitor: Primary", "主显示器", 1)
            .replacen("Monitors: All", "全部显示器", 1)
            .replacen("Monitor: ", "显示器：", 1)
    }

    pub(crate) fn text(self, source: &str) -> &str {
        if self == Self::En {
            return source;
        }
        match source {
            "Connect" => "连接",
            "Cancel" => "取消",
            "Stop" => "停止",
            "Send" => "发送",
            "Sign in" => "登录",
            "Signed in" => "已登录",
            "Sign in again" => "重新登录",
            "Sign out" => "退出登录",
            "Expired" => "登录已过期",
            "Sign in with ChatGPT" => "使用 ChatGPT 登录",
            "Sign in with ChatGPT to connect" => "请先登录 ChatGPT 再连接",
            "Cancel ChatGPT sign-in" => "取消登录 ChatGPT",
            "Account settings" => "账号设置",
            "Sign-in canceled" => "已取消登录",
            "Signing out…" => "正在退出登录…",
            "ChatGPT sign-in expired — sign in again" => "ChatGPT 登录已过期，请重新登录",
            "Connecting to Skydive…" => "正在连接 Skydive…",
            "Connected to Skydive" => "已连接 Skydive",
            "Disconnected" => "已断开",
            "Overlay preview active" => "正在预览标注",
            "Overlay cleared" => "已清除标注",
            "Starting wake-word listener…" => "正在启动唤醒词监听…",
            "Wake-word listening off" => "已关闭唤醒词监听",
            "Ask Skydive…" => "输入任务…",
            "Ask Skydive…   Enter to connect or send" => "输入任务，按回车连接或发送",
            "Start a Skydive session" => "开始 Skydive 会话",
            "Cancel the connection" => "取消连接",
            "Stop the session, release input and clear the overlay (Esc twice)" => {
                "停止会话、释放输入并清除标注（连按两次 Esc）"
            }
            "Stop the local overlay preview" => "停止预览本地标注",
            "Press Esc again for emergency stop!" => "再按一次 Esc 紧急停止！",
            "Esc Esc stops" => "连按两次 Esc 停止",
            "Answer the planner…" => "回复规划器…",
            "Tell the planner…" => "告诉规划器…",
            "Goal or correction for the planner… (uses additional Codex quota)" => {
                "输入目标或纠正计划（会额外消耗 Codex 额度）"
            }
            "Drag to move" => "拖动即可移动",
            "Hide to system tray" => "隐藏到系统托盘",
            "Close control bar" => "关闭悬浮窗",
            "Minimize to taskbar" => "最小化到任务栏",
            "Floating ball · drag to move, click to restore" => {
                "缩成悬浮球，拖动可移动，单击可还原"
            }
            "Show controls and log" => "展开控制面板和日志",
            "Hide controls" => "收起控制面板",
            "Chromium · text only · microphone and system audio off" => {
                "Chromium 仅支持文字，已关闭麦克风和系统音频"
            }
            "Context" => "上下文",
            "Context active" => "已启用上下文",
            "Context modified" => "上下文已修改",
            "Planner" => "规划器",
            "Settings" => "设置",
            "Account" => "账号",
            "Audio" => "音频",
            "Wake" => "语音唤醒",
            "General" => "常规",
            "Diagnostics" => "诊断",
            "Clear ink" => "清除标注",
            "Test overlay" => "测试标注",
            "Hide ink" => "隐藏标注",
            "Show ink" => "显示标注",
            "Overlay" => "屏幕标注",
            "Overlay + @ff" => "标注 + @ff",
            "System audio" => "系统音频",
            "Microphone" => "麦克风",
            "Speaker" => "扬声器",
            "Click-through desktop ink overlay" => "不拦截鼠标点击的桌面标注层",
            "Draw a local sample click-through ink box & label" => "在本机绘制示例标注框和文字",
            "Hide overlay ink without erasing drawings" => "暂时隐藏标注，不清除内容",
            "Show hidden overlay ink" => "显示隐藏的标注",
            "Open the session log" => "查看会话日志",
            "Direct Skydive, read reports and adjust reviews" => {
                "指挥 Skydive、查看报告并调整复查频率"
            }
            "Edit defaults saved to config.toml" => "修改保存在 config.toml 中的默认设置",
            "Add temporary, session-scoped notes and guardrails (not saved to config.toml)" => {
                "添加仅本次会话生效的说明和限制，不写入 config.toml"
            }
            "Allow" => "允许",
            "Deny" => "拒绝",
            "CONFIRMATION REQUIRED" => "需要确认",
            "Y Allow · N Deny · Esc×2 Stop" => "Y 允许 · N 拒绝 · 连按两次 Esc 停止",
            "Allow this action (Y or Alt+A)" => "允许此操作（Y 或 Alt+A）",
            "Deny this action (N or Alt+D)" => "拒绝此操作（N 或 Alt+D）",
            "Starting ChatGPT sign-in…" => "正在启动 ChatGPT 登录…",
            "Completing ChatGPT sign-in…" => "正在完成 ChatGPT 登录…",
            "Enter code" => "输入验证码",
            "Copy code" => "复制验证码",
            "Copy link" => "复制链接",
            "Open browser" => "打开浏览器",
            "Try again" => "重试",
            "Dismiss" => "关闭",
            "Use code" => "使用验证码",
            "Sign in with Browser" => "浏览器登录",
            "Use Device Code" => "使用设备码",
            "Not signed in" => "未登录",
            "Checking saved credentials…" => "正在检查登录凭据…",
            "Session context" => "会话上下文",
            "Transient — not saved to config.toml" => "仅本次有效，不保存到 config.toml",
            "Session log" => "会话日志",
            "No Skydive replies or events yet." => "暂无 Skydive 回复或事件。",
            "Clear" => "清空",
            "Clear log" => "清空日志",
            "Copy" => "复制",
            "Copied" => "已复制",
            "Copied!" => "已复制",
            "Copy all" => "全部复制",
            "Copied all" => "已全部复制",
            "Checking…" => "检查中…",
            "Refresh" => "刷新",
            "Refreshing…" => "刷新中…",
            "Reload" => "重新加载",
            "Reload settings from disk" => "从磁盘重新加载设置",
            "Auto-save on" => "已开启自动保存",
            "Saving…" => "正在保存…",
            "Saved" => "已保存",
            "Not saved" => "未保存",
            "Bar" => "悬浮窗",
            "Keep on top" => "置顶",
            "Save bar defaults" => "保存为默认设置",
            "Bar & ball   ·   Drop a PNG or JPEG here (up to 4 MB)" => {
                "悬浮窗和悬浮球图标 · 拖入 PNG 或 JPEG（最大 4 MB）"
            }
            "Reset icon" => "恢复默认图标",
            "Could not save icon. Try a local PNG or JPEG up to 2048 × 2048." => {
                "保存失败。请使用不超过 2048 × 2048 的本地 PNG 或 JPEG 图片。"
            }
            "Theme" => "主题",
            "Light" => "浅色",
            "Dark" => "深色",
            "Reasoning" => "推理强度",
            "Capture FPS" => "采集帧率",
            "Timeout (s)" => "超时（秒）",
            "Unlimited" => "不限",
            "Defaults" => "默认设置",
            "Auto-connect" => "自动连接",
            "Close to tray" => "关闭时隐藏到托盘",
            "Clear on disconnect" => "断开后清空",
            "Typewriter animation" => "逐字显示",
            "Windows monitors" => "Windows 显示器",
            "Default session context" => "默认会话上下文",
            "Extra instructions sent with every session…" => "每次会话开始时发送的附加说明…",
            "Active in session" => "本次会话生效",
            "Ready for next connect" => "下次连接时生效",
            "Save to defaults" => "保存为默认值",
            "Inject update" => "发送更新",
            "Unapplied edits" => "有未应用的修改",
            "Empty" => "空",
            "Audio defaults" => "默认音频设置",
            "Audio devices" => "音频设备",
            "Play audio" => "播放音频",
            "Audio chimes" => "提示音",
            "Speak labels" => "朗读标签",
            "Threshold" => "阈值",
            "Start phrases (one per line)" => "启动短语（每行一个）",
            "Stop phrases (one per line)" => "停止短语（每行一个）",
            "Model dir" => "模型目录",
            "Default offline model cache" => "默认离线模型缓存",
            "Enabled by default" => "默认启用",
            "Add" => "添加",
            "Update" => "更新",
            "Edit" => "编辑",
            "Remove" => "移除",
            "Add @ff action" => "添加 @ff 动作",
            "No local @ff actions configured yet." => "尚未配置本地 @ff 动作。",
            "Run check" => "运行检查",
            "Recheck" => "重新检查",
            "Copy diagnostics" => "复制诊断信息",
            "All details" => "全部详情",
            "Hide details" => "隐藏详情",
            "All checks OK" => "检查全部通过",
            "Sandbox" => "沙盒",
            "Model" => "模型",
            "Pause" => "暂停",
            "Resume" => "继续",
            "Mode, model and prompt apply on the next connection." => {
                "模式、模型和提示词将在下次连接时生效。"
            }
            "Persistent meta prompt for the parent" => "上层模型的长期提示词",
            "Open Planner during a session to follow directives and reports." => {
                "会话期间打开规划器可查看指令和报告。"
            }
            "A parent Codex model receives your text, reviews shared frames and directs Skydive. Each turn uses additional account quota." => {
                "上层 Codex 模型会接收你的文字、查看共享画面并指挥 Skydive。每轮都会额外消耗账号额度。"
            }
            "Text only" => "仅文字",
            "Log" => "日志",
            "Actions" => "动作",
            "Esc Esc or" => "连按两次 Esc 或说",
            "Hide control bar" => "隐藏悬浮窗",
            "Show control bar" => "显示悬浮窗",
            "Cancel connection" => "取消连接",
            "Stop session" => "结束会话",
            "Stop overlay preview" => "停止标注预览",
            "Wake-word listening (starting…)" => "唤醒词监听（启动中）",
            "Wake-word listening" => "唤醒词监听",
            "Quit Freefall" => "退出 Freefall",
            "Review every" => "复查间隔",
            "Open the Planner pane" => "打开规划面板",
            "Direct Skydive" => "指挥 Skydive",
            "Use normal microphone, system audio and wake settings in planner mode" => {
                "在规划模式中沿用麦克风、系统音频和唤醒设置"
            }
            "Review sooner when Skydive reports progress (5 s minimum)" => {
                "收到进度报告时提前复查（最短间隔 5 秒）"
            }
            "Timing changes apply live. For a fixed interval, turn off earlier reviews. Typed corrections still take effect immediately." => {
                "修改间隔后立即生效。关闭提前复查即可按固定间隔运行，输入的纠正指令仍会立即生效。"
            }
            "For the next connection" => "下次连接时生效",
            "Connecting…" => "正在连接…",
            "Floating ball" => "缩成悬浮球",
            "More" => "更多 · 设置、语言和窗口",
            "Windows voice typing (Win+H) · review before sending" => {
                "Windows 语音听写（Win+H）· 确认文字后按回车发送"
            }
            "Click the input and press Win+H to dictate." => "请点输入框，再按 Win+H 听写。",
            "Text & dictation" => "文字与听写",
            _ => source,
        }
    }
}

#[test]
fn preserves_originals_and_unknown_status() {
    assert_eq!(Language::En.text("Connect"), "Connect");
    assert_eq!(Language::Zh.text("Connect"), "连接");
    assert_eq!(
        Language::Zh.text("Session error: detail"),
        "Session error: detail"
    );
    assert_eq!(
        Language::Zh.monitor("Monitor: #2 DISPLAY2".into()),
        "显示器：#2 DISPLAY2"
    );
}
