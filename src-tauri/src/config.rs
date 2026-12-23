//! memTools 配置：用户配置优先，发布包不依赖源码目录。

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub hotkey: HotkeyConfig,
    pub window: WindowConfig,
    pub rsrs: RsrsConfig,
    pub automation: AutomationConfig,
    /// 浏览器扩展本机端点（P6-②）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub extension: ExtensionConfig,
    /// 自动更新（P7）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub update: UpdateConfig,
    /// 全局划词悬浮（P8）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub selection: SelectionConfig,
    /// 提醒机制（P5）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub reminder: ReminderConfig,
    /// 内容梳理 / 分析（P10 层次一：直接调 LLM）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub processor: ProcessorConfig,
    /// rsrs CLI 自动安装 / 更新（P11）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub rsrs_cli: RsrsCliConfig,
    /// 知识库入库 + AI 窗口（P13）；旧配置文件缺该段时用默认值
    #[serde(default)]
    pub knowledge_base: KnowledgeBaseConfig,
    /// DeskPet 状态推送；旧配置文件缺该段时用默认值（关闭）
    #[serde(default)]
    pub deskpet: DeskpetConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HotkeyConfig {
    pub register: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WindowConfig {
    pub width: f64,
    pub height: f64,
    pub always_on_top: bool,
    pub decorations: bool,
    pub transparent: bool,
    pub remember_position: bool,
    pub submit_close: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RsrsConfig {
    pub base_url: String,
    /// MCP over HTTP 端点路径（POST {base_url}/{mcp_path}）
    pub mcp_path: String,
    pub timeout_secs: u64,
    /// 慢操作超时（remember/recall/update/attach/show/tree）—— 插件 hook 可能耗时 >5s
    #[serde(default = "default_op_timeout")]
    pub op_timeout_secs: u64,
    pub tools: RsrsToolNames,
}

fn default_op_timeout() -> u64 {
    30
}

impl RsrsConfig {
    pub fn port(&self) -> u16 {
        // 从 base_url 提取端口（http://127.0.0.1:15169 -> 15169）
        self.base_url
            .split(':')
            .last()
            .and_then(|s| s.trim_end_matches('/').parse::<u16>().ok())
            .unwrap_or(15169)
    }
}

/// memory_* MCP 工具名映射（rsrs runtime 暴露的 15 个工具）
#[derive(Debug, Clone, Deserialize)]
pub struct RsrsToolNames {
    pub status: String,
    pub taxonomy: String,
    pub remember: String,
    pub recall: String,
    pub tree: String,
    pub show: String,
    pub update: String,
    pub attach: String,
    pub list: String,
    /// memory_query_log_mark：自评召回候选（存后 --good/--bad）
    #[serde(default = "default_query_log_mark")]
    pub query_log_mark: String,
}

fn default_query_log_mark() -> String {
    "memory_query_log_mark".into()
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutomationConfig {
    pub enabled: bool,
    pub mode: String,
    pub recall_rounds: u32,
    pub recall_limit: u32,
    /// 疑似重复阈值：>= 需用户确认（改/并）
    #[serde(default = "default_dup_threshold")]
    pub dup_threshold: f64,
    /// 同题阈值：>= 可自动「挂」其下
    #[serde(default = "default_attach_threshold")]
    pub attach_threshold: f64,
    /// 模型判档 / 判树（P2 模型路径）；旧配置文件缺该段时用默认值（关闭）
    #[serde(default)]
    pub llm: LlmConfig,
}

fn default_dup_threshold() -> f64 {
    0.85
}
fn default_attach_threshold() -> f64 {
    0.70
}

/// 模型判档路径：任意 OpenAI 兼容 `/v1/chat/completions`（memory-gateway / Ollama / vLLM 等）。
/// `automation.mode = local-fallback` 时完全不调用；失败自动回退本地并告警。
#[derive(Debug, Clone, Deserialize)]
pub struct LlmConfig {
    pub enabled: bool,
    pub endpoint: String,
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_llm_timeout")]
    pub timeout_secs: u64,
}

fn default_llm_timeout() -> u64 {
    60
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: "http://127.0.0.1:8125/v1/chat/completions".into(),
            model: "qwen3:8b".into(),
            api_key: String::new(),
            timeout_secs: default_llm_timeout(),
        }
    }
}

/// 提醒机制：扫描含 `【触发】` 的 task 条目，UI 侧定时核对（CLI 无后台提醒）。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ReminderConfig {
    pub enabled: bool,
    /// 后台扫描间隔（分钟）
    pub interval_minutes: u32,
    /// 「即将到期」窗口（天）
    pub soon_days: i64,
}

