# 多卡渲染架构设计

> [!WARNING]
> 这是一个实验性功能，在其它环境可能会导致软件崩溃与渲染过慢。支持任意 N 张支持 Vulkan Video H.264 或 HEVC 编码的显卡并行（默认加入检测到的所有可编码适配器，可在“设置 → 多卡渲染”中排除显卡、指定主卡、限制数量或关闭，详见第 2 节；已验证 Windows 下 NVIDIA 独显 + AMD 核显有明显收益）。内置 Vulkan H.264 编码上限为 4096×4096，超过该尺寸（例如 8K）时硬件 H.264 请求会先被改写为 HEVC，因此多卡也会按 HEVC 走（需要至少两张支持 HEVC 编码的卡）；HEVC 多卡不受 4096 限制，按各设备能力创建会话并由探针校验。

## 当前设计目标与不变量

- **设备隔离**：每张 GPU 运行在独立的渲染子进程中，拥有独立的 Vulkan 设备、队列与编码会话，避免同一驱动实例内多卡资源互相干扰。
- **多端独立编码**：每张卡各自维护编码器状态（H.264 的 SPS/PPS、HEVC 的 VPS/SPS/PPS，DPB 参考帧、GOP），每个 GPU 只处理自己连续的帧区间；拼接依赖 H.264/HEVC 码流在 IDR 处的解码器重置。
- **等时收敛**：调度器以实测渲染速率切分剩余帧，目标是 N 张 GPU 同时结束；切分不是一次性的，后完成的 GPU 会接管其它卡尚未派发的区间。
- **帧覆盖完整**：任意时刻已提交分段与待处理区间构成 `[0, total)` 的精确划分，缺口、重叠与空区间都视为错误。
- **单卡等价**：可编码设备不足 2 张、辅助卡故障或准备失败时回退到既有单卡路径，不改动单卡行为与输出。

## 关于进程与线程拓扑

```
Phi-TK.exe render (父进程)
├─ main / 协调器线程          prepare → Coordinator 事件循环
├─ audio-encode 线程          混音结果写入 ffmpeg 音频编码
├─ gpu-mux-writer 线程        按帧序读取分段文件 → ffmpeg stdin
├─ worker-0 事件读取线程      stdout JSON 行 → mpsc
├─ worker-1 事件读取线程
├─ ...
└─ worker-(N-1) 事件读取线程
        │ stdin Request / stdout Event（JSON Lines）
        ├─ Phi-TK.exe render-worker <assets>   [PRIMARY, 主卡, index 0]
        │   ├─ 渲染主循环（离屏帧环 + 场景更新/绘制/YUV 转换/NV12 拷贝）
        │   └─ worker-encoder 线程（异步提交/回收 H.264/HEVC 编码）
        ├─ Phi-TK.exe render-worker <assets>   [AUX 1, 辅助卡, index 1]
        │   ├─ 渲染主循环
        │   └─ worker-encoder 线程
        └─ ... 每个选中的适配器一个 worker
```

- 所有 worker 通过 `MINIQUAD_VULKAN_DEVICE_INDEX` 指定要打开的物理设备枚举索引（不按 vendor / 驱动族过滤），因此可以任意组合 N 张支持 Vulkan H.264/HEVC 编码的显卡（包括同厂商多张卡）；启动后核对实际选中的索引与 vendor/device ID，保证不同 worker 不会落到同一物理设备。
- 设备选择不限定厂商，只要求适配器具备图形队列与 `VK_KHR_video_queue` / `VK_KHR_video_encode_queue`，并按 `video_codec` 检查 `VK_KHR_video_encode_h264`（`h264_encode`）或 `VK_KHR_video_encode_h265`（`hevc_encode`）；默认设置会加入检测到的所有可编码适配器，主卡优先选择离散显卡，其余设备按“离散优先、同类型保持枚举顺序”排列为辅助 worker。用户设置（第 2 节）可排除显卡、排除核显、指定主卡并限制数量；保持默认时行为不变。
- 父子进程只通过 stdin/stdout 协议与临时目录中的分段文件通信；渲染数据不经过 IPC。
- worker 是同一个可执行文件的 `render-worker <assets>` 入口，内部复用单卡的场景构建、`YuvTarget`、`VideoContext` 与 `VulkanVideoEncoder`。

