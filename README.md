# memTools

memTools 是一个基于 Tauri 2 的桌面快捷记录工具：用全局热键唤起无边框小窗，把想法、事实、决策或日记写入本机 rsrs 记忆库，并提供最近记忆、语义搜索、到期提醒和 3D 记忆图谱。应用通过 MCP over HTTP（JSON-RPC 2.0）连接 rsrs runtime；首次启动检测不到 `rsrs` 命令时，会用 npm / pnpm 自动全局安装 rsrs CLI，并提供手动检查更新。它不会自行停止或重启 rsrs runtime；只有在用户于面板点「确认重启」后才会代为重启。

> **运行前提**：本机需已安装 rsrs，且其 runtime 正在 `http://127.0.0.1:15169` 监听。全新机器上 memTools 会自动安装 rsrs CLI（需要 Node.js / npm）；runtime 通常由 rsrs 自身或宿主应用启动。开启「开机自启」后，memTools 会在系统登录启动时检查 runtime，离线则调用 `rsrs status` 让 rsrs 自行拉起服务；连接失败时界面显示 `runtime 不可达`。

## 功能

- **全局热键**：默认 `Ctrl+Alt+R` 唤起或隐藏小窗，焦点自动落在输入框；窗口置顶、无边框、透明，关闭按钮和 `Esc` 仅隐藏到托盘。
- **窗口可缩放**：拖四边或四角即可改大小（最小 360×400），下次启动沿用上次的尺寸与位置；界面随宽度自适应——窄窗把图谱的次要按钮收进「显示」菜单、图例只留必要说明，宽窗自动变成「写内容 / 选挂点」双栏。
- **系统托盘**：左键显示/隐藏面板；右键菜单可显示面板、开关划词悬浮、退出应用。
- **外观与主题**：顶栏「外观」按钮打开主题面板；内置精工极简、瑞士网格、纸感编辑、温润器具四套预设，可调颜色、字体、形状与密度、布局，支持 JSON 导入导出；选择保存在 `localStorage`（`memtool.theme.v1`、`memtool.theme.preset`）。
- **手动记录**：选择主区或日记，从运行时拉取的 23 个分类树根中选择挂点，再选择 type（context / decision / preference / task / emotion / time / skill）。
- **判重流程**：命中疑似重复时提供“改 / 并 / 挂 / 存新条”四种处理，破坏性操作前自动备份。
- **自动化记录**：基于本地规则判档、两轮 recall 判重、关键词判树，按“改 > 并 > 挂 > 新建”的顺序执行；可选调用兼容 OpenAI 的模型端点辅助判档和判树，失败时明确告警并回退本地规则。
- **日记模式**：以 `importance=trivial` 直接落库，跳过判重和挂树。
- **三段模板**：填写【前因】【行为】【后果】自动拼装正文；自由文本会按段落结构补标，仅补标记、不改写内容。
- **标题与任务日期**：自动生成标题；task 类型要求【触发】行，缺失时询问而不猜测日期。
- **最近记忆**：默认浏览全部有效记忆（含日记），支持最近条数、真实分类子树、即时关键词筛选及树形 / 列表切换。
- **搜索**：默认全库关键词搜索；可切换 rsrs recall 语义搜索。语义模式输入 8 位 id 前缀或完整 UUID 时精确查询；结果支持保留祖先路径的树形或命中列表。
- **提醒**：扫描含【触发】日期的非日记条目，分为已逾期、今天到期、即将到期和之后；支持忽略与标记完成。
- **3D 记忆图谱**：只读读取 rsrs 的 `onememory.db` 与 `core-index`，构建节点和边；支持聚焦层级、节点上限、大脑容器显示、实时增量刷新（900ms）。
- **浏览器扩展**：MV3 扩展把网页选中文字通过本机端点保存为日记或自动记录，正文附带来源标题和 URL。
- **划词悬浮**（仅 Windows）：拖选或双击选词后先弹小图标，**此时不复制任何东西**；点图标才取词，可存为日记或带入主窗编辑。终端类窗口不注入取词，改为监听应用自身复制。过程中 `Ctrl+C` 的原有行为不受影响。托盘开关状态写入 `{app_config_dir}/selection.json`，重启或开机自启后按最后一次选择保持。
- **同步状态**：底栏显示离线、待同步数量和冲突数量。
- **DeskPet 状态推送**：设置里可选开启；memTools 通过本机 DeskPet 的 MCP 端点调用 `pet_say`，把 rsrs 在线 / 待同步 / 冲突 / 语义索引状态显示到桌宠气泡。默认关闭，只连 `127.0.0.1`。
- **自动更新**：从 GitHub Releases 读取清单，下载并校验 SHA-256 后在 Windows 上自替换重启。
- **rsrs 命令行安装 / 更新**：首次启动检测 `rsrs` 命令，缺失时自动用 npm / pnpm 全局安装官方 CLI，安装与更新进度显示在底栏「rsrs」面板；也可在面板手动检查更新。更新后会回查 registry 显示「已是最新」，运行中的 runtime 仍是旧二进制时，可在面板点「重启 rsrs」→「确认重启」由 memTools 代为重启。
- **开机自启**：Windows 安装包在目录选择后提供勾选页（默认不勾选，重装时沿用已有设置）；也可在底栏「设置」里随时开关。自启启动时若 rsrs runtime 离线，会调用 `rsrs status` 让 rsrs 自行拉起，并只在托盘常驻，不弹出小窗。
- **AI 窗口与知识库**（P13）：独立窗口（顶部「AI」按钮打开，也可用 `memtools.exe --ai` 直接唤起；点 × 只隐藏，不销毁），既能和本机 agent 对话，也能把文件、文件夹、网页或选中文字交给它整理进知识库。AI 窗口左侧可**选择绑定的 agent**（本机探测到的 `opencode` / `qoder`，可填模型），聊天与入库都用这一套；`opencode` 走带技能的独立工作区，其它 agent 把技能内联进提示词。一条资料一个文件夹：`<知识库根目录>/<年>/<月>/<主题>-<时间戳>/{original, <标题>.md}`，原文件与 Markdown 放在一起，便于统一管理；整理完成后由 agent 按 rsrs 的「改 / 并 / 挂 / 存」规范写入记忆，并把文件路径与设备写进正文。
- **右键添加到知识库**（仅 Windows）：在资源管理器里右键文件、文件夹或文件夹空白处 →「添加到 memTools 知识库」，路径经单实例转发到已运行的 memTools，AI 窗口随即开工。Windows 11 的经典右键项会被折叠进「显示更多选项」（Shift+F10）。
- **划词 / 网页入口**：划词面板新增「AI 调研」；浏览器扩展右键新增「AI 调研这段并存入知识库」与「AI 解析此页并存知识库」，两者都通过本机端点 `POST /kb/add` 入队。

