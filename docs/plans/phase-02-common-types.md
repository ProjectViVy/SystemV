# Phase 2: 通用类型与基础设施

> 本阶段建立 system-v 的通用类型系统、错误层次、指标系统、过滤器 DSL、
> 注册表、工厂模式、工具库（50+ 模块）、API 客户端 SDK、云服务集成等基础设施。
> 这些是所有后续阶段的共享依赖。

---

## 状态: 待开始

---

## agno 范围

- `agno/media/` — 媒体类型
- `agno/exceptions/` — 异常层次
- `agno/utils/` — 50+ 工具模块
- `agno/api/` — API 客户端 SDK
- `agno/cloud/` — 云服务集成
- `agno/integrations/` — 第三方集成
- `agno/client/` — 客户端

---

## system-v 当前状态

- Phase 1 已完成基础错误类型（CompletionError, ErrorClass）
- 无媒体类型、指标系统、过滤器、注册表
- 无工具库、API 客户端、云服务集成

---

## 详细任务列表

### 2.1 Media 类型

- [ ] `crates/system-v-core/src/media/mod.rs` — Image, Video, Audio, File 数据类
- [ ] url/filepath/content 字段
- [ ] mime_type, format 支持
- [ ] 同步/异步内容加载
- [ ] 序列化/反序列化

### 2.2 完整异常层次

- [ ] `crates/system-v-core/src/error/mod.rs` — 重构错误系统
- [ ] AgentRunException
- [ ] RetryAgentRun
- [ ] StopAgentRun
- [ ] RunCancelledException
- [ ] AgnoError 基类
- [ ] ModelProviderError
- [ ] ModelRateLimitError
- [ ] ContextWindowExceededError
- [ ] ModelAuthenticationError
- [ ] EvalError
- [ ] InputCheckError / OutputCheckError
- [ ] CheckTrigger 枚举
- [ ] RemoteServerUnavailableError

### 2.3 Metrics 指标系统

- [ ] `crates/system-v-core/src/metrics/mod.rs` — 完整指标系统
- [ ] ModelType 枚举（MODEL, OUTPUT_MODEL, PARSER_MODEL, MEMORY_MODEL, REASONING_MODEL, etc.）
- [ ] BaseMetrics（input/output/total/audio/cache/reasoning tokens, cost）
- [ ] ModelMetrics（per-provider 指标累加）
- [ ] SessionMetrics（跨 run 聚合）
- [ ] RunMetrics（per-run 指标）
- [ ] MessageMetrics（per-message 指标）
- [ ] ToolCallMetrics（per-tool-call 指标）

### 2.4 Filters 搜索过滤 DSL

- [ ] `crates/system-v-core/src/filters/mod.rs` — 过滤表达式系统
- [ ] FilterExpr 基类
- [ ] EQ, NEQ, GT, GTE, LT, LTE 比较
- [ ] IN 包含
- [ ] CONTAINS, STARTSWITH 字符串
- [ ] AND, OR, NOT 逻辑
- [ ] 运算符重载（|, &, ~）
- [ ] 递归深度保护

### 2.5 Registry 对象注册表

- [ ] `crates/system-v-core/src/registry/mod.rs` — 中央注册表
- [ ] 工具注册
- [ ] 模型注册
- [ ] 数据库注册
- [ ] 向量数据库注册
- [ ] Schema 注册
- [ ] 函数注册
- [ ] Agent/Team 注册
- [ ] 函数重新水化（反序列化支持）

### 2.6 Factory 工厂模式

- [ ] `crates/system-v-core/src/factory/mod.rs` — 工厂基类
- [ ] BaseFactory trait
- [ ] TrustedContext / RequestContext
- [ ] FactoryError / FactoryPermissionError / FactoryValidationError
- [ ] 配置驱动创建

### 2.7 Utils 工具库（50+ 模块）