## 2. 多卡渲染设置

设置页（`src/Setting.vue`）中的“多卡渲染”分区读写机器级全局设置，不随预设保存；各预设是否请求多卡仍由 `RenderConfig.multiGpu` 决定（渲染参数 → 输出 → 性能与画质 → 多卡渲染）。配置页的“默认”预设跟随全局开关的默认值（`enabled` 默认开启，因此多卡渲染默认勾选）；已保存的预设保留自身显式设置。

### 存储与命令

- 设置文件固定为 `CONFIG_DIR/multi_gpu.json`（Tauri `app_config_dir`，与 `presets.json` 同级），美化输出的 camelCase JSON，含隐藏字段 `version: 1`。文件不存在时按默认值读取且不创建文件，首次保存（或“恢复默认”）才写入；写入先在同目录临时文件中写全量并 `sync_all`，再原子替换，进程内写入串行化。
- 文件损坏、不是普通文件、超过 256 KiB 或结构错误（如 `schedule` 为数组）时，`get_multi_gpu_settings` 返回错误，设置页提示并显示默认值，下次保存覆盖坏文件；`Task::new` 只告警并回退默认值，**不会因设置文件让渲染失败**。字段缺失按默认值补齐，未知字段忽略；未知 `version` 告警后仍按当前格式解析。
- 三条 Tauri 命令：
  - `get_multi_gpu_settings() -> MultiGpuSettings`：读取并清洗设置（文件缺失返回默认值）。
  - `set_multi_gpu_settings(settings) -> MultiGpuSettings`：整对象写入，要求携带全部规范键（拒绝部分字段，避免其余字段被重置为默认）；按下方范围清洗/钳制后持久化，返回实际生效值。
  - `get_vulkan_adapters() -> VulkanAdapters`：独立的 `ash` 探测（运行在 `spawn_blocking` 中，不触碰 miniquad 上下文），返回 `{ adapters, selected: null }` 供设置页列出显卡；探测失败不清除已保存的排除项与主卡。

### 生效时机与优先顺序

- 设置随 `RenderParams.multi_gpu_settings`（`#[serde(default)]`）传递：`Task::new` 在任务入队时快照一次 `multi_gpu.json`，`render::main` 再做防御性清洗，worker 通过 `WorkerInit.params` 继承同一快照。**修改只影响之后入队的任务**，已排队或正在渲染的任务保持旧值。设置从不改写预设或 `RenderConfig.multiGpu`。
- 实际启用多卡需要同时满足以下条件，任一不满足都会记录日志并回退单卡：
  1. 预设开启 `RenderConfig.multiGpu`；
  2. 全局总开关 `enabled == true`（关闭后所有渲染强制单卡，内置 Vulkan 编码器的单卡渲染仍使用关键帧间隔）；
  3. 既有配置门槛：开启硬件加速、编码为 `h264`/`hevc`、编码器为 `auto`/`vulkan`、未设置 `PHITK_NULL_SINK`、H.264 不超过 4096×4096、帧率 > 0、宽高为正偶数；
  4. 按设备策略筛选后，报告支持所用编码的适配器不少于 2 张；
  5. 总帧数不少于推导出的最短时长。

### 设置项与范围

设置页常驻显示总开关、状态、显卡列表与主卡（已选显卡不少于 2 张时），“高级调校”折叠区内是其余项；控件即改即存（滑块防抖 300ms，无保存按钮），保存失败回滚并提示。