## 平台支持

| 能力 | Windows | macOS / Linux |
| --- | --- | --- |
| 记录、判重、自动化、最近记忆、搜索、提醒、图谱、托盘、热键 | 支持 | 支持 |
| AI 窗口、知识库入库、划词 / 扩展调研入口 | 支持 | 支持（目录选择框仅 Windows 有原生实现，其他平台需手填路径） |
| 资源管理器右键「添加到知识库」 | 支持 | 不支持 |
| 全局划词悬浮 | 支持 | 不支持（空实现，托盘项置灰） |
| 自动更新检查 | 支持 | 支持 |
| 自动更新下载与安装 | 支持 | 不支持（可检查，需手动下载安装包） |
| 开机自启 | 支持（设置面板 + NSIS 安装勾选页） | 支持（设置面板；macOS LaunchAgent / Linux XDG） |

## 前置条件

1. **rsrs 已安装并运行**：runtime 默认监听 `127.0.0.1:15169`。memTools 首次启动会检测 `rsrs` 命令：未安装时自动通过 npm / pnpm 全局安装（需要 Node.js），安装过程不会停止或重启 runtime；只有在「rsrs」面板点「重启 rsrs」→「确认重启」后才会代为重启。开启「开机自启」并由系统登录拉起时，若 runtime 离线，memTools 会调用 `rsrs status` 让 rsrs 自行启动服务。
2. **语义索引就绪**：`rsrs status --json` 中的 `retrieval_index.state` 为 `ready` 时，语义搜索、自动化判重和图谱向量才可用。未就绪时界面显示琥珀色“索引未就绪”徽标。
3. **多账号**：memTools 连接当前在 15169 端口监听的账号 runtime。需要切换账号时，修改 `[rsrs] base_url` 指向对应端口。
4. **鉴权（可选）**：若 rsrs runtime 要求令牌，在 `[rsrs] auth_token` 填写，或设置环境变量 `RSRS_TOKEN` / `RSRS_AUTH_TOKEN`（环境变量优先）。