impl Default for ReminderConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_minutes: 30,
            soon_days: 7,
        }
    }
}

/// 浏览器扩展端点配置（P6-②）
#[derive(Debug, Clone, Deserialize)]
pub struct ExtensionConfig {
    /// 是否启动本机端点
    pub enabled: bool,
    /// 只绑 127.0.0.1
    pub port: u16,
    /// 固定令牌；留空则首次启动自动生成并写入 {app_config_dir}/extension_token.txt
    #[serde(default)]
    pub token: String,
}

impl Default for ExtensionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            port: 17650,
            token: String::new(),
        }
    }
}

/// DeskPet 状态推送：通过本机 DeskPet 的 MCP 端点，把 memTools 的运行状态
/// 用 `pet_say` 显示到桌宠气泡。默认关闭，由设置面板开关覆盖（`deskpet.json`）。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct DeskpetConfig {
    /// 是否启用状态推送
    pub enabled: bool,
    /// 状态检查间隔（秒）；状态变化时才推送，另每 600 秒心跳刷新一次
    pub interval_secs: u64,
    /// control.json 路径覆盖；空 = `%LOCALAPPDATA%\DeskPet\control.json`
    pub control_file: String,
}

impl Default for DeskpetConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_secs: 60,
            control_file: String::new(),
        }
    }
}

impl DeskpetConfig {
    /// 实际检查间隔：至少 15 秒，避免高频探测。
    pub fn effective_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.interval_secs.clamp(15, 3600))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateConfig {
    pub enabled: bool,
    /// update.json 地址（本机 HTTP 通道或对象存储均可）
    pub endpoint: String,
    pub check_on_start: bool,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint:
                "https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json"
                    .into(),
            check_on_start: true,
        }
    }
}

/// rsrs CLI 自动安装 / 更新（P11）。
///
/// 只负责全局安装包（npm/pnpm），不启动、停止或重启 runtime，也不使用 `--direct`。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct RsrsCliConfig {
    /// 首次启动检测不到 `rsrs` 命令时自动安装
    pub auto_install: bool,
    /// 官方短名安装入口（同仓库、同 `rsrs` 命令）
    pub package: String,
    /// 短名在镜像上未同步时回退的旧包名
    pub fallback_package: String,
}

impl Default for RsrsCliConfig {
    fn default() -> Self {
        Self {
            auto_install: true,
            package: "rsrs-cli".into(),
            fallback_package: "@rsrsai/cli".into(),
        }
    }
}

/// 知识库入库 + AI 窗口（P13）。
///
/// 一条资料一个文件夹：`<root>/<年>/<月>/<主题>-<时间戳>/{original, <标题>.md}`。
/// 这里是 `config.toml` 侧的默认值与硬限制；界面选择叠加在
/// `{app_config_dir}/knowledge_base.json` 之上（见 `kb_settings`）。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct KnowledgeBaseConfig {
    pub enabled: bool,
    /// 知识库根目录；空 = 未设置
    pub root: String,
    /// 绑定的 agent：`opencode` | `qoder` | `custom`
    pub agent_kind: String,
    /// agent 可执行文件；空 = 自动探测
    pub agent_bin: String,
    /// custom：参数模板（空 = 跟随 config.toml / 默认 `{prompt}`）
    pub agent_args: Vec<String>,
    /// custom：附加环境变量（KEY=VALUE）
    pub agent_env: Vec<String>,
    /// custom：输出解析方式 text | json | opencode-json | qoder-json
    pub agent_output: String,
    /// 单个文件上限（MB）
    pub max_file_mb: u64,
    /// 单次入库文件数上限
    pub max_files: usize,
    /// 单次 agent 调用超时（秒）
    pub timeout_secs: u64,
    /// Windows 资源管理器右键菜单
    pub context_menu: bool,
    /// opencode 模型；空 = 跟随 `[processor.agent] model`
    pub agent_model: String,
    /// 研究类任务允许联网检索
    pub research_websearch: bool,
}