| 键 | 默认值 | 界面范围 | Rust 钳制 | 作用 |
|---|---|---|---|---|
| `enabled` | `true` | 开关 | — | 全局总开关，与预设开关取“与” |
| `disabledDevices` | `[]` | 每张显卡一个复选框（排除列表） | 去重，最多 32 项 | 排除显卡；条目为 `{index, vendorId, deviceId, name}` |
| `primaryDevice` | `null`（自动） | 下拉：自动 + 已启用且支持编码的显卡 | — | 指定主卡；后端把它移到 `selected[0]`，不额外设置标志位 |
| `includeIntegrated` | `true` | 开关（高级调校） | — | 关闭时排除核显 |
| `maxDevices` | `null`（自动） | 自动 / 2 / 3 / 4 / 6 / 8 | `Some(n)` 钳制到 2..=16 | 主卡选出后截断参与显卡数，主卡始终保留 |
| `schedule.sampleSeconds` | `2.0` | 1–5，步进 0.5 | 0.25–10 | 主卡单独渲染的校准采样秒数，同时决定最短输出时长 |
| `schedule.primaryChunkSeconds` | `2.5` | 1–5，步进 0.5 | 0.5–10 | 主卡单个工作块的目标墙钟耗时（秒） |
| `schedule.auxChunkSeconds` | `2.0` | 1–5，步进 0.5 | 0.5–10 | 每张辅助卡工作块的目标墙钟耗时（秒） |
| `keyframeIntervalSeconds` | `2.0` | 1–10，步进 1 | 1–10 且取整 | 关键帧间隔（秒），按 `fps × 秒数` 换算帧；作用于多卡 worker 与内置 Vulkan 编码器的单卡路径 |
| `preflightTimeoutSeconds` | `60` | 10–300，步进 10 | 10–600 | 等待所有 worker 通过编码自检并报告就绪的最长时间 |
| `workerProfile` | `false` | 开关（高级调校） | — | 把 worker 各阶段耗时写入日志；与 `PHITK_WORKER_PROFILE` 取“或” |
| `version` | `1` | 不显示 | 保存时固定写回 `1` | 文件格式版本 |

- 非有限浮点数（`NaN`/`±Inf`）回落默认值。界面范围比 Rust 钳制更窄，例如 `preflightTimeoutSeconds` 手动写入 301–600 会原样显示，下次编辑再收窄到界面范围。`DeviceRef.name` 仅用于展示，不参与匹配，保存时去除控制字符并限制长度。

### 设备策略

1. 按当前渲染编码（H.264 或 HEVC）从全部可编码适配器中筛出候选；
2. 移除 `disabledDevices` 命中的卡：`vendorId` 与 `deviceId` 必须相同，且枚举 `index` 相同，或在候选中该 `vendor+device` 组合唯一（驱动重新编号后仍能命中）；
3. `includeIntegrated == false` 时移除核显；
4. 按枚举 `index` 去重；
5. 选举主卡：`primaryDevice` 在剩余候选中命中则作为主卡；未命中（被排除或记录失效）时记录信息并自动选择——优先第一张非核显卡，否则第一张；
6. 其余卡按“独显在前、同类型保持枚举顺序”稳定排序；
7. 若设置了 `maxDevices`，截断到 `max(2, maxDevices)`；剩余不足 2 张则回退单卡。

### 关键帧与最短时长

- `keyframeIntervalSeconds` 通过共享函数 `keyframe_interval_frames(fps, seconds)` 换算 GOP（`fps × round(clamp(seconds, 1, 10))`，至少 1 帧），默认 `2.0` 与旧行为 `fps × 2` 完全一致。单卡路径（内置 Vulkan H.264/HEVC/AV1 编码器）与多卡 worker 读取同一个值，因此该设置独立于全局多卡开关生效；走 FFmpeg 编码器的单卡渲染保持编码器自身的 GOP 默认值，不受该设置影响（单卡默认路径与输出保持不变）。
- 多卡模式下每个分段在分段相对第 0 帧强制关键帧（码流在 IDR 处重置以便拼接），实际关键帧间距还受每个分块的视频时长限制（分块目标是墙钟渲染耗时，而非视频时长）。
- 最短输出时长由采样时长推导：`min_frames = ceil(fps × max(4, 2 × sampleSeconds))`，默认采样 2.0s 时即旧的 `fps × 4`；总帧数小于该值或为 0 时回退单卡。