- [ ] `crates/system-v-core/src/utils/mod.rs` — 工具库入口
- [ ] `crates/system-v-core/src/utils/agent.rs` — Agent 工具函数
- [ ] `crates/system-v-core/src/utils/audio.rs` — 音频处理工具
- [ ] `crates/system-v-core/src/utils/callables.rs` — Callable 辅助函数
- [ ] `crates/system-v-core/src/utils/code_execution.rs` — 代码执行辅助
- [ ] `crates/system-v-core/src/utils/common.rs` — 通用工具函数
- [ ] `crates/system-v-core/src/utils/cryptography.rs` — 加密工具
- [ ] `crates/system-v-core/src/utils/dttm.rs` — 日期时间工具
- [ ] `crates/system-v-core/src/utils/enum.rs` — 枚举工具
- [ ] `crates/system-v-core/src/utils/env.rs` — 环境变量工具
- [ ] `crates/system-v-core/src/utils/events.rs` — 事件工具
- [ ] `crates/system-v-core/src/utils/format_str.rs` — 字符串格式化
- [ ] `crates/system-v-core/src/utils/functions.rs` — 函数工具
- [ ] `crates/system-v-core/src/utils/http.rs` — HTTP 客户端工具
- [ ] `crates/system-v-core/src/utils/json_schema.rs` — JSON Schema 工具
- [ ] `crates/system-v-core/src/utils/log.rs` — 日志工具
- [ ] `crates/system-v-core/src/utils/mcp.rs` — MCP 协议工具
- [ ] `crates/system-v-core/src/utils/media.rs` — 媒体处理工具
- [ ] `crates/system-v-core/src/utils/merge_dict.rs` — 字典合并
- [ ] `crates/system-v-core/src/utils/message.rs` — 消息工具
- [ ] `crates/system-v-core/src/utils/names.rs` — 名称生成
- [ ] `crates/system-v-core/src/utils/openai.rs` — OpenAI 兼容工具
- [ ] `crates/system-v-core/src/utils/os.rs` — 操作系统工具
- [ ] `crates/system-v-core/src/utils/pickle.rs` — 序列化工具
- [ ] `crates/system-v-core/src/utils/pprint.rs` — 美化打印
- [ ] `crates/system-v-core/src/utils/prompts.rs` — 提示词工具
- [ ] `crates/system-v-core/src/utils/reasoning.rs` — 推理工具
- [ ] `crates/system-v-core/src/utils/remote.rs` — 远程调用工具
- [ ] `crates/system-v-core/src/utils/response.rs` — 响应处理工具
- [ ] `crates/system-v-core/src/utils/response_iterator.rs` — 响应迭代器
- [ ] `crates/system-v-core/src/utils/safe_formatter.rs` — 安全格式化
- [ ] `crates/system-v-core/src/utils/serialize.rs` — 序列化工具
- [ ] `crates/system-v-core/src/utils/shell.rs` — Shell 工具
- [ ] `crates/system-v-core/src/utils/string.rs` — 字符串工具
- [ ] `crates/system-v-core/src/utils/team.rs` — Team 工具
- [ ] `crates/system-v-core/src/utils/timer.rs` — 计时器
- [ ] `crates/system-v-core/src/utils/tokens.rs` — Token 计数工具
- [ ] `crates/system-v-core/src/utils/tools.rs` — 工具辅助函数
- [ ] `crates/system-v-core/src/utils/web.rs` — Web 工具
- [ ] `crates/system-v-core/src/utils/yaml_io.rs` — YAML 读写

### 2.8 Utils 模型特定工具

- [ ] `crates/system-v-core/src/utils/models/mod.rs` — 模型工具入口
- [ ] `crates/system-v-core/src/utils/models/ai_foundry.rs` — Azure AI Foundry 工具
- [ ] `crates/system-v-core/src/utils/models/claude.rs` — Claude 特定工具
- [ ] `crates/system-v-core/src/utils/models/cohere.rs` — Cohere 特定工具
- [ ] `crates/system-v-core/src/utils/models/llama.rs` — Llama 特定工具
- [ ] `crates/system-v-core/src/utils/models/mistral.rs` — Mistral 特定工具
- [ ] `crates/system-v-core/src/utils/models/openai_responses.rs` — OpenAI Responses 工具
- [ ] `crates/system-v-core/src/utils/models/schema_utils.rs` — Schema 工具
- [ ] `crates/system-v-core/src/utils/models/watsonx.rs` — WatsonX 特定工具

### 2.9 Utils 打印响应工具