impl Default for KnowledgeBaseConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            root: String::new(),
            agent_kind: "opencode".into(),
            agent_bin: String::new(),
            agent_args: Vec::new(),
            agent_env: Vec::new(),
            agent_output: String::new(),
            max_file_mb: 20,
            max_files: 50,
            timeout_secs: 600,
            context_menu: true,
            agent_model: String::new(),
            research_websearch: true,
        }
    }
}

impl KnowledgeBaseConfig {
    /// 根目录是否已配置（只判空，不判存在）
    pub fn root_configured(&self) -> bool {
        !self.root.trim().is_empty()
    }

    /// 实际使用的模型：知识库专用优先，其次跟随梳理 agent
    pub fn effective_model(&self, agent_model: &str) -> String {
        let own = self.agent_model.trim();
        if own.is_empty() {
            agent_model.trim().to_string()
        } else {
            own.to_string()
        }
    }

    /// 文件上限（字节）；0 视为不限制
    pub fn max_file_bytes(&self) -> u64 {
        self.max_file_mb.saturating_mul(1024 * 1024)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct SelectionConfig {    pub enabled: bool,
    pub min_chars: usize,
    pub max_chars: usize,
    pub drag_threshold_px: i32,
    pub capture_timeout_ms: u64,
    pub double_click: bool,
    pub offset_px: i32,
    /// 剪贴板归因窗口：拖选后多久内的复制算本次划词（毫秒）
    #[serde(default = "default_clipboard_arm_ms")]
    pub clipboard_arm_ms: u64,
    /// 不注入取词的进程名黑名单（内嵌终端的宿主如 VS Code，只能按进程名判）
    #[serde(default = "default_no_inject_processes")]
    pub no_inject_processes: Vec<String>,
}

fn default_clipboard_arm_ms() -> u64 {
    1200
}

fn default_no_inject_processes() -> Vec<String> {
    [
        "Code.exe",
        "Code - Insiders.exe",
        "Cursor.exe",
        "Windsurf.exe",
        "Trae.exe",
        "Qoder.exe",
        "WindowsTerminal.exe",
        "wt.exe",
        "OpenConsole.exe",
        "conhost.exe",
        "wezterm-gui.exe",
        "alacritty.exe",
        "mintty.exe",
        "Hyper.exe",
        "Tabby.exe",
        "FluentTerminal.exe",
        "ConEmu.exe",
        "ConEmu64.exe",
        "Terminus.exe",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

impl Default for SelectionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_chars: 2,
            max_chars: 4000,
            drag_threshold_px: 8,
            capture_timeout_ms: 600,
            double_click: true,
            offset_px: 14,
            clipboard_arm_ms: default_clipboard_arm_ms(),
            no_inject_processes: default_no_inject_processes(),
        }
    }
}

/// 内容梳理（P10 层次一）：直接调用 LLM 把内容总结 / 结构化 / 起标题 / 翻译 / 提取 / 润色。
///
/// 与 `[automation.llm]` 相互独立：判档走 automation，梳理走 processor。
/// `prompts` 为空时使用内置模板；可在 config.toml 里逐条覆盖。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ProcessorConfig {
    /// 是否启用梳理（关闭时 /process 直接 503，不调用模型）
    pub enabled: bool,
    /// 任意 OpenAI 兼容 `/v1/chat/completions`（memory-gateway / Ollama / vLLM）
    pub endpoint: String,
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_processor_timeout")]
    pub timeout_secs: u64,
    /// 送入模型的内容上限（超长直接拒绝，避免误粘整篇文档）
    #[serde(default = "default_processor_max_chars")]
    pub max_chars: usize,
    /// 各任务的 prompt 模板（空 = 用内置默认）；`{content}` / `{lang}` 会被替换
    #[serde(default)]
    pub prompts: ProcessorPrompts,
    /// 层次二：agent 服务地址（opencode 的 `--attach`，如 http://127.0.0.1:4096）。
    /// 留空 = 只看 `[processor.agent] enabled`；非空 = 直接用 agent，忽略 enabled。
    #[serde(default)]
    pub agent_endpoint: String,
    /// 层次二：agent headless 调用配置（opencode / Qoder）
    #[serde(default)]
    pub agent: AgentConfig,
}