### 回退行为

- 全局开关关闭、预设未开启、配置门槛不满足、设备策略后不足 2 张可用显卡、总帧数过短：`prepare` / `set_total` 记录原因并返回，直接走单卡路径。
- 准备阶段出错：告警 `Multi-GPU preparation failed; using single GPU` 后走单卡。
- 保存的主卡不可用：告警并使用自动选择，不影响多卡本身；探测失败或列表为空不会清除已保存的排除项与主卡，界面保留并提示这些记录当前未匹配。
- 多卡运行期失败（主卡失败、预检超时、覆盖校验失败等）：整个渲染在单卡上重新开始（`Multi-GPU rendering failed; restarting on a single GPU`）。
- 辅助卡失败或心跳超时：由健康设备接管其未完成区间（见第 11 节），不整体回退。

## 3. 模块划分

| 模块 | 职责 |
|---|---|
| `multi_gpu.rs` | 模块入口，声明子模块并导出 `prepare` / `worker_main` 与设置类型 |
| `multi_gpu/settings.rs` | `MultiGpuSettings` / `DeviceRef` 的加载、清洗钳制、`DeviceRef` 匹配与 `CONFIG_DIR/multi_gpu.json` 原子保存 |
| `multi_gpu/prepare.rs` | 设备探测、按设置执行设备策略与角色分配（PRIMARY=0 / AUX=1..N−1）、启动 N 个 worker、生成 `PreparedRender` |
| `multi_gpu/process.rs` | worker 子进程生命周期、stdin 请求写入、stdout 事件读取、存活与心跳检测、速率 EWMA |
| `multi_gpu/progress.rs` | 进度账本：已提交分段的覆盖校验、设备忙碌时间统计、`MultiProgress` 事件生成 |
| `multi_gpu/protocol.rs` | 父子进程消息定义（`WorkerInit` / `Request` / `Event`，含关键帧间隔与分析开关）与按 codec 选择 `.h264` / `.h265` 的分段路径规则 |
| `multi_gpu/coordinator.rs` | 协调器事件循环：收事件、检查存活、结算辅助 worker、分配任务、发布进度、驱动 mux；预检超时取自设置 |
| `multi_gpu/mux.rs` | `OutputMux`：按连续帧序把完成分段流式送入 ffmpeg 封装（视频与已编码音频均流拷贝） |
| `multi_gpu/worker.rs` | worker 主流程：初始化编码器、场景预热、逐帧离屏渲染与编码提交、探针；关键帧间隔与性能分析来自 `WorkerInit` |
| `multi_gpu/worker/encoder.rs` | 编码线程封装：命令/结果通道、源图像槽回收、段文件有序写入与刷盘 |
| `multi_gpu_schedule.rs` | 纯逻辑调度器 `RenderSchedule`：N 设备时间线切分、动态再平衡、回收区间与覆盖不变量；`ScheduleSettings` 保存采样与分块时长 |
| `gpu_info.rs` | 独立 Vulkan 适配器探测（`get_vulkan_adapters`）与 MSAA 采样数查询（`get_msaa_sample_counts`） |
| `vulkan_video.rs` / `vulkan_encode.rs` | 编码上下文：NV12 源图像与拷贝信号量、异步编码槽、查询结果与码流读取 |
| `prpr-miniquad`（Vulkan 后端） | 离屏渲染模式：命令缓冲环、fence 回收、帧内纹理上传记录、YUV/NV12 拷贝记录 |

## 4. 角色分配与时间线模型

时间线由帧区间 `[0, total)` 表示，调度器不处理帧内容，只处理区间：

