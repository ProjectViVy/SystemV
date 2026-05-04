# Phase 12: 工具库（Utils）

> 本阶段实现 system-v 的 50+ 通用工具模块，包括 Agent 工具、音频处理、
> 代码执行、加密、日期时间、环境变量、事件、字符串格式化、HTTP 客户端、
> JSON Schema、日志、MCP、媒体处理、消息处理、序列化、Shell、Token 计数等。
> 工具库是所有模块的共享基础设施。

---

## 状态: 待开始

---

## agno 范围

- `agno/utils/` — 50+ 工具模块

---

## system-v 当前状态

- Phase 2 已规划工具库模块列表
- 无具体实现

---

## 详细任务列表

### 12.1 核心工具模块

- [ ] `crates/system-v-core/src/utils/mod.rs` — 工具库入口
- [ ] `crates/system-v-core/src/utils/common.rs` — 通用工具函数
- [ ] `crates/system-v-core/src/utils/string.rs` — 字符串工具
- [ ] `crates/system-v-core/src/utils/format_str.rs` — 字符串格式化
- [ ] `crates/system-v-core/src/utils/safe_formatter.rs` — 安全格式化
- [ ] `crates/system-v-core/src/utils/merge_dict.rs` — 字典合并
- [ ] `crates/system-v-core/src/utils/enum.rs` — 枚举工具
- [ ] `crates/system-v-core/src/utils/names.rs` — 名称生成

### 12.2 日期时间工具

- [ ] `crates/system-v-core/src/utils/dttm.rs` — 日期时间工具
- [ ] 时间格式化
- [ ] 时区转换
- [ ] 相对时间计算

### 12.3 环境变量工具

- [ ] `crates/system-v-core/src/utils/env.rs` — 环境变量工具
- [ ] 环境变量读取
- [ ] 配置文件加载
- [ ] 默认值处理

### 12.4 序列化工具

- [ ] `crates/system-v-core/src/utils/serialize.rs` — 序列化工具
- [ ] `crates/system-v-core/src/utils/pickle.rs` — 序列化工具（Python pickle 兼容）
- [ ] `crates/system-v-core/src/utils/yaml_io.rs` — YAML 读写
- [ ] JSON 序列化/反序列化
- [ ] MessagePack 支持

### 12.5 HTTP 客户端工具

- [ ] `crates/system-v-core/src/utils/http.rs` — HTTP 客户端工具
- [ ] GET/POST/PUT/DELETE 请求
- [ ] 重试逻辑
- [ ] 超时处理
- [ ] 代理支持

### 12.6 JSON Schema 工具

- [ ] `crates/system-v-core/src/utils/json_schema.rs` — JSON Schema 工具
- [ ] Schema 生成
- [ ] Schema 验证
- [ ] Schema 合并

### 12.7 日志工具

- [ ] `crates/system-v-core/src/utils/log.rs` — 日志工具
- [ ] 结构化日志
- [ ] 日志级别
- [ ] 日志格式化

### 12.8 Token 计数工具

- [ ] `crates/system-v-core/src/utils/tokens.rs` — Token 计数工具
- [ ] tiktoken 集成
- [ ] 多模型 tokenizer 支持
- [ ] 文本截断

### 12.9 计时器工具

- [ ] `crates/system-v-core/src/utils/timer.rs` — 计时器
- [ ] 性能测量
- [ ] 超时控制

### 12.10 美化打印工具

- [ ] `crates/system-v-core/src/utils/pprint.rs` — 美化打印
- [ ] 表格打印
- [ ] JSON 美化
- [ ] 颜色输出

---

### 12.11 Agent 相关工具

- [ ] `crates/system-v-core/src/utils/agent.rs` — Agent 工具函数
- [ ] `crates/system-v-core/src/utils/message.rs` — 消息工具
- [ ] `crates/system-v-core/src/utils/response.rs` — 响应处理工具
- [ ] `crates/system-v-core/src/utils/response_iterator.rs` — 响应迭代器
- [ ] `crates/system-v-core/src/utils/team.rs` — Team 工具
- [ ] `crates/system-v-core/src/utils/prompts.rs` — 提示词工具
- [ ] `crates/system-v-core/src/utils/reasoning.rs` — 推理工具

### 12.12 媒体处理工具