fn default_processor_timeout() -> u64 {
    120
}
fn default_processor_max_chars() -> usize {
    8000
}

impl Default for ProcessorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: "http://127.0.0.1:8125/v1/chat/completions".into(),
            model: "qwen3:8b".into(),
            api_key: String::new(),
            timeout_secs: default_processor_timeout(),
            max_chars: default_processor_max_chars(),
            prompts: ProcessorPrompts::default(),
            agent_endpoint: String::new(),
            agent: AgentConfig::default(),
        }
    }
}

impl ProcessorConfig {
    /// 是否走 agent（层次二）：`agent_endpoint` 非空或 `[processor.agent] enabled = true`
    pub fn agent_enabled(&self) -> bool {
        !self.agent_endpoint.trim().is_empty() || self.agent.enabled
    }

    /// 当前梳理来源：`"llm"` 或 agent 的 kind（`opencode` / `qoder`）
    pub fn source(&self) -> &str {
        if self.agent_enabled() {
            let kind = self.agent.kind.trim();
            if kind.is_empty() {
                "opencode"
            } else {
                kind
            }
        } else {
            "llm"
        }
    }

    /// 复用 `llm.rs` 的 OpenAI 兼容调用（把 processor 配置映射成 LlmConfig）
    pub fn as_llm(&self) -> LlmConfig {
        LlmConfig {
            enabled: self.enabled,
            endpoint: self.endpoint.clone(),
            model: self.model.clone(),
            api_key: self.api_key.clone(),
            timeout_secs: self.timeout_secs,
        }
    }
}

