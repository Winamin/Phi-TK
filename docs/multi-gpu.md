# 多卡渲染架构设计

> [!WARNING]
> 这是一个实验性功能，在其它环境可能会导致软件崩溃与渲染过慢。支持任意 N 张支持 Vulkan Video H.264 或 HEVC 编码的显卡并行（检测到的所有可编码适配器都会加入；已验证 Windows 下 NVIDIA 独显 + AMD 核显有明显收益）。内置 Vulkan H.264 编码上限为 4096×4096，超过该尺寸（例如 8K）时硬件 H.264 请求会先被改写为 HEVC，因此多卡也会按 HEVC 走（需要至少两张支持 HEVC 编码的卡）；HEVC 多卡不受 4096 限制，按各设备能力创建会话并由探针校验。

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
        └─ ... 每个可编码适配器一个 worker
```

- 所有 worker 通过 `MINIQUAD_VULKAN_DEVICE_INDEX` 指定要打开的物理设备枚举索引（不按 vendor / 驱动族过滤），因此可以任意组合 N 张支持 Vulkan H.264/HEVC 编码的显卡（包括同厂商多张卡）；启动后核对实际选中的索引与 vendor/device ID，保证不同 worker 不会落到同一物理设备。
- 设备选择不限定厂商，只要求适配器具备图形队列与 `VK_KHR_video_queue` / `VK_KHR_video_encode_queue`，并按 `video_codec` 检查 `VK_KHR_video_encode_h264`（`h264_encode`）或 `VK_KHR_video_encode_h265`（`hevc_encode`）；检测到的所有可编码适配器都会加入，主卡优先选择离散显卡，其余设备按“离散优先、同类型保持枚举顺序”排列为辅助 worker。
- 父子进程只通过 stdin/stdout 协议与临时目录中的分段文件通信；渲染数据不经过 IPC。
- worker 是同一个可执行文件的 `render-worker <assets>` 入口，内部复用单卡的场景构建、`YuvTarget`、`VideoContext` 与 `VulkanVideoEncoder`。

## 3. 模块划分

| 模块 | 职责 |
|---|---|
| `multi_gpu.rs` | 模块入口，声明子模块并导出 `prepare` / `worker_main` |
| `multi_gpu/prepare.rs` | 设备探测、角色分配（PRIMARY=0 / AUX=1..N−1）、启动 N 个 worker、生成 `PreparedRender` |
| `multi_gpu/process.rs` | worker 子进程生命周期、stdin 请求写入、stdout 事件读取、存活与心跳检测、速率 EWMA |
| `multi_gpu/progress.rs` | 进度账本：已提交分段的覆盖校验、设备忙碌时间统计、`MultiProgress` 事件生成 |
| `multi_gpu/protocol.rs` | 父子进程消息定义（`WorkerInit` / `Request` / `Event`）与按 codec 选择 `.h264` / `.h265` 的分段路径规则 |
| `multi_gpu/coordinator.rs` | 协调器事件循环：收事件、检查存活、结算辅助 worker、分配任务、发布进度、驱动 mux |
| `multi_gpu/mux.rs` | `OutputMux`：按连续帧序把完成分段流式送入 ffmpeg 封装（视频与已编码音频均流拷贝） |
| `multi_gpu/worker.rs` | worker 主流程：初始化编码器、场景预热、逐帧离屏渲染与编码提交、探针 |
| `multi_gpu/worker/encoder.rs` | 编码线程封装：命令/结果通道、源图像槽回收、段文件有序写入与刷盘 |
| `multi_gpu_schedule.rs` | 纯逻辑调度器 `RenderSchedule`：N 设备时间线切分、动态再平衡、回收区间与覆盖不变量 |
| `vulkan_video.rs` / `vulkan_encode.rs` | 编码上下文：NV12 源图像与拷贝信号量、异步编码槽、查询结果与码流读取 |
| `prpr-miniquad`（Vulkan 后端） | 离屏渲染模式：命令缓冲环、fence 回收、帧内纹理上传记录、YUV/NV12 拷贝记录 |

## 4. 角色分配与时间线模型

时间线由帧区间 `[0, total)` 表示，调度器不处理帧内容，只处理区间：

- **PRIMARY（主卡，优先离散显卡，index 0）**：渲染开头 `2s` 采样段，随后拥有自己初始区域，之后可接管其它设备未派发的尾部或故障设备回收区。
- **AUX（辅助卡，其余可编码显卡，index 1..N−1）**：从各自初始区域起点连续正向渲染，每块渲染完成上报实测速率作为后续切分依据。
- 初始切分：`sample_end = min(total, ceil(fps × 2s))`，剩余区间按设备数等分：
  `region_start(i) = sample_end + floor((total − sample_end) × i / N)`，
  `region_end(i) = sample_end + floor((total − sample_end) × (i + 1) / N)`，设备 `i` 预约 `[region_start(i), region_end(i))`（PRIMARY 的预约从 `sample_end` 开始，采样段单独派发）。
- 每张卡的第一块任务同时充当速率采样：辅助卡不需要先渲染片尾探针再回退重放，避免为测速额外付出场景重建与预热成本。

## 5. 调度器（`RenderSchedule`）

### 状态模型

- `devices[index]`：每个设备独立维护 `reserved`（尚未派发给自己的区间）、`active`（已派发未完成的区间）、`rate`（最近实测速率）、`prep`（观测到的最大准备耗时）、`stopped`（故障退出）、`finished`（无更多工作）；
- `recovery: VecDeque<Range<u64>>`：故障设备的活动区间与未派发区间，由任意健康设备补做；
- `sample_issued` / `sample_done`：PRIMARY 的 `2s` 采样段状态；
- `mux_ready`：PRIMARY 清空初始预约区后置位，作为开始流式封装的放行条件。

### 派发与再平衡

- `next_job(index, live_rates, active_remaining)`：
  1. PRIMARY 首次调用返回采样段 `0..sample_end`；采样完成前其它请求返回 `None`；
  2. 从自己的 `reserved` 头部切出约 `2.5s × rate`（PRIMARY）或 `2.0s × rate`（AUX）的连续块；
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

### 逐帧阶段

`RenderWorker::render(job)` 中每个帧 `begin..end`：

1. **acquire**：从 16 个源槽的空闲队列取槽；无空闲槽时阻塞等待编码线程返回结果。
2. **begin_offscreen_frame**：等待该命令缓冲槽上一轮 fence，回收该槽的 stream/uniform arena 并重置命令缓冲。
3. **Update**：按帧时间推进 `TimeManager` 与场景状态（判定、音符、粒子）。
4. **Render**：绘制场景到离屏 `MSRenderTarget`（可配置 MSAA 采样数）。
5. **Yuv**：把场景输出转换为两个平面目标——Y 为 `R8` 全分辨率，UV 为 `RG8` 半分辨率。
6. **Copy**：`record_yuv_copy_to_image` 在图形命令缓冲中插入布局屏障，把 Y/UV 分别 `cmd_copy_image` 到源槽 NV12 图像的 PLANE_0/PLANE_1，恢复目标布局，并把该帧绑定到拷贝信号量；`finish_offscreen_frame` 提交图形队列并携带该信号量。
7. **submit**：把源槽、帧序号与关键帧标记发给编码线程。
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

- **入口回退**：`prepare` 在可编码设备不足 2 张、编码器配置不支持、帧数不足或准备失败时返回 `None`，由主流程走单卡路径；`set_total` 在 `total < fps × 4` 时拒绝启用多卡。
- **分辨率上限**：多卡内置 Vulkan H.264 编码上限为 4096×4096，`prepare` 在 `video_codec == "h264"` 且任一维度超过该值时静默返回 `None`；但入口会先把超过 4096 的硬件 H.264 请求改写为 HEVC，因此这类请求最终会按 HEVC 尝试多卡（HEVC 多卡不设该上限，由各 worker 创建会话时按设备 `maxCodedExtent` 校验）。NVENC 与 Vulkan H.264 均限 4096×4096，8K 需要 HEVC/AV1。
- **辅助卡失败**：worker 进程退出、心跳超时 30s、预检超时 60s、探针失败或派发写入失败，都会触发 `stop_auxiliary(index, reason)`：该卡的活动区间与未派发区间进入 `recovery` 队列交给任意健康设备补做；UI 仍保留全部设备名称。
- **主卡失败**：协调器返回错误并终止任务，同时输出各 worker stderr 日志尾用于诊断。
- **重做边界**：辅助卡已提交完成的块永远保留；失败时只重做未提交的活动块与未派发区间。切块时块长限制在约 2 秒工作量，使重做代价可控。
- **取消任务**：任务取消时在 Windows 上终止渲染进程树，同时持续读取子进程 stderr，避免日志管道写满导致渲染进程阻塞。