## 安装与运行

从 GitHub Releases 下载：

- `memtools-<版本>.exe`：免安装独立可执行文件；
- `.msi` / `.exe`（NSIS）：Windows 安装包。

NSIS 安装在「选择安装目录」之后有一页「开机自启」，默认不勾选；若检测到已有启动项则预选。勾选后写入当前用户启动项：

```
HKCU\Software\Microsoft\Windows\CurrentVersion\Run\memTools
  = "<安装目录>\memtools.exe" --autostart
```

静默安装（`/S`）、被动安装（`/P`）和自动更新（`/UPDATE`）会跳过该页，不覆盖用户已有选择。MSI 没有自定义勾选页，安装后可在底栏「设置」中开启；卸载时会删除该启动项。

首次启动时，如果可执行文件旁和用户配置目录都没有 `config.toml`，应用会把内置模板写入用户配置目录。之后可编辑该文件调整热键、端口、自动化等行为。

发布包未做商业代码签名与公证：Windows 可能提示“未知发布者”；macOS 若被 Gatekeeper 拦住，可在 Finder 里右键应用选「打开」，或执行 `xattr -dr com.apple.quarantine /Applications/memTools.app`，也可到「系统设置 → 隐私与安全性 → 仍要打开」。从 0.8.1 起 macOS 包为 universal（Apple Silicon + Intel）；0.8.0 及更早只提供 Apple Silicon（arm64）。

## 快速上手

1. 首次启动会检测 rsrs 命令：缺失时自动安装（底栏「rsrs」面板显示进度）。确认 rsrs runtime 已启动后再使用记录功能。
2. 按 `Ctrl+Alt+R` 唤起小窗。
3. 输入内容，或切换到“三段模板”分别填写【前因】【行为】【后果】。
4. 选择“主区”或“日记”；主区再选择分类树和可选 type。
5. 按 `Ctrl+Enter` 提交。主区提交成功后会显示动作、条目 id 和挂载路径。
6. 需要自动判档、判重和判树时，打开底栏“自动化”开关；可填写项目名或关键词提升判重准确度。

## 配置

### 文件查找顺序

| 顺序 | 位置 |
| --- | --- |
| 1 | 环境变量 `MEMTOOLS_CONFIG` 指向的文件（建议使用绝对路径） |
| 2 | Windows：`%APPDATA%\com.memtools.desktop\config.toml`；macOS：`~/Library/Application Support/com.memtools.desktop/config.toml`；Linux：`$XDG_CONFIG_HOME/com.memtools.desktop/config.toml`（未设置时用 `~/.config/...`） |
| 3 | 可执行文件同目录的 `config.toml`（便携模式） |
| 4 | 编译进程序的内置默认值 |

已有用户配置优先于便携配置，避免升级或移动程序改变配置。debug 构建仅在以上位置均无配置时读取源码目录的 `src-tauri/config.toml`；release 构建从不读取编译机器上的源码路径。显式指定的文件缺失、配置无法读取或解析时使用内置默认值，保留原文件，不改读其他位置。首次启动只以不覆盖已有文件的方式创建用户模板。