/// 层次二：agent headless 调用配置（opencode / Qoder）。
///
/// memTools 通过**子进程直调 agent CLI**（不经 shell 拼接，避免注入），
/// 让一个真实 agent（带工具/skill）来梳理内容，再落库。
/// 层次一（直调 LLM）由 `[processor] endpoint` 提供，两者按 `enabled` 二选一。
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AgentConfig {
    /// 是否启用 agent 路径（`[processor] agent_endpoint` 非空时同样启用）
    pub enabled: bool,
    /// `opencode` | `qoder` | `custom`
    pub kind: String,
    /// 可执行文件路径；留空自动探测（PATH / 已知安装位置）
    pub bin: String,
    /// 模型：opencode 用 `provider/model`；qoder 用 auto/efficient/qmodel 等档位
    pub model: String,
    /// opencode 的 `--agent`（用自定义 agent 限定工具/权限）
    pub agent: String,
    /// 单次调用超时（秒）；agent 冷启动比直连 LLM 慢
    pub timeout_secs: u64,
    /// 工作目录；留空用 `{temp}/memtools-agent`，避免污染当前项目与会话历史
    pub workdir: String,
    /// 是否 `--auto`（opencode v2：自动批准未被显式拒绝的权限项）
    pub auto: bool,
    /// qoder 的 `--max-turns`（0 = 不传）
    pub max_turns: u32,
    /// qoder 的 `--allowed-tools`（逗号分隔；留空不传）
    pub allowed_tools: String,
    /// qoder 的 `--disallowed-tools`（逗号分隔；留空不传）
    pub disallowed_tools: String,
    /// 追加参数（原样传给 CLI）
    pub extra_args: Vec<String>,
    /// 令牌：非空则注入到 `token_env` 指定的环境变量（不落日志）
    pub token: String,
    /// 令牌环境变量名；留空按 kind 取默认（qoder → QODER_PERSONAL_ACCESS_TOKEN）
    pub token_env: String,
    /// custom：参数模板（每个元素是一个 argv），支持 {prompt} {model} {session} {endpoint} 占位；
    /// 留空等价于 `["{prompt}"]`
    pub args: Vec<String>,
    /// custom：附加环境变量，元素形如 `KEY=VALUE`
    pub env: Vec<String>,
    /// custom：可选模型候选（AI 窗口下拉用，仍可手填）
    pub models: Vec<String>,
    /// custom：输出解析方式 `text` | `json` | `opencode-json` | `qoder-json`
    pub output: String,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: "opencode".into(),
            bin: String::new(),
            model: String::new(),
            agent: String::new(),
            timeout_secs: 240,
            workdir: String::new(),
            auto: false,
            max_turns: 0,
            allowed_tools: String::new(),
            disallowed_tools: String::new(),
            extra_args: Vec::new(),
            token: String::new(),
            token_env: String::new(),
            args: Vec::new(),
            env: Vec::new(),
            models: Vec::new(),
            output: String::new(),
        }
    }
}

impl AgentConfig {
    /// 令牌注入的目标环境变量名（默认值按 kind）
    pub fn token_env_name(&self) -> String {
        let custom = self.token_env.trim();
        if !custom.is_empty() {
            return custom.to_string();
        }
        match self.kind.trim().to_lowercase().as_str() {
            "qoder" => "QODER_PERSONAL_ACCESS_TOKEN".into(),
            "custom" => String::new(),
            _ => "OPENCODE_API_KEY".into(),
        }
    }
}

/// 内置 prompt 模板：`{content}` 必填，`{lang}` 仅翻译用
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct ProcessorPrompts {
    pub summarize: String,
    pub structure: String,
    pub title: String,
    pub translate: String,
    pub extract: String,
    pub polish: String,
}

impl Default for ProcessorPrompts {
    fn default() -> Self {
        Self {
            summarize: "你是记忆整理助手。分析下面的内容，总结成一条可长期保存的记忆条目：\n\
1. 用【前因】【行为】【后果】三标分段（某段缺失可省略）；\n\
2. 保留关键事实、实体、日期、结论与可复用步骤；\n\
3. 去掉广告、导航、客套等噪音，不编造原文没有的信息；\n\
4. 语言简洁，总长不超过 400 字。\n\
只输出整理后的正文。\n\n内容：\n{content}"
                .into(),
            structure: "你是记忆整理助手。把下面的内容结构化，用【前因】【行为】【后果】三标分段；\n\
只调整结构，不增删事实、不编造信息；原文已有标记则保留并整理。\n\
只输出整理后的正文。\n\n内容：\n{content}"
                .into(),
            title: "你是记忆标题助手。为下面的内容起一个 12-24 字的事件事实标题，以「做了什么」为主；\n\
禁止只写主题分类名，禁止日期前缀，不要解释。\n只输出标题本身。\n\n内容：\n{content}"
                .into(),
            translate: "你是翻译助手。把下面的内容翻译成{lang}，保持事实、数字、专有名词准确，不增删信息。\n\
只输出译文。\n\n内容：\n{content}"
                .into(),
            extract: "你是记忆整理助手。提取下面内容的要点，用简洁条目列表（每条一行，以 - 开头），\n\
保留关键事实、数字、实体与结论，不编造。\n只输出要点列表。\n\n内容：\n{content}"
                .into(),
            polish: "你是文字润色助手。润色下面的内容，修正错别字与病句、让表达更清晰，\n\
但不改变事实与含义、不加新信息。\n只输出润色后的正文。\n\n内容：\n{content}"
                .into(),
        }
    }
}