- [ ] `crates/system-v-core/src/utils/print_response/mod.rs` — 打印响应入口
- [ ] `crates/system-v-core/src/utils/print_response/agent.rs` — Agent 响应打印
- [ ] `crates/system-v-core/src/utils/print_response/team.rs` — Team 响应打印
- [ ] `crates/system-v-core/src/utils/print_response/workflow.rs` — Workflow 响应打印

### 2.10 API 客户端 SDK

- [ ] `crates/system-v-client/src/lib.rs` — 新 crate
- [ ] `crates/system-v-client/src/api/mod.rs` — API 客户端入口
- [ ] `crates/system-v-client/src/api/agent.rs` — Agent API 客户端
- [ ] `crates/system-v-client/src/api/team.rs` — Team API 客户端
- [ ] `crates/system-v-client/src/api/workflow.rs` — Workflow API 客户端
- [ ] `crates/system-v-client/src/api/evals.rs` — Evals API 客户端
- [ ] `crates/system-v-client/src/api/os.rs` — AgentOS API 客户端
- [ ] `crates/system-v-client/src/api/routes.rs` — 路由定义
- [ ] `crates/system-v-client/src/api/settings.rs` — 客户端配置

### 2.11 API Schema 定义

- [ ] `crates/system-v-client/src/schemas/mod.rs` — Schema 入口
- [ ] `crates/system-v-client/src/schemas/agent.rs` — Agent Schema
- [ ] `crates/system-v-client/src/schemas/team.rs` — Team Schema
- [ ] `crates/system-v-client/src/schemas/workflows.rs` — Workflow Schema
- [ ] `crates/system-v-client/src/schemas/evals.rs` — Evals Schema
- [ ] `crates/system-v-client/src/schemas/os.rs` — OS Schema
- [ ] `crates/system-v-client/src/schemas/response.rs` — 响应 Schema
- [ ] `crates/system-v-client/src/schemas/utils.rs` — Schema 工具

### 2.12 Cloud 云服务集成

- [ ] `crates/system-v-core/src/cloud/mod.rs` — 云服务入口
- [ ] `crates/system-v-core/src/cloud/aws/mod.rs` — AWS 基类
- [ ] `crates/system-v-core/src/cloud/aws/s3/mod.rs` — S3 客户端
- [ ] `crates/system-v-core/src/cloud/aws/s3/bucket.rs` — Bucket 操作
- [ ] `crates/system-v-core/src/cloud/aws/s3/object.rs` — Object 操作
- [ ] `crates/system-v-core/src/cloud/aws/s3/api_client.rs` — S3 API 客户端

### 2.13 Integrations 第三方集成

- [ ] `crates/system-v-core/src/integrations/mod.rs` — 集成入口
- [ ] `crates/system-v-core/src/integrations/discord/mod.rs` — Discord 深度集成
- [ ] `crates/system-v-core/src/integrations/discord/client.rs` — Discord 客户端

### 2.14 Client 客户端

- [ ] `crates/system-v-client/src/client/mod.rs` — 客户端入口
- [ ] `crates/system-v-client/src/client/os.rs` — AgentOS 客户端
- [ ] `crates/system-v-client/src/client/a2a/mod.rs` — A2A 客户端
- [ ] `crates/system-v-client/src/client/a2a/client.rs` — A2A 协议实现
- [ ] `crates/system-v-client/src/client/a2a/schemas.rs` — A2A Schema
- [ ] `crates/system-v-client/src/client/a2a/utils.rs` — A2A 工具

---

## 验收标准

- [ ] 所有错误类型可正确分类和捕获
- [ ] 指标系统可追踪 token 使用、延迟、成本
- [ ] 过滤器 DSL 支持嵌套逻辑表达式
- [ ] 注册表支持所有对象类型的注册和发现
- [ ] 工厂模式支持配置驱动的对象创建
- [ ] Utils 模块全部通过单元测试
- [ ] API 客户端可连接到 AgentOS 服务器
- [ ] 云服务集成（S3）可正常读写

---

## 依赖

- Phase 1: 基础设施（已完成）

---

## 下一步

进入 Phase 3: Agent 核心，使用本阶段建立的通用类型构建 Agent 结构体和运行循环。