内置默认值和模板均使用官方更新清单 `https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json`。自定义更新地址（包括本机测试通道）会按原配置保留。

可在源码目录运行 `cargo run --release --manifest-path src-tauri/Cargo.toml --example config_update_probe`，只读检查实际配置位置、记忆服务状态和更新版本；不会输出配置正文或记忆内容。

### 热键与窗口

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `hotkey.register` | `Ctrl+Alt+R` | 全局热键，语法由 tauri-plugin-global-shortcut 解析 |
| `window.width` | `480` | 初始窗口宽度（逻辑像素）；手动缩放后以实际尺寸为准 |
| `window.height` | `560` | 初始窗口高度（逻辑像素）；最小 360×400 |
| `window.always_on_top` | `true` | 窗口置顶 |
| `window.decorations` | `false` | 无系统边框，由前端自绘 |
| `window.transparent` | `true` | 透明窗口 |
| `window.remember_position` | `true` | 记忆上次窗口位置与大小 |
| `window.submit_close` | `true` | 提交成功后短暂回显并自动隐藏 |

### rsrs 连接

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `rsrs.base_url` | `http://127.0.0.1:15169` | runtime 基础地址 |
| `rsrs.mcp_path` | `mcp` | MCP 端点路径，请求 `POST {base_url}/{mcp_path}` |
| `rsrs.auth_token` | 空 | 可选 Bearer 令牌；环境变量优先 |
| `rsrs.timeout_secs` | `5` | status / taxonomy 快速探测超时（秒） |
| `rsrs.op_timeout_secs` | `30` | remember / recall / update / attach / show / tree 超时（秒） |

### rsrs.tools

服务端工具名映射，通常无需修改。

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `rsrs.tools.status` | `memory_status` | 查询运行状态与同步信息 |
| `rsrs.tools.taxonomy` | `memory_taxonomy` | 获取分类树根 |
| `rsrs.tools.remember` | `memory_remember` | 新建记忆 |
| `rsrs.tools.recall` | `memory_recall` | 语义召回 |
| `rsrs.tools.tree` | `memory_tree` | 查询子树 |
| `rsrs.tools.show` | `memory_show` | 读取单条全文与祖先路径 |
| `rsrs.tools.update` | `memory_update` | 修改已有条目 |
| `rsrs.tools.attach` | `memory_attach` | 调整父子关系 |
| `rsrs.tools.list` | `memory_list` | 列出最近条目 |
| `rsrs.tools.query_log_mark` | `memory_query_log_mark` | 标记召回候选的采纳情况 |

### DeskPet 状态推送

设置面板「DeskPet 状态推送」开启后，memTools 通过本机 DeskPet（大肥鱼）的
MCP streamable-http 端点（默认 `http://127.0.0.1:17340/mcp`）调用 `pet_say`，
把 rsrs 状态显示在桌宠气泡里。连接信息每次推送前从
`%LOCALAPPDATA%\DeskPet\control.json` 重读（token 随桌宠启动轮换），只接受回环
地址；DeskPet 未运行或开关关闭时静默跳过，不影响记忆读写。状态变化时推送，
另每 600 秒心跳刷新一次。

界面开关写入 `{app_config_dir}/deskpet.json`，叠加在 `config.toml` 之上并立即生效。

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `deskpet.enabled` | `false` | 是否启用状态推送（界面开关会覆盖） |
| `deskpet.interval_secs` | `60` | 状态检查间隔（秒，15–3600）；仅状态变化时推送 |
| `deskpet.control_file` | 空 | `control.json` 覆盖；空 = `%LOCALAPPDATA%\DeskPet\control.json` |

### rsrs CLI 安装与更新