impl ProcessorPrompts {
    /// 取某任务的模板（空则回退内置默认）；未知任务返回空串
    pub fn get(&self, task: &str) -> String {
        let d = ProcessorPrompts::default();
        let raw = match task {
            "summarize" => pick(&self.summarize, &d.summarize),
            "structure" => pick(&self.structure, &d.structure),
            "title" => pick(&self.title, &d.title),
            "translate" => pick(&self.translate, &d.translate),
            "extract" => pick(&self.extract, &d.extract),
            "polish" => pick(&self.polish, &d.polish),
            _ => return String::new(),
        };
        raw.to_string()
    }
}

/// 模板为空时回退默认（避免未知任务导致递归）
fn pick<'a>(custom: &'a str, default: &'a str) -> &'a str {
    if custom.trim().is_empty() {
        default
    } else {
        custom
    }
}

impl AppConfig {
    /// 当前平台的用户配置目录，与 Tauri 的 app_config_dir 保持一致。
    fn user_config_path() -> Option<std::path::PathBuf> {
        dirs::config_dir().map(|dir| dir.join("com.memtools.desktop").join("config.toml"))
    }

    /// 显式路径优先，其次用户配置、便携配置、仅 debug 可用的源码配置。
    /// 显式路径即使缺失也不改读其他文件，避免误用另一套账号或网络配置。
    fn resolve_path(
        explicit: Option<std::path::PathBuf>,
        user: Option<std::path::PathBuf>,
        portable: Option<std::path::PathBuf>,
        development: Option<std::path::PathBuf>,
    ) -> Option<std::path::PathBuf> {
        if explicit.is_some() {
            return explicit;
        }
        for path in [&user, &portable, &development].into_iter().flatten() {
            if path.exists() {
                return Some(path.clone());
            }
        }
        user.or(portable)
    }