- **PRIMARY（主卡，优先离散显卡，index 0）**：渲染开头一段校准采样（默认 `2s`，由 `schedule.sampleSeconds` 配置），随后拥有自己初始区域，之后可接管其它设备未派发的尾部或故障设备回收区。
- **AUX（辅助卡，其余选中的显卡，index 1..N−1）**：从各自初始区域起点连续正向渲染，每块渲染完成上报实测速率作为后续切分依据。
- 初始切分：`sample_end = min(total, ceil(fps × 采样秒数))`（默认 2s），剩余区间按设备数等分：
  `region_start(i) = sample_end + floor((total − sample_end) × i / N)`，
  `region_end(i) = sample_end + floor((total − sample_end) × (i + 1) / N)`，设备 `i` 预约 `[region_start(i), region_end(i))`（PRIMARY 的预约从 `sample_end` 开始，采样段单独派发）。
- 每张卡的第一块任务同时充当速率采样：辅助卡不需要先渲染片尾探针再回退重放，避免为测速额外付出场景重建与预热成本。

## 5. 调度器（`RenderSchedule`）

### 状态模型

- `devices[index]`：每个设备独立维护 `reserved`（尚未派发给自己的区间）、`active`（已派发未完成的区间）、`rate`（最近实测速率）、`prep`（观测到的最大准备耗时）、`stopped`（故障退出）、`finished`（无更多工作）；
- `recovery: VecDeque<Range<u64>>`：故障设备的活动区间与未派发区间，由任意健康设备补做；
- `sample_issued` / `sample_done`：PRIMARY 的校准采样段（默认 `2s`）状态；
- `mux_ready`：PRIMARY 清空初始预约区后置位，作为开始流式封装的放行条件。

### 派发与再平衡

- `next_job(index, live_rates, active_remaining)`：
  1. PRIMARY 首次调用返回采样段 `0..sample_end`；采样完成前其它请求返回 `None`；
  2. 从自己的 `reserved` 头部切出约 `primaryChunkSeconds × rate`（PRIMARY，默认 2.5s）或 `auxChunkSeconds × rate`（AUX，默认 2.0s）的连续块；
  3. 自己的预约区用尽后优先消费 `recovery` 队首；
  4. 仍无工作且其它设备还有未派发预约区间时，从预约区间最长的设备尾部窃取份额：
     `S = Σ rate_k`，`W = Σ (active_remaining_k + reserved_len_k)`，
     `usable = max(0, W − prep_i × (S − rate_i))`，
     `share = round(usable × rate_i / S)`。
     份额扣除窃取者跳转预热成本后令所有设备期望完成时间相同；与两卡公式 `usable × pr / (pr + hr)` 一致。窃取者拿到该尾部区间后从其起点向前连续渲染。
  5. 辅助卡无任何可派发区间且份额为 0 时置为 `finished`，不再派发。
- 块大小按“实测速率 × 目标墙钟秒数”取整，最小 1 帧，避免慢卡因最小块门槛被饿死。

### 覆盖与回收

- `completed(index, rate, preparation)` 清空该设备 active 区间、更新速率与准备耗时；PRIMARY 清空初始预约后置位 `mux_ready`。
- `stop_device(index)`：仅作用于辅助卡，将其 active 区间与未派发预约区间按起点排序后推入 `recovery`，状态置为 `stopped`；所有健康设备的 `next_job` 都能消费 `recovery`。
- 已提交分段以 `start` 为键存入 `Progress.jobs`（`BTreeMap<u64, Segment>`）。`valid_coverage` 校验：从 0 开始、首尾相接、无重叠与空区间，最终恰好覆盖 `total`。

## 6. 协调器事件循环

```
loop while !progress.is_complete():
    receive_event()        等待 worker 事件（100ms 超时）
    check_workers()        进程存活 / 心跳超时 / 预检超时
    settle_auxiliaries()   无更多工作的辅助 worker 回收其进程
    assign_idle()          向所有空闲且 Ready 的 GPU 派发下一块
    progress.publish()     向 UI 发送 MultiProgress
    mux.pump()             连续完成分段喂给封装器
    log_progress()         每 10% 输出与单卡一致的 Rendering 进度行
validate_coverage()
stop_workers()
mux.finish()
```