底栏「rsrs」面板负责检测与安装命令行；安装/更新本身不碰 runtime。开机自启检查或设置面板「立即检查」会调用 `rsrs status` 让 rsrs 自行拉起 runtime；升级 CLI 后若需让运行中的 runtime 切换二进制，可在面板点「重启 rsrs」→「确认重启」，由 memTools 调用 `rsrs restart` 代为重启（默认不自动执行）。

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `rsrs_cli.auto_install` | `true` | 首次启动检测不到 `rsrs` 命令时自动全局安装 |
| `rsrs_cli.package` | `rsrs-cli` | 官方短名安装入口（与 `@rsrsai/cli` 同仓库同命令，勿同时安装） |
| `rsrs_cli.fallback_package` | `@rsrsai/cli` | 短名在镜像上未同步时回退使用 |

安装与更新都调用 `npm install -g --no-fund --no-audit <package>@latest`（无 npm 时用 pnpm），进度通过 `rsrs://install` 事件显示在面板中。包名优先取当前 PATH 命中的 `rsrs` 启动脚本里的真实包名（`@rsrsai/cli` / `rsrs-cli`），避免多套安装并存时更新到不生效的那一套；安装完会再次查询 registry，确认是否真的到最新版。升级 CLI 后，正在运行的 runtime 仍使用旧二进制，可在面板点「重启 rsrs」→「确认重启」，由 memTools 调用 `rsrs restart` 切换（跨版本 stop 被旧 runtime 拒绝时，该命令会兜底终止已验证的 runtime 进程）。

### 自动化

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `automation.enabled` | `false` | 启动时自动化开关的初始状态 |
| `automation.mode` | `local-fallback` | `local-fallback`、`high-quality` 或 `llm`；非 `local-fallback` 且模型启用时调用模型 |
| `automation.recall_rounds` | `2` | 判重召回轮数 |
| `automation.recall_limit` | `3` | 每轮候选上限 |
| `automation.dup_threshold` | `0.85` | 相似度达到该值时视为疑似重复，需用户确认“改”或“并” |
| `automation.attach_threshold` | `0.70` | 相似度达到该值时视为同题，自动挂到候选之下 |

### 模型判档与判树

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `automation.llm.enabled` | `false` | 是否允许调用模型 |
| `automation.llm.endpoint` | 空 | 任意兼容 OpenAI 的 `/v1/chat/completions` 地址；留空不调用 |
| `automation.llm.model` | 空 | 模型名称 |
| `automation.llm.api_key` | 空 | 留空则不发 `Authorization` 头 |
| `automation.llm.timeout_secs` | `60` | 模型请求超时（秒） |

调用失败或未配置时，自动回退本地判档和判树，并在结果中显示告警，不会静默降级。

### 知识库与 AI 窗口

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `knowledge_base.enabled` | `true` | 关闭后 `/kb/add` 与入库入口直接拒绝 |
| `knowledge_base.root` | 空 | 知识库根目录；空表示未设置，首次使用在 AI 窗口里选 |
| `knowledge_base.agent_kind` | `opencode` | 绑定的 agent：`opencode` / `qoder` / `custom`，AI 窗口里可切换 |
| `knowledge_base.agent_bin` | 空 | agent 可执行文件；空 = 自动探测 |
| `knowledge_base.agent_args` | 空 | custom 参数模板（`{prompt}` `{model}` 等占位） |
| `knowledge_base.agent_env` | 空 | custom 附加环境变量（`KEY=VALUE`） |
| `knowledge_base.agent_output` | 空 | custom 输出解析：`text` / `json` / `opencode-json` / `qoder-json` |
| `knowledge_base.max_file_mb` | `20` | 单文件上限（MB），超限直接拒绝 |
| `knowledge_base.max_files` | `50` | 单次入库文件数上限（目录递归后计数） |
| `knowledge_base.timeout_secs` | `600` | 单次 agent 调用超时；大目录整理更慢 |
| `knowledge_base.context_menu` | `true` | Windows 下注册资源管理器右键菜单 |
| `knowledge_base.agent_model` | 空 | 知识库专用模型（`provider/model`）；空则跟随 `processor.agent.model` |
| `knowledge_base.research_websearch` | `true` | 调研类任务是否允许联网检索 |

界面里选的根目录与右键菜单开关保存在 `{app_config_dir}/knowledge_base.json`，叠加在 `config.toml` 之上，改完立即生效。