    /// 返回实际加载位置；发布包不依赖构建机器上的源码绝对路径。
    pub fn path() -> std::path::PathBuf {
        let explicit = std::env::var_os("MEMTOOLS_CONFIG")
            .filter(|path| !path.is_empty())
            .map(std::path::PathBuf::from);
        let portable = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("config.toml")));
        let development = if cfg!(debug_assertions) {
            Some(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config.toml"))
        } else {
            None
        };
        Self::resolve_path(explicit, Self::user_config_path(), portable, development)
            .unwrap_or_else(|| std::path::PathBuf::from("config.toml"))
    }

    /// 首次启动生成可编辑的用户模板；已有文件（包括损坏文件）绝不覆盖。
    fn initialize_user_config(path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(()),
            Err(error) => return Err(error),
        };
        file.write_all(include_str!("../config.toml").as_bytes())
    }

    /// 读取已选文件；无效配置只回退默认值，不改读低优先级配置或改写原文件。
    fn load_from_path(path: &std::path::Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => match toml::from_str::<AppConfig>(&text) {
                Ok(config) => config,
                Err(_) => {
                    // TOML 的完整错误可能包含配置原文及密钥，不输出原文。
                    eprintln!(
                        "[memTools] 配置解析失败（{}），使用默认配置",
                        path.display()
                    );
                    Self::default_config()
                }
            },
            Err(error) => {
                eprintln!(
                    "[memTools] 读取配置失败（{}）：{error}，使用默认配置",
                    path.display()
                );
                Self::default_config()
            }
        }
    }

    /// 初始化缺失的用户配置并加载；MEMTOOLS_CONFIG 指定文件由用户自行维护。
    pub fn load() -> Self {
        // 1. 路径选择与状态界面共用 path()，保证显示位置与实际读取位置一致。
        let path = Self::path();
        let has_explicit =
            std::env::var_os("MEMTOOLS_CONFIG").is_some_and(|value| !value.is_empty());
        // 2. 只为首次启动创建用户模板，保留显式/便携/开发配置及已有用户内容。
        if !has_explicit && Self::user_config_path().as_deref() == Some(path.as_path()) {
            if let Err(error) = Self::initialize_user_config(&path) {
                eprintln!("[memTools] 初始化配置失败（{}）：{error}", path.display());
            }
        }
        Self::load_from_path(&path)
    }

    fn default_config() -> Self {
        Self {
            hotkey: HotkeyConfig {
                register: "Ctrl+Alt+R".into(),
            },
            window: WindowConfig {
                width: 480.0,
                height: 560.0,
                always_on_top: true,
                decorations: false,
                transparent: true,
                remember_position: true,
                submit_close: true,
            },
            rsrs: RsrsConfig {
                base_url: "http://127.0.0.1:15169".into(),
                mcp_path: "mcp".into(),
                timeout_secs: 5,
                op_timeout_secs: 30,
                tools: RsrsToolNames {
                    status: "memory_status".into(),
                    taxonomy: "memory_taxonomy".into(),
                    remember: "memory_remember".into(),
                    recall: "memory_recall".into(),
                    tree: "memory_tree".into(),
                    show: "memory_show".into(),
                    update: "memory_update".into(),
                    attach: "memory_attach".into(),
                    list: "memory_list".into(),
                    query_log_mark: "memory_query_log_mark".into(),
                },
            },
            automation: AutomationConfig {
                enabled: false,
                mode: "local-fallback".into(),
                recall_rounds: 2,
                recall_limit: 3,
                dup_threshold: 0.85,
                attach_threshold: 0.70,
                llm: LlmConfig::default(),
            },
            extension: ExtensionConfig::default(),
            update: UpdateConfig::default(),
            selection: SelectionConfig::default(),
            reminder: ReminderConfig::default(),
            processor: ProcessorConfig::default(),
            rsrs_cli: RsrsCliConfig::default(),
            knowledge_base: KnowledgeBaseConfig::default(),
            deskpet: DeskpetConfig::default(),
        }
    }
}

#[cfg(test)]
mod config_loading_tests {
    use super::*;

    #[test]
    fn missing_configuration_uses_public_update_feed() {
        let cfg = AppConfig::default_config();
        assert_eq!(
            cfg.update.endpoint,
            "https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json"
        );
    }

    #[test]
    fn distributed_template_uses_public_update_feed() {
        let cfg: AppConfig = toml::from_str(include_str!("../config.toml")).unwrap();
        assert_eq!(
            cfg.update.endpoint,
            "https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json"
        );
    }

    #[test]
    fn deskpet_push_is_opt_in_by_default() {
        let cfg: AppConfig = toml::from_str(include_str!("../config.toml")).unwrap();
        assert!(!cfg.deskpet.enabled, "DeskPet 推送必须默认关闭");
        assert_eq!(cfg.deskpet.interval_secs, 60);
        assert!(cfg.deskpet.control_file.is_empty());
        assert_eq!(cfg.deskpet.effective_interval().as_secs(), 60);
    }

    #[test]
    fn old_configuration_without_deskpet_section_still_loads() {
        // 旧用户配置文件没有 [deskpet]；追加在模板末尾的段去掉后仍应可解析。
        // 统一换行符：Windows 的 core.autocrlf 会把模板检出为 CRLF，
        // 直接按 "\n# ----" 切分会把上一行的 '\r' 留在末尾导致 TOML 解析失败。
        let normalized = include_str!("../config.toml").replace("\r\n", "\n");
        let without_deskpet = normalized
            .split("\n# ---- DeskPet 状态推送 ----")
            .next()
            .unwrap();
        let cfg: AppConfig = toml::from_str(without_deskpet).unwrap();
        assert!(!cfg.deskpet.enabled);
        assert_eq!(cfg.deskpet.effective_interval().as_secs(), 60);
    }