- `assign_idle` 遍历所有设备，每次派发前读取所有 worker 的实时速率（进度事件与完成事件驱动的 EWMA）与各自活动块的剩余帧数，传给调度器，因此 N 卡再平衡随实测状态持续进行。
- `assign` 写 stdin 失败或辅助卡进程异常时调用 `stop_auxiliary(index, reason)` 回收区间，由其余健康设备（含 PRIMARY）接管；PRIMARY 失败直接中止任务。
- `Event::Progress { job, frames, seconds }` 更新 `Worker.active` 与速率；`Event::Complete { job, preparation, seconds }` 触发 `Progress::commit`、速率结算与 `schedule.completed`。
- 循环结束后 `Progress::report` 统计每张卡忙碌时长，关闭进程并等待封装器写完。

## 7. Worker 渲染与编码流水线

### 初始化

- 按 `WorkerInit` 创建 `VideoContext`：按 `video_codec` 创建 H.264 或 HEVC 会话 + 16 个 NV12 源图像槽（`G8_B8_R8_2PLANE_420_UNORM`，图形/视频队列共享）。HEVC 的 coded 尺寸按最小 CU 与 `encodeInputPictureGranularity` 对齐，源图像按 coded 尺寸分配，超出显示尺寸的部分由 SPS conformance window 裁剪。
- 开启 miniquad 离屏模式，创建 2 套 `MSRenderTarget` 与 `YuvTarget`（与命令缓冲环深度一致）。
- PRIMARY 在 Ready 前预加载场景；所有辅助 worker 各执行 40 帧彩色探针编码与解码校验（探针文件按 codec 使用 `.h264` / `.h265`，解码输入格式对应 `h264` / `hevc`），随后立即加载场景，使探测与场景加载同 PRIMARY 的采样渲染重叠。
- 关键帧间隔由 `prepare()` 按设置换算为帧数，经 `WorkerInit.keyframe_interval_frames` 下发（缺省为 0 时回退 `fps × 2`）；`WorkerInit.profile` 与 `PHITK_WORKER_PROFILE` 取“或”决定是否输出逐阶段耗时日志。探针策略固定：辅助卡必探针、主卡不探针，不提供开关。

### 逐帧阶段

`RenderWorker::render(job)` 中每个帧 `begin..end`：

1. **acquire**：从 16 个源槽的空闲队列取槽；无空闲槽时阻塞等待编码线程返回结果。
2. **begin_offscreen_frame**：等待该命令缓冲槽上一轮 fence，回收该槽的 stream/uniform arena 并重置命令缓冲。
3. **Update**：按帧时间推进 `TimeManager` 与场景状态（判定、音符、粒子）。
4. **Render**：绘制场景到离屏 `MSRenderTarget`（可配置 MSAA 采样数）。
5. **Yuv**：把场景输出转换为两个平面目标——Y 为 `R8` 全分辨率，UV 为 `RG8` 半分辨率。
6. **Copy**：`record_yuv_copy_to_image` 在图形命令缓冲中插入布局屏障，把 Y/UV 分别 `cmd_copy_image` 到源槽 NV12 图像的 PLANE_0/PLANE_1，恢复目标布局，并把该帧绑定到拷贝信号量；`finish_offscreen_frame` 提交图形队列并携带该信号量。
7. **submit**：把源槽、帧序号与关键帧标记发给编码线程；关键帧标记按分段相对帧号 `(frame − begin) % 关键帧间隔 == 0` 计算，保证每个分段首帧为关键帧。
8. **report_progress**：每 `200ms` 上报已写入帧数与编码耗时。