AI 窗口的「AI 智能体」下拉列出 opencode、Qoder CLI、Claude Code、Codex CLI 与自定义 CLI。没装或没登录的项点开会展开「安装与配置」面板，给出可复制的安装/启动命令、登录步骤与文档链接。各家的详细操作见 [docs/agent-setup.md](docs/agent-setup.md)。

每个入库任务在 `{app_config_dir}/agent-workspace/` 下运行：独立的 `opencode.json`（默认全禁，只放开读资料、写知识库、`rsrs` 命令与技能加载）、`AGENTS.md` 与两个技能（`kb-ingest`、`kb-research`），不碰用户自己的 `opencode.jsonc`。

### 提醒

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `reminder.enabled` | `true` | 启用界面侧定时扫描 |
| `reminder.interval_minutes` | `30` | 后台扫描间隔（分钟） |
| `reminder.soon_days` | `7` | 未来多少天内视为“即将到期” |

### 浏览器扩展端点

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `extension.enabled` | `true` | 是否启动本机 HTTP 端点 |
| `extension.port` | `17650` | 仅绑定 `127.0.0.1` |
| `extension.token` | 空 | 固定令牌；留空则首次启动自动生成到 `{app_config_dir}/extension_token.txt` |

### 自动更新

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `update.enabled` | `true` | 是否启用更新检查 |
| `update.endpoint` | `https://github.com/risense-ai/respire-memtool/releases/latest/download/update.json` | 更新清单地址，可改为任意 HTTPS 地址或本地服务 |
| `update.check_on_start` | `true` | 启动时静默检查一次 |

### 划词悬浮

拖选或双击选词后只弹图标，不取词；点图标才模拟一次复制并读回文字（有修饰键按下时跳过，只释放自己按下的键，且仅在剪贴板仍是本次结果时才还原原内容）。终端类窗口与内嵌终端的宿主一律不注入，改由剪贴板监听唤出图标——往里注入 `Ctrl+C` 等于给 TUI 发 `0x03`，会中断甚至退出正在运行的程序。

| 键 | 默认值 | 说明 |
| --- | --- | --- |
| `selection.enabled` | `true` | 默认是否开启；托盘菜单可随时切换，开关状态存入 `{app_config_dir}/selection.json` 并在重启后保持 |
| `selection.min_chars` | `2` | 少于该字数不弹图标 |
| `selection.max_chars` | `4000` | 超过该字数忽略 |
| `selection.drag_threshold_px` | `8` | 拖选判定的位移阈值（物理像素） |
| `selection.capture_timeout_ms` | `600` | 点击图标后等待剪贴板更新的上限 |
| `selection.double_click` | `true` | 双击选词也弹图标 |
| `selection.offset_px` | `14` | 图标相对光标的偏移 |
| `selection.clipboard_arm_ms` | `1200` | 拖选后多久内的复制算本次划词（剪贴板归因窗口） |
| `selection.no_inject_processes` | 见 `config.toml` | 不注入取词的进程名黑名单（内嵌终端的宿主只能按进程名区分） |

## rsrs 未安装或安装失败怎么办

首次启动时若底栏「rsrs」按钮显示为琥珀色「装 rsrs」，说明没有检测到 `rsrs` 命令，应用已尝试自动安装并会把进度显示在同一面板。处理顺序：

1. **确认 Node.js**：自动安装需要 npm 或 pnpm。没有 Node.js 时面板会明确提示，请先安装 Node.js（https://nodejs.org）再点「重试安装 rsrs」。
2. **手动重试**：点底栏「rsrs」→「重试安装 rsrs」；已安装但想升级时点「检查更新」→「更新到 vX.Y.Z」。
3. **网络 / 镜像**：安装走全局 npm registry；代理或镜像异常时，面板会显示 npm 的最后一行错误。也可在终端手动执行 `npm i -g rsrs-cli`。
4. **命令找不到**：安装成功后仍提示未检测到，请确认 npm 全局 bin 目录在 PATH 中，并重启 memTools。
5. **runtime 仍离线**：安装 CLI 不等于启动服务。runtime 通常由 rsrs 或宿主应用启动；请在底栏「设置」点「立即检查」、开启「开机自启」让 memTools 调用 `rsrs status` 自行拉起，或在「rsrs」面板点「重启 rsrs」→「确认重启」由 memTools 调用 `rsrs restart` 代为重启。默认不会自动重启，必须由用户确认。

