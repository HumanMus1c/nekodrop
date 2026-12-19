# AI 助手 · MCP

[v3.5.0 Stable](https://github.com/zheznanohana/nekodrop/releases/tag/v3.5.0)

简体中文 · [English](MCP-en)

用一句话开始：“我的 iPhone 搜不到电脑。先检查运行状态，对照 Wiki 告诉我下一步怎么试。”

## 连接

1. 新安装默认勾选 **AI 助手 (MCP)**。打开 nekodrop，选左侧闪电图标，查看 **启用 MCP 服务** 开关。
2. 选 **配置提示词 → 复制**，粘贴给 Codex、Claude Code 等支持本地 MCP 的客户端。手动配置时用 **MCP 配置 → 复制**，将 nekodrop 这一项合并到已有服务器列表。
3. 让客户端调用 `overview`，核对版本、服务状态和可见设备数量。若客户端尚未刷新服务器列表，重启该客户端。

Codex 的 TOML 示例（以页面生成的实际路径为准）：

```toml
[mcp_servers.nekodrop]
command = 'C:\Program Files\nekodrop\nekodrop-mcp.exe'
args = ["--stdio"]
```

首次启动默认开启只读服务，手动关闭后下次启动仍保持关闭。打开 **允许写入**，可选 30 分钟、1 小时、本次运行或永久。永久授权随下次启动生效，关掉写入或服务可撤销。**允许性能调优**每次单独开启。页面显示本次调用与修改次数。重新运行安装程序并取消勾选 AI 助手可以移除组件。

## 排查与修复

- `diagnose` 汇总协议、服务、无线电和匿名传输阶段。用 `wiki_search` 查找中英文小节，通过 `nekodrop://wiki/页面名` 阅读对应的随版本发布的离线文档。
- `repair_discovery` 让系统服务重试唤醒无线电；再看 `overview`，检查发现和收发。用 `set_speed_display` 开关传输速度显示，`undo` 恢复上一次显示设置。
- `workflow` 或 MCP Prompts 提供 `fix-nekodrop`、`add-wifi-card`、`wifi-card-adapter`、`throughput`、`field-testing` 和 `report-regression`。在源码目录中，支持委派的客户端可把网卡适配交给同名 Agent。

## 查询日志与收发历史

- “上周五最后一次发送失败是什么时候？”用 `history_query` 查询本机历史，可按日期（YYYY-MM-DD）、方向（sent / received）和结果（done / failed / cancelled / declined）筛选。返回时间、方向、字节数、类型和错误分类。
- “刚才是证书问题还是超时？”用 `log_query` 查询本次启用 MCP 后的服务和协议诊断，按 source、category 和时间范围（含 since_ms、until_ms 两端）筛选。保留最近 60 分钟，最多 8192 条，关闭 MCP 清空。报告速览统计近 10 分钟采到的分类事件，01 显示实际覆盖秒数、容量截断和未展示组数。10 按来源、事件、分类、代码和信号归并，展示最近 32 组；用 log_query 分页查单条记录。同组首末时间不代表故障持续时间。
- 每次默认返回 20 条，limit 最大 50，按 next_offset 继续。用 `overview` 的 trace 核对传输阶段，`audit` 查看 AI 修改记录。

## 传输测试

在对话中告诉 AI 用两台电脑还是手机测试，由它在同一客户端连接内用 `test_begin` 标记起点，完成一轮后调用 `test_results`。每轮只测一对设备。

| 测试 | 操作 | 核对 |
| --- | --- | --- |
| 双端对测 · peer | 两台电脑分别开始测量，用同一文件来回各发一次 | 对照两端协议、方向、字节数和完成事件，用 Get-FileHash 比较 SHA-256 |
| 手机或其他终端 · phone | 用手机发到电脑，再发回手机 | 电脑读取本机事件，用户在对端确认文件能打开、内容一致 |

## 网卡调优

1. 用 `profile_export` 保存网卡、模式和当前参数。保持对端、方向、文件大小、距离不变，先做至少三轮基线测试。
2. 查看 `overview` 里的 supportedOptions、lost_windows 和当前值。空闲时用 `trial_start` 提交一个参数及其基线值。可选项依网卡而定：highThroughput、coexPlan、dataPlaneAccel、stationWifi6、fastUnlock。固定信道用 `channel_trial`，可选 0（自动）、6、44、149。
3. 等 radioTrial 显示目标值且无线电恢复工作，再做相同测试。AirDrop 样本按方向记录 MiB/s；`compare_runs` 比较两组样本的中位数。事件不完整则重新采样。
4. `trial_stop` 可提前结束。服务在 120 秒后自动恢复，下一轮间隔 120 秒。试验期间可在 **AI 助手 → 调优配置** 保存本次调优。

### 缓冲区与配置文件

先用 `buffer_status` 读取活动协议的当前值、保存值、默认值和范围。缓冲区以 1 KiB 为步长，通道数以 1 为步长。示例：调用 `buffer_trial` 并传入 `{"protocol":"airdrop","values":{"tcpSend":4096,"fileRead":384}}`，重新建立连接并传输同一文件，再用 `buffer_status` 查看实际套接字字节数。一次改一项方便归因。

| 协议 | 可调字段 |
| --- | --- |
| airdrop | tcpSend、tcpReceive、httpRead、fileRead、flushThreshold、diskWrite、dvzipRead、zipRead |
| localsend | fileRead、receiveCopy |
| quickshare | lanChunk、bluetoothChunk、relaySend、relayReceive |
| mta | archiveCopy、download |
| xiaomi | download |
| xiaomi-lyra | hashRead、fileRead、sendLanes（1–32）、receiveLanes（1–8） |
| huaweishare | fileRead、streamRead、streamWrite、controlRead |

**导出** 生成 `.nekotune`，包括当前生效的配置（含试调项）。**导入** 核对 nekotune/1 版本、SHA-256、网卡 ID、支持项和参数范围，确认变更后保存。**还原** 恢复调优前的网卡参数和协议默认缓冲区。文件只包含调优值和适配信息。要发布面向指定网卡的新开关，见 [网卡实验包](Experiments)。

## 排障报告与反馈

先描述现象，比如“手机能看到电脑，点发送后一直没反应”。助手用 `diagnose` 对照本次操作的协议、时间、方向、阶段、日志分类和失败记录，说明卡在哪里、可能原因和下一步怎么验证。复测成功就结束。仍需反馈时，`prepare_feedback` 的 `report` 模式先在对话里给出可复制的报告。

报告采用 Markdown，保留 Windows 构建号和 UBR、系统服务状态、网卡和驱动、接口计数器、协议配置与在线状态、无线电参数、缓冲区、传输阶段、错误分类、性能样本与操作结果。初步分析在报告外。助手会问：“你会用 GitHub 提交或补充 Issue 吗？请回答「会」「不会」或「暂不反馈」。”

### 回答「不会」：发到用户群

1. 在对话中找到以 `# nekodrop 排障报告` 开头的内容，点击复制。只读模式也能复制。
2. 想要文件？允许写入后请助手调用 `save_report`。文件保存在 `%LOCALAPPDATA%\nekodrop\reports`，扩展名是 `.md`。助手会给你文件路径和一行以 `notepad.exe` 开头的命令。
3. 复制整行命令，按住 Windows 徽标键再按 R，松开后按 Ctrl+V，回车。在记事本里按 Ctrl+A 全选、Ctrl+C 复制。如果打开方式不对，右键文件 → 打开方式 → 记事本。找不到文件就复制聊天里的报告。
4. 打开 QQ，搜索群号 **1137780084**。还没加入时先申请加入 nekodrop 用户群。点群聊输入框，按 Ctrl+V，检查后发出。另说一句“从什么设备往什么设备发，停在哪一步”。文字太长时直接把 `.md` 文件拖进群聊，手机端可以先传给自己的 QQ 再转发。

### 回答「会」：在 GitHub 反馈

助手先搜索已有帖子并建议反馈位置。已有同类问题就补充新证据；程序故障用 `issue`，新网卡适配用 `new_card`，有代码和测试结果才用 `pull_request`。助手按表单生成标题和正文，给出链接。通过客户端的 GitHub 连接或 gh 提交前先预览。用 `audit` 查看最近 32 条操作记录，`report-regression` 核对引入回归的提交，用 `pr_reference` 关联原 PR 并 @ 作者。

本地桥接使用标准输入输出和 Windows 命名管道。诊断摘要包含网卡型号、协议、阶段和计数，文件名、路径、SSID、账号及密钥留在本机。客户端使用云模型时，返回的数据随客户端的会话发送。