- 区间起点之前的场景状态由 `prepare_scene` 推进：大部分前缀只执行 `scene.update()` 而不实际绘制，只在进入任务前约 `2s` 的窗口实际渲染，以保留粒子发射器与着色器反馈状态；这段准备耗时单独计入 `preparation`，不污染段速率。
- 需要回退（`next_frame > begin`）时先 `wait_offscreen_idle`，重载场景并重放状态。
- 图形提交与视频队列编码通过信号量解耦：图形队列不等编码完成，只在复用命令缓冲槽时等待 2 帧前的 fence。

### 编码线程

- `EncoderPipeline` 独占 `VideoContext`，渲染线程通过 `Command::Frame` / `Command::Flush` 驱动。
- 在飞上限 `MAX_IN_FLIGHT = 4`；达到上限时先回收最旧帧（等待编码 fence、读取查询结果中的码流长度、拷贝码流字节），再提交新帧。
- `SegmentEncoder` 保证输出严格按帧序：`EncodedFrame.index` 必须等于 `written`，否则报错；写完的源槽归还空闲队列，段文件使用 `1 MiB` `BufWriter`。
- 段结束时发送 `Flush` 并排空所有在飞编码，随后发送 `Event::Complete`。

## 8. Vulkan 编码与离屏同步设计

### 异步编码上下文

- `VideoContext` 保存一个 H.264 或 HEVC 编码会话（同一会话保证 P 帧参考关系正确）、16 个 NV12 源图像及每个源槽的**拷贝信号量**。
- `vulkan_encode` 的异步槽（`ASYNC_SLOT_COUNT = 4`）各自持有命令缓冲、fence、码流缓冲与查询池。提交路径只记录并 `queue_submit`（视频队列等待源槽拷贝信号量），不等待 fence；回收路径按提交顺序取最旧槽，等待 fence 后读取查询结果，并在 IDR 帧前补写参数集。H.264 与 HEVC 共用 `encode_h26x` 的 I/P 预测结构、DPB 槽轮换、码率控制重置与异步回收路径，仅 picture/slice 结构按 codec 分支；HEVC 每个 P 帧内联短时 RPS（单参考、负向 delta POC 0）。
- 所有源图像在初始化阶段通过一次命令提交完成布局转换，避免逐槽提交的启动开销。

### 离屏帧环（miniquad）

- `enable_offscreen_video` 把交换链帧替换为 `MAX_FRAMES_IN_FLIGHT = 2` 的命令缓冲环，每槽一个 fence；离屏模式不再获取或呈现交换链图像，也没有默认帧缓冲渲染通道。
- `begin_offscreen_frame` 是该模式下唯一的逐帧主机等待点：等待槽位上一轮 fence，重置该槽 arena 与命令缓冲后开始录制。
- `finish_offscreen_frame` 结束命令缓冲，提交图形队列，携带可选 `offscreen_copy_signal` 信号量，并推进环槽位。
- 离屏帧内的纹理局部更新（文字图集等）不再走“单独提交 + `queue_wait_idle`”的同步路径：`upload_texture` 把数据追加到当前帧的 stream arena，在当前命令缓冲中记录 `barrier → cmd_copy_buffer_to_image → barrier`；arena 随帧 fence 回收。非离屏路径保留原有 staging 缓冲一次性提交。
- YUV/NV12 拷贝与纹理上传共用一组内部辅助函数（`offscreen_transfer_buffer`、`record_yuv_to_nv12`、`color_image_barrier`、`plane_image_copy`、`buffer_image_copy` 等），集中维护图像布局转换与屏障参数。
- 帧缓冲状态（`pending`、pipeline/索引/顶点绑定、`offscreen_copy_signal`）在两个离屏入口显式复位，避免上一帧或场景重载前的状态残留。
- 删除纹理时会同步从 `pending.sampled` 移除对应索引，`transition_pass_texture` 遇到已释放（`image` 为空）的纹理直接跳过；避免字库图集扩容等运行期重建纹理后，旧索引仍触发对空图像的布局屏障。

## 9. 输出封装（`OutputMux`）