## 索引未就绪怎么办

语义索引未完成构建时，底栏出现琥珀色“索引未就绪”徽标，点击可查看说明。此时：

- 自动化判重、语义搜索和图谱向量可能失败；
- 手动记录、最近记忆、id 精确查询仍然可用。

处理方法：在 rsrs 侧完成检索模型初始化并等待索引构建，使用 `rsrs status --json` 查看 `retrieval_index.state`；变为 `ready` 后回到 memTools 重试。

## 浏览器扩展

1. 启动 memTools，确认 `[extension] enabled = true`。
2. 点击底栏“扩展” →“安装 / 配对 Chrome 扩展”，准备本机私有扩展并打开 Chrome 管理页和目录。
3. 在 Chrome 开启开发者模式，选择“加载已解压的扩展程序”，指向已打开的 `chrome-extension` 目录；已加载此目录时点击重新加载。
4. 配对会自动导入，无需复制令牌；可在扩展选项点击“测试连接”。
5. 在网页中选中文字，右键选择保存为日记或自动记录。

Chrome 的安装确认步骤仍需用户完成。备用手动接入仍可加载源码 `extension/` 并填写端口/令牌。
端点只绑定回环地址，并要求令牌。`extension_token.txt` 和用户配置目录中的私有 `chrome-extension/pairing.json` 含本机令牌，请勿提交或分享；公开源码里的令牌为空。

扩展配对回归可运行 `node --test devtools/extension-settings.test.mjs`，Rust 资源导出测试包含在 `npm test`。

## 自动更新与发布

客户端读取 `update.json` 后比较版本，下载新可执行文件并校验 SHA-256，然后由新进程在旧进程退出后完成替换并重启。安装仅支持 Windows。

更新请求优先使用环境代理，未配置时读取 Windows 当前用户的静态系统代理；回环地址始终直连，并支持代理绕过列表。仅配置 PAC 而没有静态代理时不解析 PAC。MCP 客户端兼容 JSON 与 SSE，并独立于更新代理保持直连。

清单字段：`version`、`notes`、`pub_date`、`url`、`sha256`、`size`、`mandatory`。

发布流程：

1. 同时修改 `package.json` 和 `src-tauri/tauri.conf.json` 的版本号。
2. 提交改动。
3. 创建并推送标签：`git tag vX.Y.Z`，`git push origin vX.Y.Z`。
4. GitHub Actions 在 `windows-latest`、`macos-latest`、`ubuntu-22.04` 上分别构建，创建 Release，上传 Windows 独立 exe / MSI / NSIS、macOS dmg、Linux deb / AppImage、`update.json` 和 `SHA256SUMS`。

标签必须与 `package.json` 版本一致（`v` 前缀），否则工作流会失败。也可通过 `workflow_dispatch` 手动触发。

本地验证更新流程：

```bash
npm run update:publish -- "更新说明"
npm run update:serve
```

前者把构建产物和清单写入本地更新目录，后者在 `127.0.0.1:17651` 提供清单；可用 `UPDATE_RATE` 限制下载速度以观察进度。

## 数据与隐私

- memTools 自身不收集或上传数据，不发送遥测；记忆存储在 rsrs 中，其同步行为由 rsrs 配置决定。
- 记忆读写通过 rsrs runtime 完成；图谱以只读方式打开 `onememory.db` 和 `core-index`。
- 浏览器扩展端点仅绑定 `127.0.0.1`，无令牌无法写入。
- 若启用 `[automation.llm]`，待判定的正文会发送到所配置的模型端点；是否为本机服务取决于该地址。
- 更新包会校验 SHA-256，但清单本身未做代码签名。对来源有疑虑时，请自行核对 Release 中公布的哈希。