    #[test]
    fn deskpet_interval_is_clamped_to_safe_bounds() {
        let mut cfg = DeskpetConfig::default();
        cfg.interval_secs = 1;
        assert_eq!(cfg.effective_interval().as_secs(), 15);
        cfg.interval_secs = 99_999;
        assert_eq!(cfg.effective_interval().as_secs(), 3600);
    }

    struct ConfigFixture(std::path::PathBuf);

    impl ConfigFixture {
        fn new() -> Self {
            let path =
                std::env::temp_dir().join(format!("memtools-config-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn path(&self, name: &str) -> std::path::PathBuf {
            self.0.join(name)
        }
        fn write(&self, name: &str, text: &str) -> std::path::PathBuf {
            let path = self.path(name);
            std::fs::write(&path, text).unwrap();
            path
        }
    }

    impl Drop for ConfigFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn installed_app_reads_user_configuration_before_portable_or_source() {
        let fixture = ConfigFixture::new();
        let user = fixture.write(
            "user.toml",
            &include_str!("../config.toml")
                .replace("check_on_start = true", "check_on_start = false"),
        );
        let portable = fixture.write("portable.toml", include_str!("../config.toml"));
        let source = fixture.write("source.toml", include_str!("../config.toml"));
        let selected =
            AppConfig::resolve_path(None, Some(user.clone()), Some(portable), Some(source))
                .unwrap();
        assert_eq!(selected, user);
        assert!(!AppConfig::load_from_path(&selected).update.check_on_start);
    }

    #[test]
    fn explicit_missing_file_does_not_silently_load_another_configuration() {
        let fixture = ConfigFixture::new();
        let explicit = fixture.path("missing.toml");
        let user = fixture.write("user.toml", include_str!("../config.toml"));
        assert_eq!(
            AppConfig::resolve_path(Some(explicit.clone()), Some(user), None, None),
            Some(explicit)
        );
    }

    #[test]
    fn portable_and_debug_configuration_remain_available_without_user_file() {
        let fixture = ConfigFixture::new();
        let user = fixture.path("missing.toml");
        let portable = fixture.write("portable.toml", include_str!("../config.toml"));
        let source = fixture.write("source.toml", include_str!("../config.toml"));
        assert_eq!(
            AppConfig::resolve_path(
                None,
                Some(user.clone()),
                Some(portable.clone()),
                Some(source.clone())
            ),
            Some(portable)
        );
        assert_eq!(
            AppConfig::resolve_path(None, Some(user.clone()), None, Some(source)),
            Some(fixture.path("source.toml"))
        );
        assert_eq!(
            AppConfig::resolve_path(None, Some(user.clone()), None, None),
            Some(user)
        );
    }

    #[test]
    fn first_launch_creates_public_feed_template_without_overwriting_edits() {
        let fixture = ConfigFixture::new();
        let user = fixture.path("nested/config.toml");
        AppConfig::initialize_user_config(&user).unwrap();
        assert_eq!(
            AppConfig::load_from_path(&user).update.endpoint,
            "https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json"
        );
        let custom = std::fs::read_to_string(&user).unwrap().replace(
            "https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json",
            "http://127.0.0.1:17651/update.json",
        );
        std::fs::write(&user, &custom).unwrap();
        AppConfig::initialize_user_config(&user).unwrap();
        assert_eq!(std::fs::read_to_string(&user).unwrap(), custom);
        assert_eq!(
            AppConfig::load_from_path(&user).update.endpoint,
            "http://127.0.0.1:17651/update.json"
        );
    }

    #[test]
    fn invalid_user_configuration_is_preserved_and_falls_back_to_public_updates() {
        let fixture = ConfigFixture::new();
        let user = fixture.write("broken.toml", "not = [ valid");
        let cfg = AppConfig::load_from_path(&user);
        assert_eq!(
            cfg.update.endpoint,
            "https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json"
        );
        assert_eq!(std::fs::read_to_string(&user).unwrap(), "not = [ valid");
    }
}