- 每个分段完成后先校验存在且非空，再进入 `Progress.jobs`；`OutputMux::pump` 只在 `schedule.mux_ready` 为真且下一个连续分段（键等于 `next`）已提交时启动流式封装。
- 启动封装前调用 `finish_audio` 汇合后台音频编码线程；随后拉起 `ffmpeg`，视频按 codec 以 `-f h264 -r <fps> -i pipe:0` 或 `-f hevc -r <fps> -i pipe:0` 原始码流输入，音频作为第二输入；视频 `-c:v copy` 流拷贝，H.264 使用 `-tag:v avc3`、HEVC 使用 `-tag:v hev1`（允许各分段携带自己的参数集），音频 `-c:a copy`，两者都直接流拷贝封装，不再二次重编码。
- 分段数据由独立 `gpu-mux-writer` 线程读取文件并写入 ffmpeg stdin，协调器只做非阻塞入队，避免管道背压阻塞控制循环。
- `finish` 校验 `next == total` 后关闭输入并等待封装进程退出。

## 10. 进度与状态上报

- worker 通过 `Event::Progress` 上报当前块已渲染帧数与耗时；`Worker` 维护 EWMA 速率（进度权重 0.5、完成权重 0.6），既用于调度又用于展示。
- `Progress::publish` 计算每卡贡献：
  - `frames`：已提交帧数 + 当前活动块中已渲染帧数；
  - `assigned`：每张辅助卡 = 已提交帧 + 活动块长度 + 仍在预约的未派发区间；主卡 = `total − Σ 辅助卡 assigned`；
  - `DeviceProgress { name, fps, frames, assigned }` 按设备顺序随 `IPCEvent::MultiProgress` 发往主进程，更新 `TaskStatus::Rendering { multi_gpu, devices, ... }`（UI 按数组长度动态渲染任意数量进度条）。
- 协调器按 10% 步长输出与单卡同格式的 `Rendering:` 日志行，供日志仪表盘解析总进度；各 GPU 忙碌时长在收尾的 `Multi-GPU: segment rendering finished ...` 行汇报。

## 11. 故障处理与回退

- **入口回退**：全局开关关闭、编码器配置不支持、设备策略后可用显卡不足 2 张、总帧数不足或准备失败时，`prepare` 返回 `None`（准备出错则告警后按 `None` 处理），由主流程走单卡路径；`set_total` 在 `total == 0` 或 `total < ceil(fps × max(4, 2 × sampleSeconds))`（默认即 `fps × 4`）时拒绝启用多卡。具体门槛见第 2 节。
- **分辨率上限**：多卡内置 Vulkan H.264 编码上限为 4096×4096，`prepare` 在 `video_codec == "h264"` 且任一维度超过该值时静默返回 `None`；但入口会先把超过 4096 的硬件 H.264 请求改写为 HEVC，因此这类请求最终会按 HEVC 尝试多卡（HEVC 多卡不设该上限，由各 worker 创建会话时按设备 `maxCodedExtent` 校验）。NVENC 与 Vulkan H.264 均限 4096×4096，8K 需要 HEVC/AV1。
- **辅助卡失败**：worker 进程退出、心跳超时 30s、探针失败或派发写入失败，都会触发 `stop_auxiliary(index, reason)`：该卡的活动区间与未派发区间进入 `recovery` 队列交给任意健康设备补做；UI 仍保留全部设备名称。
- **主卡失败与预检超时**：主卡失败，或启动后 `preflightTimeoutSeconds`（默认 60s）内并非所有 worker 都已报告就绪，协调器返回错误；主流程告警后在单卡上重新开始整个渲染，同时输出各 worker stderr 日志尾用于诊断。
- **重做边界**：辅助卡已提交完成的块永远保留；失败时只重做未提交的活动块与未派发区间。切块按目标块时长（主卡默认 2.5s、辅助卡默认 2.0s，见第 2 节）切分，使重做代价可控。
- **取消任务**：任务取消时在 Windows 上终止渲染进程树，同时持续读取子进程 stderr，避免日志管道写满导致渲染进程阻塞。