## 从源码构建

需要 Node.js 20+、Rust stable，以及对应平台的 Tauri 构建依赖（Windows 需 WebView2，macOS 需 Xcode Command Line Tools，Linux 需 WebKitGTK 等）。

```bash
npm ci
npm run tauri dev      # 开发模式
npm test               # Rust 单元测试（cargo test --lib）
npm run tauri build    # 安装包与独立可执行文件
```

只生成免安装 exe：

```bash
npm run tauri build -- --no-bundle
```

产物位于 `src-tauri/target/release/memtools.exe`。不要直接用 `cargo build --release`：缺少 Tauri 的 `custom-protocol` 特性时，得到的程序仍会尝试加载开发服务器地址。

Windows 安装器的 NSIS 模板是 `src-tauri/windows/installer.nsi`，基于 Tauri CLI 2.12.3 的上游模板，仅增加「开机自启」页与对应注册表写入。升级 `@tauri-apps/cli` 时，需对照同版本上游 `installer.nsi` 同步其余部分；模板由 `tauri.conf.json` 的 `bundle.windows.nsis.template` 指定。

## 浏览与搜索回归

运行 `node --test devtools/memory-browser.test.mjs` 和 `npm test`。浏览器回归使用合成数据，不调用真实 Runtime：先运行 `node devtools/ui-preview.mjs`，再使用 Playwright CLI 打开预览并执行 `devtools/ui-check.mjs`、`devtools/ui-races.mjs`。默认预览地址为 http://127.0.0.1:1421；截图写入 `output/playwright/`，不应提交。

关键词同时匹配标题、正文和 id，空格分隔词需同时命中。树形补齐祖先路径，列表仅显示命中项。点击刷新可重读其他入口产生的新记忆；系统原生窗口圆角仍需桌面验收。

## 已知限制

- 3D 图谱依赖 rsrs 内部的 SQLite 表和 `core-index` 布局，目前以 rsrs 1.0.x 验证；schema 变更可能导致图谱不可用。
- runtime 不可达时不展示图谱，也不会猜测其他账号的数据库位置。
- 全局划词悬浮仅支持 Windows。终端类窗口（Windows Terminal、conhost、mintty、wezterm、alacritty、PuTTY）与 `no_inject_processes` 里的进程不会自动取词：它们只在应用自身把选区复制进剪贴板后弹图标，所以 Windows Terminal 默认关闭“选中即复制”时，需要用户自己按一次复制键。VS Code 等内嵌终端的宿主窗口类与编辑器相同，只能按进程名排除。
- 自动更新的下载与安装仅支持 Windows，其他平台需手动下载。
- 开机自启的安装器勾选页仅 NSIS 提供；MSI、静默（`/S`）、被动（`/P`）和更新安装不会写启动项，可在安装后从底栏「设置」开启。
- 没有账号切换器；切换账号需要调整 `rsrs.base_url` 或让目标账号占用同一端口。
- 知识库入库目前只解析文本类格式（md / txt / csv / json / 日志 / 代码等）；PDF、Word、Excel、图片、压缩包只登记文件名与大小，不会解析内容，后续版本再加转换。
- 知识库入库依赖本机 `opencode` 与可用模型；首次使用前请在 AI 窗口确认「就绪」状态，模型不可用时会明确报错，不会静默落空文档。
- 右键菜单写 `HKCU`（免管理员）。Windows 11 把经典菜单项折叠进「显示更多选项」，需要按 Shift+F10 或点「显示更多选项」；不做 MSIX 打包无法进入一级菜单。
- 发布包未签名；macOS 构建仅覆盖 arm64。

## 许可证

源代码与文档采用 MIT，Copyright (c) 2026 risense-ai。第三方组件及其许可证见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。

`src/graph/assets/brain2.container.ply` 不在此许可范围内，仅限本项目使用，详见 [ASSETS.md](ASSETS.md)。