- [ ] `crates/system-v-core/src/utils/media.rs` — 媒体处理工具
- [ ] `crates/system-v-core/src/utils/audio.rs` — 音频处理工具
- [ ] 图像处理
- [ ] 视频处理
- [ ] 音频转码

### 12.13 代码执行工具

- [ ] `crates/system-v-core/src/utils/code_execution.rs` — 代码执行辅助
- [ ] `crates/system-v-core/src/utils/shell.rs` — Shell 工具
- [ ] `crates/system-v-core/src/utils/os.rs` — 操作系统工具

### 12.14 加密工具

- [ ] `crates/system-v-core/src/utils/cryptography.rs` — 加密工具
- [ ] 哈希函数
- [ ] 对称加密
- [ ] 非对称加密

### 12.15 Web 工具

- [ ] `crates/system-v-core/src/utils/web.rs` — Web 工具
- [ ] URL 解析
- [ ] HTML 解析
- [ ] 网页抓取

### 12.16 MCP 工具

- [ ] `crates/system-v-core/src/utils/mcp.rs` — MCP 协议工具
- [ ] MCP 客户端
- [ ] MCP 服务器
- [ ] 工具发现

### 12.17 事件工具

- [ ] `crates/system-v-core/src/utils/events.rs` — 事件工具
- [ ] 事件发射
- [ ] 事件订阅
- [ ] 事件过滤

### 12.18 远程调用工具

- [ ] `crates/system-v-core/src/utils/remote.rs` — 远程调用工具
- [ ] HTTP 调用
- [ ] gRPC 调用
- [ ] 超时和重试

### 12.19 Callable 辅助函数

- [ ] `crates/system-v-core/src/utils/callables.rs` — Callable 辅助函数
- [ ] 函数包装
- [ ] 异步支持

### 12.20 函数工具

- [ ] `crates/system-v-core/src/utils/functions.rs` — 函数工具
- [ ] 函数注册
- [ ] 函数调用
- [ ] 参数验证

### 12.21 工具辅助函数

- [ ] `crates/system-v-core/src/utils/tools.rs` — 工具辅助函数
- [ ] 工具发现
- [ ] 工具验证
- [ ] 工具缓存

---

### 12.22 模型特定工具

- [ ] `crates/system-v-core/src/utils/models/mod.rs` — 模型工具入口
- [ ] `crates/system-v-core/src/utils/models/ai_foundry.rs` — Azure AI Foundry 工具
- [ ] `crates/system-v-core/src/utils/models/claude.rs` — Claude 特定工具
- [ ] `crates/system-v-core/src/utils/models/cohere.rs` — Cohere 特定工具
- [ ] `crates/system-v-core/src/utils/models/llama.rs` — Llama 特定工具
- [ ] `crates/system-v-core/src/utils/models/mistral.rs` — Mistral 特定工具
- [ ] `crates/system-v-core/src/utils/models/openai_responses.rs` — OpenAI Responses 工具
- [ ] `crates/system-v-core/src/utils/models/schema_utils.rs` — Schema 工具
- [ ] `crates/system-v-core/src/utils/models/watsonx.rs` — WatsonX 特定工具

### 12.23 打印响应工具

- [ ] `crates/system-v-core/src/utils/print_response/mod.rs` — 打印响应入口
- [ ] `crates/system-v-core/src/utils/print_response/agent.rs` — Agent 响应打印
- [ ] `crates/system-v-core/src/utils/print_response/team.rs` — Team 响应打印
- [ ] `crates/system-v-core/src/utils/print_response/workflow.rs` — Workflow 响应打印

### 12.24 OpenAI 兼容工具

- [ ] `crates/system-v-core/src/utils/openai.rs` — OpenAI 兼容工具
- [ ] 消息格式转换
- [ ] 工具格式转换
- [ ] 响应格式转换

---

## 验收标准

- [ ] 所有工具模块通过单元测试
- [ ] 工具模块无外部依赖（除标准库和常用 crate）
- [ ] 工具函数有完整的文档注释
- [ ] 工具函数支持同步和异步两种模式
- [ ] 工具函数有合理的错误处理
- [ ] 工具函数有性能基准测试

---

## 依赖

- Phase 1: 基础设施（crate 结构）
- Phase 2: 通用类型（错误系统、指标系统）

---

## 下一步

进入 Phase 13: 平台集成，实现 Client SDK、Cloud、Discord/Slack/Telegram/WhatsApp。
