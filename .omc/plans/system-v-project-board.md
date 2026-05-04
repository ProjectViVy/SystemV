# system-v 全量重写项目看板

> 从 0 到 1 完整重写 agno Python AI agent framework 为 Rust
> agno 实际规模：303,196 行 Python 代码，34 个顶级模块，42 个模型提供商，141 个工具，18 个向量数据库，13 个存储后端
> system-v 当前：3,902 行 Rust 代码，完成度 ~1.3%

---

## Phase 1: 基础设施（已完成）

### 1.1 项目骨架
- [x] Workspace Cargo.toml 配置
- [x] 4 个 crate 划分（core, knowledge, orchestration, persistence）
- [x] rig-core vendor 集成
- [x] 共享依赖配置

### 1.2 核心动态分发层
- [x] CompletionModel trait
- [x] CompletionModelDyn 对象安全 trait
- [x] CompletionModelWrapper 适配器
- [x] to_rig_request / from_rig_response 类型转换
- [x] StreamingExt 流式扩展 trait
- [x] StreamEvent 枚举

### 1.3 错误类型
- [x] CompletionError 枚举
- [x] ErrorClass 分类
- [x] classify() 方法

### 1.4 基础工具系统
- [x] Tool trait（类型安全）
- [x] ToolDyn trait（对象安全）
- [x] ToolSet 注册表
- [x] SyncTool 便利包装器

### 1.5 基础模块
- [x] Guardrails（ContentFilter, LengthLimit）
- [x] Hooks（Hook trait, HookSystem）
- [x] Reasoning（ReasoningChain, ChainOfThoughtPrompt）
- [x] Compression（RecentMessages, SummarizeOlder）
- [x] Eval（TestCase, BenchmarkSuite）
- [x] Tracing（Span, Trace, TraceCollector）
- [x] VectorDB（InMemoryVectorDB）
- [x] Knowledge（Document, Chunker, Loader）
- [x] Memory（InMemory）
- [x] Session（InMemory）
- [x] Team（消息传递）
- [x] Workflow（拓扑排序）

---

## Phase 2: 通用类型与基础设施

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

### 2.7 Utils 工具库（50+ 模块）【新增】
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

### 2.8 Utils 模型特定工具【新增】
- [ ] `crates/system-v-core/src/utils/models/mod.rs` — 模型工具入口
- [ ] `crates/system-v-core/src/utils/models/ai_foundry.rs` — Azure AI Foundry 工具
- [ ] `crates/system-v-core/src/utils/models/claude.rs` — Claude 特定工具
- [ ] `crates/system-v-core/src/utils/models/cohere.rs` — Cohere 特定工具
- [ ] `crates/system-v-core/src/utils/models/llama.rs` — Llama 特定工具
- [ ] `crates/system-v-core/src/utils/models/mistral.rs` — Mistral 特定工具
- [ ] `crates/system-v-core/src/utils/models/openai_responses.rs` — OpenAI Responses 工具
- [ ] `crates/system-v-core/src/utils/models/schema_utils.rs` — Schema 工具
- [ ] `crates/system-v-core/src/utils/models/watsonx.rs` — WatsonX 特定工具

### 2.9 Utils 打印响应工具【新增】
- [ ] `crates/system-v-core/src/utils/print_response/mod.rs` — 打印响应入口
- [ ] `crates/system-v-core/src/utils/print_response/agent.rs` — Agent 响应打印
- [ ] `crates/system-v-core/src/utils/print_response/team.rs` — Team 响应打印
- [ ] `crates/system-v-core/src/utils/print_response/workflow.rs` — Workflow 响应打印

### 2.10 API 客户端 SDK【新增】
- [ ] `crates/system-v-client/src/lib.rs` — 新 crate
- [ ] `crates/system-v-client/src/api/mod.rs` — API 客户端入口
- [ ] `crates/system-v-client/src/api/agent.rs` — Agent API 客户端
- [ ] `crates/system-v-client/src/api/team.rs` — Team API 客户端
- [ ] `crates/system-v-client/src/api/workflow.rs` — Workflow API 客户端
- [ ] `crates/system-v-client/src/api/evals.rs` — Evals API 客户端
- [ ] `crates/system-v-client/src/api/os.rs` — AgentOS API 客户端
- [ ] `crates/system-v-client/src/api/routes.rs` — 路由定义
- [ ] `crates/system-v-client/src/api/settings.rs` — 客户端配置

### 2.11 API Schema 定义【新增】
- [ ] `crates/system-v-client/src/schemas/mod.rs` — Schema 入口
- [ ] `crates/system-v-client/src/schemas/agent.rs` — Agent Schema
- [ ] `crates/system-v-client/src/schemas/team.rs` — Team Schema
- [ ] `crates/system-v-client/src/schemas/workflows.rs` — Workflow Schema
- [ ] `crates/system-v-client/src/schemas/evals.rs` — Evals Schema
- [ ] `crates/system-v-client/src/schemas/os.rs` — OS Schema
- [ ] `crates/system-v-client/src/schemas/response.rs` — 响应 Schema
- [ ] `crates/system-v-client/src/schemas/utils.rs` — Schema 工具

### 2.12 Cloud 云服务集成【新增】
- [ ] `crates/system-v-core/src/cloud/mod.rs` — 云服务入口
- [ ] `crates/system-v-core/src/cloud/aws/mod.rs` — AWS 基类
- [ ] `crates/system-v-core/src/cloud/aws/s3/mod.rs` — S3 客户端
- [ ] `crates/system-v-core/src/cloud/aws/s3/bucket.rs` — Bucket 操作
- [ ] `crates/system-v-core/src/cloud/aws/s3/object.rs` — Object 操作
- [ ] `crates/system-v-core/src/cloud/aws/s3/api_client.rs` — S3 API 客户端

### 2.13 Integrations 第三方集成【新增】
- [ ] `crates/system-v-core/src/integrations/mod.rs` — 集成入口
- [ ] `crates/system-v-core/src/integrations/discord/mod.rs` — Discord 深度集成
- [ ] `crates/system-v-core/src/integrations/discord/client.rs` — Discord 客户端

### 2.14 Client 客户端【新增】
- [ ] `crates/system-v-client/src/client/mod.rs` — 客户端入口
- [ ] `crates/system-v-client/src/client/os.rs` — AgentOS 客户端
- [ ] `crates/system-v-client/src/client/a2a/mod.rs` — A2A 客户端
- [ ] `crates/system-v-client/src/client/a2a/client.rs` — A2A 协议实现
- [ ] `crates/system-v-client/src/client/a2a/schemas.rs` — A2A Schema
- [ ] `crates/system-v-client/src/client/a2a/utils.rs` — A2A 工具

---

## Phase 3: 模型提供商基础设施

### 3.1 模型基类重构
- [ ] `crates/system-v-models/src/lib.rs` — 新 crate
- [ ] `crates/system-v-models/src/base.rs` — Model trait 重构
- [ ] response() / aresponse() 方法
- [ ] response_stream() / aresponse_stream() 方法
- [ ] supports_native_structured_outputs 支持
- [ ] cache_response 支持
- [ ] retry_with_guidance 支持
- [ ] Message 类型重构（role, content, tool_calls, images, audio, video, files, reasoning_content, citations, metrics）

### 3.2 Message 与 Response 类型
- [ ] `crates/system-v-models/src/message.rs` — 完整 Message 类型
- [ ] MessageReferences, Citations, UrlCitation, DocumentCitation
- [ ] `crates/system-v-models/src/response.rs` — ModelResponse
- [ ] ToolExecution（含 HITL 字段）
- [ ] ModelResponseEvent 枚举

### 3.3 FallbackConfig 重构
- [ ] `crates/system-v-models/src/fallback.rs` — 增强 FallbackConfig
- [ ] on_error 路由
- [ ] on_rate_limit 路由
- [ ] on_context_overflow 路由
- [ ] call_model_with_fallback() / acall_model_with_fallback()
- [ ] call_model_stream_with_fallback() / acall_model_stream_with_fallback()

### 3.4 模型默认配置
- [ ] `crates/system-v-models/src/defaults.rs` — 默认模型配置
- [ ] 每个提供商的默认模型 ID
- [ ] 每个提供商的默认参数

### 3.5 模型指标
- [ ] `crates/system-v-models/src/metrics.rs` — 模型级指标
- [ ] Token 使用追踪
- [ ] 延迟追踪
- [ ] 成本计算

### 3.6 模型工具函数
- [ ] `crates/system-v-models/src/utils.rs` — 模型工具
- [ ] 消息转换
- [ ] 响应解析
- [ ] 流式处理

---

## Phase 4: 模型提供商 — OpenAI 生态

### 4.1 OpenAI Chat
- [ ] `crates/system-v-models/src/openai/mod.rs`
- [ ] `crates/system-v-models/src/openai/chat.rs` — Chat Completions API
- [ ] GPT-4o, GPT-4o-mini, GPT-4-turbo 支持
- [ ] Streaming 支持
- [ ] Function calling 支持
- [ ] Vision 支持
- [ ] Structured outputs 支持
- [ ] JSON mode 支持

### 4.2 OpenAI Responses
- [ ] `crates/system-v-models/src/openai/responses.rs` — Responses API
- [ ] 新一代 API 支持
- [ ] Streaming 支持
- [ ] Tool use 支持

### 4.3 OpenAI Like
- [ ] `crates/system-v-models/src/openai/like.rs` — OpenAI 兼容接口
- [ ] 通用 OpenAI 兼容提供商支持
- [ ] 自定义 base_url
- [ ] 自定义 headers

---

## Phase 5: 模型提供商 — Anthropic

### 5.1 Anthropic Claude
- [ ] `crates/system-v-models/src/anthropic/mod.rs`
- [ ] `crates/system-v-models/src/anthropic/claude.rs` — Claude 实现
- [ ] Claude 4 Opus, Claude 4 Sonnet, Claude 3.5 Haiku 支持
- [ ] Messages API
- [ ] Streaming 支持
- [ ] Tool use 支持
- [ ] Vision 支持
- [ ] Extended thinking 支持
- [ ] PDF 支持

---

## Phase 6: 模型提供商 — Google 生态

### 6.1 Google Gemini
- [ ] `crates/system-v-models/src/google/mod.rs`
- [ ] `crates/system-v-models/src/google/gemini.rs` — Gemini 实现
- [ ] Gemini 2.5 Pro, Gemini 2.5 Flash 支持
- [ ] GenerateContent API
- [ ] Streaming 支持
- [ ] Function calling 支持
- [ ] Vision/Video/Audio 支持
- [ ] Grounding 支持

### 6.2 Google 工具函数
- [ ] `crates/system-v-models/src/google/utils.rs` — Google 特定工具
- [ ] 消息格式转换
- [ ] 媒体处理

### 6.3 Vertex AI
- [ ] `crates/system-v-models/src/vertexai/mod.rs`
- [ ] VertexAiClaude 实现
- [ ] VertexAiGemini 实现
- [ ] GCP 认证
- [ ] 项目/区域配置

---

## Phase 7: 模型提供商 — 云平台

### 7.1 AWS Bedrock
- [ ] `crates/system-v-models/src/aws/mod.rs`
- [ ] `crates/system-v-models/src/aws/bedrock.rs` — Bedrock 实现
- [ ] `crates/system-v-models/src/aws/claude.rs` — Bedrock Claude
- [ ] AWS 认证（IAM, STS）
- [ ] 多模型支持
- [ ] Streaming 支持

### 7.2 Azure OpenAI
- [ ] `crates/system-v-models/src/azure/mod.rs`
- [ ] `crates/system-v-models/src/azure/openai_chat.rs` — Azure OpenAI Chat
- [ ] `crates/system-v-models/src/azure/claude.rs` — Azure Claude
- [ ] `crates/system-v-models/src/azure/ai_foundry.rs` — AI Foundry
- [ ] Azure AD 认证
- [ ] Deployment 配置

---

## Phase 8: 模型提供商 — 高性能推理

### 8.1 Groq
- [ ] `crates/system-v-models/src/groq/mod.rs`
- [ ] Groq 实现
- [ ] 低延迟推理支持
- [ ] Streaming 支持

### 8.2 Cerebras
- [ ] `crates/system-v-models/src/cerebras/mod.rs`
- [ ] `crates/system-v-models/src/cerebras/cerebras.rs` — Cerebras 实现
- [ ] `crates/system-v-models/src/cerebras/cerebras_openai.rs` — OpenAI 兼容
- [ ] 超快推理支持

### 8.3 SambaNova
- [ ] `crates/system-v-models/src/sambanova/mod.rs`
- [ ] SambaNova 实现
- [ ] 高速推理支持

### 8.4 DeepInfra
- [ ] `crates/system-v-models/src/deepinfra/mod.rs`
- [ ] DeepInfra 实现

### 8.5 Fireworks
- [ ] `crates/system-v-models/src/fireworks/mod.rs`
- [ ] Fireworks 实现
- [ ] 快速推理支持

---

## Phase 9: 模型提供商 — 开源与本地

### 9.1 Ollama
- [ ] `crates/system-v-models/src/ollama/mod.rs`
- [ ] `crates/system-v-models/src/ollama/chat.rs` — Chat 实现
- [ ] `crates/system-v-models/src/ollama/responses.rs` — Responses 实现
- [ ] 本地模型支持
- [ ] 模型管理（pull, list）

### 9.2 vLLM
- [ ] `crates/system-v-models/src/vllm/mod.rs`
- [ ] vLLM 实现
- [ ] OpenAI 兼容接口

### 9.3 Llama.cpp
- [ ] `crates/system-v-models/src/llama_cpp/mod.rs`
- [ ] LlamaCpp 实现
- [ ] 本地推理

### 9.4 LMStudio
- [ ] `crates/system-v-models/src/lmstudio/mod.rs`
- [ ] LMStudio 实现

### 9.5 HuggingFace
- [ ] `crates/system-v-models/src/huggingface/mod.rs`
- [ ] HuggingFace 实现
- [ ] Inference API

### 9.6 Meta Llama
- [ ] `crates/system-v-models/src/meta/mod.rs`
- [ ] `crates/system-v-models/src/meta/llama.rs` — Llama 实现
- [ ] `crates/system-v-models/src/meta/llama_openai.rs` — OpenAI 兼容

---

## Phase 10: 模型提供商 — 中间件与路由

### 10.1 LiteLLM
- [ ] `crates/system-v-models/src/litellm/mod.rs`
- [ ] `crates/system-v-models/src/litellm/litellm.rs` — LiteLLM 实现
- [ ] `crates/system-v-models/src/litellm/litellm_openai.rs` — OpenAI 兼容
- [ ] 100+ 提供商路由

### 10.2 OpenRouter
- [ ] `crates/system-v-models/src/openrouter/mod.rs`
- [ ] `crates/system-v-models/src/openrouter/openrouter.rs` — OpenRouter 实现
- [ ] `crates/system-v-models/src/openrouter/responses.rs` — Responses API
- [ ] 多提供商路由

### 10.3 Portkey
- [ ] `crates/system-v-models/src/portkey/mod.rs`
- [ ] Portkey 实现
- [ ] AI 网关路由

### 10.4 LangDB
- [ ] `crates/system-v-models/src/langdb/mod.rs`
- [ ] LangDB 实现

### 10.5 Requesty
- [ ] `crates/system-v-models/src/requesty/mod.rs`
- [ ] Requesty 实现

---

## Phase 11: 模型提供商 — 专业提供商

### 11.1 Mistral
- [ ] `crates/system-v-models/src/mistral/mod.rs`
- [ ] Mistral 实现
- [ ] Function calling
- [ ] Streaming

### 11.2 Cohere
- [ ] `crates/system-v-models/src/cohere/mod.rs`
- [ ] `crates/system-v-models/src/cohere/chat.rs` — CohereChat 实现
- [ ] RAG 支持
- [ ] Tool use

### 11.3 DeepSeek
- [ ] `crates/system-v-models/src/deepseek/mod.rs`
- [ ] DeepSeek 实现
- [ ] 推理模型支持

### 11.4 Together
- [ ] `crates/system-v-models/src/together/mod.rs`
- [ ] Together 实现

### 11.5 Perplexity
- [ ] `crates/system-v-models/src/perplexity/mod.rs`
- [ ] Perplexity 实现
- [ ] 搜索增强

### 11.6 NVIDIA
- [ ] `crates/system-v-models/src/nvidia/mod.rs`
- [ ] Nvidia 实现

### 11.7 IBM WatsonX
- [ ] `crates/system-v-models/src/ibm/mod.rs`
- [ ] WatsonX 实现

---

## Phase 12: 模型提供商 — 亚洲提供商

### 12.1 DashScope
- [ ] `crates/system-v-models/src/dashscope/mod.rs`
- [ ] DashScope 实现（阿里云）

### 12.2 Moonshot
- [ ] `crates/system-v-models/src/moonshot/mod.rs`
- [ ] Moonshot 实现（月之暗面）

### 12.3 InternLM
- [ ] `crates/system-v-models/src/internlm/mod.rs`
- [ ] InternLM 实现（书生）

### 12.4 SiliconFlow
- [ ] `crates/system-v-models/src/siliconflow/mod.rs`
- [ ] SiliconFlow 实现

### 12.5 Nebius
- [ ] `crates/system-v-models/src/nebius/mod.rs`
- [ ] Nebius 实现

---

## Phase 13: 模型提供商 — 其他提供商

### 13.1 xAI
- [ ] `crates/system-v-models/src/xai/mod.rs`
- [ ] Grok 实现

### 13.2 AIMLAPI
- [ ] `crates/system-v-models/src/aimlapi/mod.rs`
- [ ] AIMLAPI 实现

### 13.3 CometAPI
- [ ] `crates/system-v-models/src/cometapi/mod.rs`
- [ ] CometAPI 实现

### 13.4 N1N
- [ ] `crates/system-v-models/src/n1n/mod.rs`
- [ ] N1N 实现

### 13.5 NeoSantara
- [ ] `crates/system-v-models/src/neosantara/mod.rs`
- [ ] NeoSantara 实现

### 13.6 Nexus
- [ ] `crates/system-v-models/src/nexus/mod.rs`
- [ ] Nexus 实现

### 13.7 Vercel
- [ ] `crates/system-v-models/src/vercel/mod.rs`
- [ ] Vercel v0 实现

---

## Phase 14: Agent 核心 — 结构体与配置

### 14.1 Agent 数据结构
- [ ] `crates/system-v-core/src/agent/mod.rs` — Agent 核心
- [ ] Agent 数据结构（~95 配置字段）
- [ ] 模型配置（model, fallback_models, fallback_config）
- [ ] 身份配置（name, id, user_id）
- [ ] 会话配置（session_id, session_state, add_session_state_to_context, enable_agentic_state, overwrite_db_session_state, cache_session）
- [ ] 会话搜索（search_past_sessions, num_past_sessions_to_search, num_past_session_runs_in_search）
- [ ] 会话摘要（enable_session_summaries, add_session_summary_to_context, session_summary_manager）
- [ ] 依赖配置（dependencies, add_dependencies_to_context）
- [ ] 记忆配置（memory_manager, enable_agentic_memory, update_memory_on_run, enable_user_memories, add_memories_to_context）
- [ ] 数据库配置（db）
- [ ] 历史配置（add_history_to_context, num_history_runs, num_history_messages, max_tool_calls_from_history）
- [ ] 知识配置（knowledge, knowledge_filters, enable_agentic_knowledge_filters, add_knowledge_to_context, knowledge_retriever, references_format）
- [ ] 技能配置（skills）
- [ ] 工具配置（tools, tool_call_limit, tool_choice, tool_hooks）
- [ ] Hook 配置（pre_hooks, post_hooks, _run_hooks_in_background）
- [ ] 推理配置（reasoning, reasoning_model, reasoning_agent, reasoning_min_steps, reasoning_max_steps）
- [ ] 默认工具配置（read_chat_history, search_knowledge, add_search_knowledge_instructions, update_knowledge, read_tool_call_history, send_media_to_model, store_media, store_tool_messages, store_history_messages）
- [ ] 系统消息配置（system_message, system_message_role, introduction, build_context, description, instructions, use_instruction_tags, expected_output）
- [ ] 上下文构建（additional_context, markdown, add_name_to_context, add_datetime_to_context, add_location_to_context, datetime_format, timezone_identifier, resolve_in_context）
- [ ] 学习配置（learning, add_learnings_to_context）
- [ ] 用户消息配置（additional_input, user_message_role, build_user_context）
- [ ] 重试配置（retries, delay_between_retries, exponential_backoff）
- [ ] 响应配置（input_schema, output_schema, parser_model, parser_model_prompt, output_model, output_model_prompt, parse_response, structured_outputs, use_json_mode, save_response_to_file）
- [ ] 跟进配置（followups, num_followups, followup_model）
- [ ] Streaming 配置（stream, stream_events, store_events, events_to_skip）
- [ ] Team/Workflow 配置（role, team_id, workflow_id）
- [ ] 元数据（metadata）
- [ ] 文化配置（culture_manager, enable_agentic_culture, update_cultural_knowledge, add_culture_to_context）
- [ ] 压缩配置（compress_tool_results, compression_manager）
- [ ] 调试配置（debug_mode, debug_level, telemetry）
- [ ] 缓存配置（cache_callables, callable_tools_cache_key, callable_knowledge_cache_key）

---

## Phase 15: Agent 核心 — 运行循环

### 15.1 Agent 运行编排
- [ ] `crates/system-v-core/src/agent/run.rs` — 运行编排
- [ ] run() / arun() 方法
- [ ] print_response() / aprint_response() 方法
- [ ] 流式响应处理
- [ ] 工具调用循环（最大调用次数限制）
- [ ] 重试逻辑（指数退避）
- [ ] 取消支持

### 15.2 Agent 消息构建
- [ ] `crates/system-v-core/src/agent/messages.rs` — 消息构建
- [ ] 系统消息构建（description + instructions + expected_output + additional_context + context）
- [ ] 用户消息构建（dependencies + session_state + knowledge context）
- [ ] 历史消息注入
- [ ] 会话摘要注入
- [ ] 记忆上下文注入
- [ ] 学习上下文注入
- [ ] 文化上下文注入
- [ ] 压缩上下文注入

### 15.3 Agent 工具管理
- [ ] `crates/system-v-core/src/agent/tools.rs` — 工具准备
- [ ] 工具解析（Toolkit/Callable/Function/Dict）
- [ ] 工具 schema 生成
- [ ] 工具调用执行
- [ ] 工具结果处理
- [ ] 工具缓存
- [ ] 工具确认（HITL）

### 15.4 Agent Hook 执行
- [ ] `crates/system-v-core/src/agent/hooks.rs` — Hook 执行
- [ ] execute_pre_hooks()
- [ ] execute_post_hooks()
- [ ] Guardrail 作为 Hook 执行
- [ ] Eval 作为 Hook 执行
- [ ] 后台 Hook 执行

### 15.5 Agent Session 管理
- [ ] `crates/system-v-core/src/agent/session.rs` — 会话加载
- [ ] 会话创建/加载
- [ ] 会话缓存
- [ ] 会话摘要管理

### 15.6 Agent 存储
- [ ] `crates/system-v-core/src/agent/storage.rs` — 持久化
- [ ] 会话保存
- [ ] Run 输出保存
- [ ] 历史管理

### 15.7 Agent 响应处理
- [ ] `crates/system-v-core/src/agent/response.rs` — 响应构建
- [ ] 结构化输出解析
- [ ] 输出 schema 验证
- [ ] Parser model 调用
- [ ] Output model 调用
- [ ] 保存响应到文件

### 15.8 Agent Protocol
- [ ] `crates/system-v-core/src/agent/protocol.rs` — Agent 协议
- [ ] AgentProtocol trait（id, name, arun）
- [ ] 运行时可检查协议

### 15.9 Agent CLI
- [ ] `crates/system-v-core/src/agent/cli.rs` — CLI 接口
- [ ] 交互式对话
- [ ] 多行输入
- [ ] 命令处理

### 15.10 Agent 默认工具
- [ ] `crates/system-v-core/src/agent/default_tools.rs` — 内置工具
- [ ] read_chat_history 工具
- [ ] search_knowledge 工具
- [ ] update_knowledge 工具
- [ ] read_tool_call_history 工具

### 15.11 Agent Factory
- [ ] `crates/system-v-core/src/agent/factory.rs` — AgentFactory
- [ ] 配置驱动创建
- [ ] Schema 验证

### 15.12 Agent 遥测
- [ ] `crates/system-v-core/src/agent/telemetry.rs` — 遥测
- [ ] 使用统计
- [ ] 错误报告

---

## Phase 16: 工具系统基础设施

### 16.1 Function 重构
- [ ] `crates/system-v-tools/src/lib.rs` — 新 crate
- [ ] `crates/system-v-tools/src/function.rs` — Function 重构
- [ ] FunctionCall 数据类
- [ ] UserInputField / UserFeedbackOption / UserFeedbackQuestion
- [ ] FunctionExecutionResult

### 16.2 Toolkit 重构
- [ ] `crates/system-v-tools/src/toolkit.rs` — Toolkit 重构
- [ ] include/exclude 过滤
- [ ] requires_confirmation_tools
- [ ] external_execution_required_tools
- [ ] stop_after_tool_call_tools
- [ ] cache_results / cache_ttl
- [ ] async_tools 支持

### 16.3 @tool 装饰器宏
- [ ] `crates/system-v-tools/src/decorator.rs` — @tool 宏
- [ ] name, description, strict, instructions
- [ ] requires_confirmation, requires_user_input, external_execution
- [ ] pre_hook, post_hook, tool_hooks
- [ ] cache_results

### 16.4 Tool Registry
- [ ] `crates/system-v-tools/src/tool_registry.rs` — 工具注册表
- [ ] 工具发现
- [ ] 工具版本管理

---

## Phase 17: 工具 — Web 搜索（25 个）

### 17.1 搜索引擎工具
- [ ] `crates/system-v-tools/src/web/websearch.rs` — WebSearch（通用）
- [ ] `crates/system-v-tools/src/web/bravesearch.rs` — BraveSearch
- [ ] `crates/system-v-tools/src/web/duckduckgo.rs` — DuckDuckGo
- [ ] `crates/system-v-tools/src/web/tavily.rs` — Tavily
- [ ] `crates/system-v-tools/src/web/exa.rs` — Exa
- [ ] `crates/system-v-tools/src/web/serper.rs` — Serper
- [ ] `crates/system-v-tools/src/web/serpapi.rs` — SerpAPI
- [ ] `crates/system-v-tools/src/web/searxng.rs` — SearXNG
- [ ] `crates/system-v-tools/src/web/perplexity.rs` — Perplexity
- [ ] `crates/system-v-tools/src/web/baidusearch.rs` — BaiduSearch
- [ ] `crates/system-v-tools/src/web/linkup.rs` — Linkup
- [ ] `crates/system-v-tools/src/web/valyu.rs` — Valyu

### 17.2 Web 内容工具
- [ ] `crates/system-v-tools/src/web/jina.rs` — Jina
- [ ] `crates/system-v-tools/src/web/llms_txt.rs` — LLMs.txt
- [ ] `crates/system-v-tools/src/web/website.rs` — Website
- [ ] `crates/system-v-tools/src/web/webtools.rs` — WebTools
- [ ] `crates/system-v-tools/src/web/openweather.rs` — OpenWeather

### 17.3 爬虫工具
- [ ] `crates/system-v-tools/src/crawl/firecrawl.rs` — Firecrawl
- [ ] `crates/system-v-tools/src/crawl/crawl4ai.rs` — Crawl4AI
- [ ] `crates/system-v-tools/src/crawl/spider.rs` — Spider
- [ ] `crates/system-v-tools/src/crawl/brightdata.rs` — BrightData
- [ ] `crates/system-v-tools/src/crawl/oxylabs.rs` — Oxylabs
- [ ] `crates/system-v-tools/src/crawl/newspaper.rs` — Newspaper
- [ ] `crates/system-v-tools/src/crawl/newspaper4k.rs` — Newspaper4k
- [ ] `crates/system-v-tools/src/crawl/trafilatura.rs` — Trafilatura

---

## Phase 18: 工具 — 代码执行与文件（16 个）

### 18.1 代码执行工具
- [ ] `crates/system-v-tools/src/code/python.rs` — Python 执行
- [ ] `crates/system-v-tools/src/code/shell.rs` — Shell 执行
- [ ] `crates/system-v-tools/src/code/coding.rs` — 代码生成
- [ ] `crates/system-v-tools/src/code/docker.rs` — Docker 执行
- [ ] `crates/system-v-tools/src/code/daytona.rs` — Daytona 沙箱
- [ ] `crates/system-v-tools/src/code/e2b.rs` — E2B 沙箱
- [ ] `crates/system-v-tools/src/code/workspace.rs` — Workspace

### 18.2 文件工具
- [ ] `crates/system-v-tools/src/file/file.rs` — 文件操作
- [ ] `crates/system-v-tools/src/file/local_file_system.rs` — 本地文件系统
- [ ] `crates/system-v-tools/src/file/csv_toolkit.rs` — CSV 工具
- [ ] `crates/system-v-tools/src/file/file_generation.rs` — 文件生成
- [ ] `crates/system-v-tools/src/file/pandas.rs` — Pandas
- [ ] `crates/system-v-tools/src/file/duckdb.rs` — DuckDB

### 18.3 浏览器工具
- [ ] `crates/system-v-tools/src/browser/webbrowser.rs` — 浏览器
- [ ] `crates/system-v-tools/src/browser/browserbase.rs` — Browserbase
- [ ] `crates/system-v-tools/src/browser/scrapegraph.rs` — ScrapeGraph
- [ ] `crates/system-v-tools/src/browser/agentql.rs` — AgentQL

---

## Phase 19: 工具 — 通信（10 个）

### 19.1 消息平台
- [ ] `crates/system-v-tools/src/comms/slack.rs` — Slack
- [ ] `crates/system-v-tools/src/comms/discord.rs` — Discord
- [ ] `crates/system-v-tools/src/comms/telegram.rs` — Telegram
- [ ] `crates/system-v-tools/src/comms/whatsapp.rs` — WhatsApp
- [ ] `crates/system-v-tools/src/comms/webex.rs` — Webex
- [ ] `crates/system-v-tools/src/comms/x.rs` — X (Twitter)

### 19.2 邮件工具
- [ ] `crates/system-v-tools/src/comms/email.rs` — Email
- [ ] `crates/system-v-tools/src/comms/gmail.rs` — Gmail
- [ ] `crates/system-v-tools/src/comms/aws_ses.rs` — AWS SES
- [ ] `crates/system-v-tools/src/comms/resend.rs` — Resend
- [ ] `crates/system-v-tools/src/comms/twilio.rs` — Twilio

---

## Phase 20: 工具 — 项目管理（9 个）

### 20.1 项目管理工具
- [ ] `crates/system-v-tools/src/project/notion.rs` — Notion
- [ ] `crates/system-v-tools/src/project/linear.rs` — Linear
- [ ] `crates/system-v-tools/src/project/jira.rs` — Jira
- [ ] `crates/system-v-tools/src/project/clickup.rs` — ClickUp
- [ ] `crates/system-v-tools/src/project/trello.rs` — Trello
- [ ] `crates/system-v-tools/src/project/todoist.rs` — Todoist
- [ ] `crates/system-v-tools/src/project/confluence.rs` — Confluence
- [ ] `crates/system-v-tools/src/project/calcom.rs` — Cal.com
- [ ] `crates/system-v-tools/src/project/zendesk.rs` — Zendesk

---

## Phase 21: 工具 — Google 套件（8 个）

### 21.1 Google 工具
- [ ] `crates/system-v-tools/src/google/auth.rs` — Google 认证
- [ ] `crates/system-v-tools/src/google/calendar.rs` — Google Calendar
- [ ] `crates/system-v-tools/src/google/drive.rs` — Google Drive
- [ ] `crates/system-v-tools/src/google/sheets.rs` — Google Sheets
- [ ] `crates/system-v-tools/src/google/slides.rs` — Google Slides
- [ ] `crates/system-v-tools/src/google/maps.rs` — Google Maps
- [ ] `crates/system-v-tools/src/google/bigquery.rs` — Google BigQuery
- [ ] `crates/system-v-tools/src/google/gmail.rs` — Gmail

---

## Phase 22: 工具 — GitHub/Git 与 DevOps（8 个）

### 22.1 Git 平台
- [ ] `crates/system-v-tools/src/git/github.rs` — GitHub
- [ ] `crates/system-v-tools/src/git/gitlab.rs` — GitLab
- [ ] `crates/system-v-tools/src/git/bitbucket.rs` — Bitbucket

### 22.2 DevOps 工具
- [ ] `crates/system-v-tools/src/devops/docker.rs` — Docker
- [ ] `crates/system-v-tools/src/devops/aws_lambda.rs` — AWS Lambda
- [ ] `crates/system-v-tools/src/devops/daytona.rs` — Daytona
- [ ] `crates/system-v-tools/src/devops/e2b.rs` — E2B
- [ ] `crates/system-v-tools/src/devops/airflow.rs` — Airflow

---

## Phase 23: 工具 — 数据库（6 个）

### 23.1 数据库工具
- [ ] `crates/system-v-tools/src/db/sql.rs` — SQL 查询
- [ ] `crates/system-v-tools/src/db/postgres.rs` — PostgreSQL
- [ ] `crates/system-v-tools/src/db/redshift.rs` — Redshift
- [ ] `crates/system-v-tools/src/db/neo4j.rs` — Neo4j
- [ ] `crates/system-v-tools/src/db/bigquery.rs` — BigQuery
- [ ] `crates/system-v-tools/src/db/duckdb.rs` — DuckDB

---

## Phase 24: 工具 — 媒体与创意（16 个）

### 24.1 图像工具
- [ ] `crates/system-v-tools/src/media/dalle.rs` — DALL-E
- [ ] `crates/system-v-tools/src/media/fal.rs` — Fal
- [ ] `crates/system-v-tools/src/media/replicate.rs` — Replicate
- [ ] `crates/system-v-tools/src/media/unsplash.rs` — Unsplash
- [ ] `crates/system-v-tools/src/media/giphy.rs` — Giphy
- [ ] `crates/system-v-tools/src/media/lumalab.rs` — LumaLab
- [ ] `crates/system-v-tools/src/media/models_labs.rs` — ModelsLabs

### 24.2 音频工具
- [ ] `crates/system-v-tools/src/media/eleven_labs.rs` — ElevenLabs
- [ ] `crates/system-v-tools/src/media/cartesia.rs` — Cartesia
- [ ] `crates/system-v-tools/src/media/desi_vocal.rs` — DesiVocal
- [ ] `crates/system-v-tools/src/media/mlx_transcribe.rs` — MLX Transcribe

### 24.3 视频工具
- [ ] `crates/system-v-tools/src/media/moviepy_video.rs` — MoviePy Video

### 24.4 计算机视觉
- [ ] `crates/system-v-tools/src/media/opencv.rs` — OpenCV
- [ ] `crates/system-v-tools/src/media/yolov8.rs` — YOLOv8

### 24.5 可视化
- [ ] `crates/system-v-tools/src/media/visualization.rs` — 可视化
- [ ] `crates/system-v-tools/src/media/nano_banana.rs` — NanoBanana

---

## Phase 25: 工具 — 金融与社交（10 个）

### 25.1 金融工具
- [ ] `crates/system-v-tools/src/finance/yfinance.rs` — Yahoo Finance
- [ ] `crates/system-v-tools/src/finance/financial_datasets.rs` — Financial Datasets
- [ ] `crates/system-v-tools/src/finance/openbb.rs` — OpenBB
- [ ] `crates/system-v-tools/src/finance/evm.rs` — EVM

### 25.2 社交平台
- [ ] `crates/system-v-tools/src/social/reddit.rs` — Reddit
- [ ] `crates/system-v-tools/src/social/youtube.rs` — YouTube
- [ ] `crates/system-v-tools/src/social/spotify.rs` — Spotify
- [ ] `crates/system-v-tools/src/social/hackernews.rs` — HackerNews
- [ ] `crates/system-v-tools/src/social/brandfetch.rs` — Brandfetch
- [ ] `crates/system-v-tools/src/social/shopify.rs` — Shopify

---

## Phase 26: 工具 — MCP 与知识（8 个）

### 26.1 MCP 工具
- [ ] `crates/system-v-tools/src/mcp/mcp.rs` — MCP 单服务器
- [ ] `crates/system-v-tools/src/mcp/multi_mcp.rs` — MCP 多服务器
- [ ] `crates/system-v-tools/src/mcp/mcp_toolbox.rs` — MCP 工具箱
- [ ] `crates/system-v-tools/src/mcp/params.rs` — MCP 参数

### 26.2 知识与记忆工具
- [ ] `crates/system-v-tools/src/knowledge/knowledge.rs` — RAG 搜索
- [ ] `crates/system-v-tools/src/knowledge/memory.rs` — 记忆管理
- [ ] `crates/system-v-tools/src/knowledge/mem0.rs` — Mem0
- [ ] `crates/system-v-tools/src/knowledge/zep.rs` — Zep

---

## Phase 27: 工具 — 其他（15 个）

### 27.1 调度工具
- [ ] `crates/system-v-tools/src/other/scheduler.rs` — Cron 调度
- [ ] `crates/system-v-tools/src/other/sleep.rs` — Sleep

### 27.2 科学工具
- [ ] `crates/system-v-tools/src/other/wikipedia.rs` — Wikipedia
- [ ] `crates/system-v-tools/src/other/arxiv.rs` — Arxiv
- [ ] `crates/system-v-tools/src/other/pubmed.rs` — PubMed

### 27.3 通用工具
- [ ] `crates/system-v-tools/src/other/calculator.rs` — 计算器
- [ ] `crates/system-v-tools/src/other/api.rs` — API 调用
- [ ] `crates/system-v-tools/src/other/reasoning.rs` — 推理工具
- [ ] `crates/system-v-tools/src/other/workflow.rs` — Workflow 工具

### 27.4 用户交互工具
- [ ] `crates/system-v-tools/src/other/user_control_flow.rs` — 用户控制流
- [ ] `crates/system-v-tools/src/other/user_feedback.rs` — 用户反馈

### 27.5 销售与 CRM
- [ ] `crates/system-v-tools/src/other/salesforce.rs` — Salesforce

### 27.6 模型工具
- [ ] `crates/system-v-tools/src/models/azure_openai.rs` — Azure OpenAI 工具
- [ ] `crates/system-v-tools/src/models/gemini.rs` — Gemini 工具
- [ ] `crates/system-v-tools/src/models/groq.rs` — Groq 工具
- [ ] `crates/system-v-tools/src/models/morph.rs` — Morph 工具
- [ ] `crates/system-v-tools/src/models/nebius.rs` — Nebius 工具

### 27.7 Streamlit 工具
- [ ] `crates/system-v-tools/src/streamlit/components.rs` — Streamlit 组件

---

## Phase 28: 知识系统 — Embedder（19 个）

### 28.1 Embedder 基类
- [ ] `crates/system-v-knowledge/src/embedder/mod.rs` — Embedder trait
- [ ] `crates/system-v-knowledge/src/embedder/base.rs` — 基类实现

### 28.2 OpenAI 系列
- [ ] `crates/system-v-knowledge/src/embedder/openai.rs` — OpenAI Embedder
- [ ] `crates/system-v-knowledge/src/embedder/azure_openai.rs` — Azure OpenAI
- [ ] `crates/system-v-knowledge/src/embedder/openai_like.rs` — OpenAI Like

### 28.3 云平台 Embedder
- [ ] `crates/system-v-knowledge/src/embedder/google.rs` — Google Embedder
- [ ] `crates/system-v-knowledge/src/embedder/aws_bedrock.rs` — AWS Bedrock

### 28.4 专业 Embedder
- [ ] `crates/system-v-knowledge/src/embedder/cohere.rs` — Cohere Embedder
- [ ] `crates/system-v-knowledge/src/embedder/mistral.rs` — Mistral Embedder
- [ ] `crates/system-v-knowledge/src/embedder/jina.rs` — Jina Embedder
- [ ] `crates/system-v-knowledge/src/embedder/voyageai.rs` — VoyageAI

### 28.5 本地 Embedder
- [ ] `crates/system-v-knowledge/src/embedder/ollama.rs` — Ollama Embedder
- [ ] `crates/system-v-knowledge/src/embedder/huggingface.rs` — HuggingFace
- [ ] `crates/system-v-knowledge/src/embedder/sentence_transformer.rs` — SentenceTransformer
- [ ] `crates/system-v-knowledge/src/embedder/fastembed.rs` — FastEmbed

### 28.6 其他 Embedder
- [ ] `crates/system-v-knowledge/src/embedder/fireworks.rs` — Fireworks
- [ ] `crates/system-v-knowledge/src/embedder/together.rs` — Together
- [ ] `crates/system-v-knowledge/src/embedder/nebius.rs` — Nebius
- [ ] `crates/system-v-knowledge/src/embedder/vllm.rs` — vLLM
- [ ] `crates/system-v-knowledge/src/embedder/langdb.rs` — LangDB

---

## Phase 29: 知识系统 — Reranker（4 个）

### 29.1 Reranker 基类
- [ ] `crates/system-v-knowledge/src/reranker/mod.rs` — Reranker trait
- [ ] `crates/system-v-knowledge/src/reranker/base.rs` — 基类实现

### 29.2 Reranker 实现
- [ ] `crates/system-v-knowledge/src/reranker/cohere.rs` — Cohere Reranker
- [ ] `crates/system-v-knowledge/src/reranker/sentence_transformer.rs` — SentenceTransformer
- [ ] `crates/system-v-knowledge/src/reranker/aws_bedrock.rs` — AWS Bedrock
- [ ] `crates/system-v-knowledge/src/reranker/infinity.rs` — Infinity

---

## Phase 30: 知识系统 — Reader（18 个）

### 30.1 Reader 基类
- [ ] `crates/system-v-knowledge/src/reader/mod.rs` — Reader trait + ReaderFactory

### 30.2 文档 Reader
- [ ] `crates/system-v-knowledge/src/reader/pdf.rs` — PDF Reader
- [ ] `crates/system-v-knowledge/src/reader/docx.rs` — DOCX Reader
- [ ] `crates/system-v-knowledge/src/reader/pptx.rs` — PPTX Reader
- [ ] `crates/system-v-knowledge/src/reader/excel.rs` — Excel Reader

### 30.3 数据 Reader
- [ ] `crates/system-v-knowledge/src/reader/csv.rs` — CSV Reader
- [ ] `crates/system-v-knowledge/src/reader/field_labeled_csv.rs` — Field-Labeled CSV
- [ ] `crates/system-v-knowledge/src/reader/json.rs` — JSON Reader

### 30.4 文本 Reader
- [ ] `crates/system-v-knowledge/src/reader/markdown.rs` — Markdown Reader
- [ ] `crates/system-v-knowledge/src/reader/text.rs` — Text Reader

### 30.5 Web Reader
- [ ] `crates/system-v-knowledge/src/reader/website.rs` — Website Reader
- [ ] `crates/system-v-knowledge/src/reader/youtube.rs` — YouTube Reader
- [ ] `crates/system-v-knowledge/src/reader/web_search.rs` — Web Search Reader

### 30.6 学术 Reader
- [ ] `crates/system-v-knowledge/src/reader/arxiv.rs` — Arxiv Reader
- [ ] `crates/system-v-knowledge/src/reader/wikipedia.rs` — Wikipedia Reader

### 30.7 第三方 Reader
- [ ] `crates/system-v-knowledge/src/reader/docling.rs` — Docling Reader
- [ ] `crates/system-v-knowledge/src/reader/firecrawl.rs` — Firecrawl Reader
- [ ] `crates/system-v-knowledge/src/reader/tavily.rs` — Tavily Reader
- [ ] `crates/system-v-knowledge/src/reader/s3.rs` — S3 Reader
- [ ] `crates/system-v-knowledge/src/reader/llms_txt.rs` — LLMs.txt Reader

---

## Phase 31: 知识系统 — Chunking（8 个）

### 31.1 Chunking 基类
- [ ] `crates/system-v-knowledge/src/chunking/mod.rs` — ChunkingStrategy trait

### 31.2 Chunking 策略
- [ ] `crates/system-v-knowledge/src/chunking/fixed.rs` — 固定分块
- [ ] `crates/system-v-knowledge/src/chunking/recursive.rs` — 递归分块
- [ ] `crates/system-v-knowledge/src/chunking/semantic.rs` — 语义分块
- [ ] `crates/system-v-knowledge/src/chunking/markdown.rs` — Markdown 分块
- [ ] `crates/system-v-knowledge/src/chunking/code.rs` — 代码分块
- [ ] `crates/system-v-knowledge/src/chunking/agentic.rs` — Agentic 分块
- [ ] `crates/system-v-knowledge/src/chunking/document.rs` — 文档分块
- [ ] `crates/system-v-knowledge/src/chunking/row.rs` — 行分块

---

## Phase 32: 知识系统 — Loader 与 Remote Content

### 32.1 Loader（5 个）
- [ ] `crates/system-v-knowledge/src/loaders/s3.rs` — S3 Loader
- [ ] `crates/system-v-knowledge/src/loaders/gcs.rs` — GCS Loader
- [ ] `crates/system-v-knowledge/src/loaders/azure_blob.rs` — Azure Blob
- [ ] `crates/system-v-knowledge/src/loaders/github.rs` — GitHub Loader
- [ ] `crates/system-v-knowledge/src/loaders/sharepoint.rs` — SharePoint

### 32.2 Remote Content（5 个）【新增】
- [ ] `crates/system-v-knowledge/src/remote_content/mod.rs` — RemoteContent 基类
- [ ] `crates/system-v-knowledge/src/remote_content/remote_content.rs` — RemoteContent 实现
- [ ] `crates/system-v-knowledge/src/remote_content/s3.rs` — S3 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/gcs.rs` — GCS 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/azure_blob.rs` — Azure Blob 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/github.rs` — GitHub 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/sharepoint.rs` — SharePoint 远程内容

### 32.3 Knowledge 类重构
- [ ] `crates/system-v-knowledge/src/knowledge/mod.rs` — Knowledge 类重构
- [ ] insert() 单个/批量
- [ ] search() 搜索
- [ ] delete() / update() 删除/更新
- [ ] ContentSource 支持（path, url, text_content, topic, remote_content）
- [ ] isolate_vector_search 多租户支持
- [ ] ContentStatus / ContentAuth / FileData

### 32.4 Knowledge 远程知识
- [ ] `crates/system-v-knowledge/src/knowledge/remote_knowledge.rs` — RemoteKnowledge
- [ ] `crates/system-v-knowledge/src/knowledge/protocol.rs` — Knowledge 协议
- [ ] `crates/system-v-knowledge/src/knowledge/types.rs` — Knowledge 类型
- [ ] `crates/system-v-knowledge/src/knowledge/utils.rs` — Knowledge 工具

### 32.5 Document 基类
- [ ] `crates/system-v-knowledge/src/document/base.rs` — Document 基类

---

## Phase 33: 向量数据库（第一批 — 核心）

### 33.1 VectorDB 基类
- [ ] `crates/system-v-knowledge/src/vectordb/base.rs` — VectorDB 基类
- [ ] `crates/system-v-knowledge/src/vectordb/distance.rs` — 距离计算
- [ ] `crates/system-v-knowledge/src/vectordb/score.rs` — 评分
- [ ] `crates/system-v-knowledge/src/vectordb/search.rs` — 搜索类型

### 33.2 pgvector
- [ ] `crates/system-v-knowledge/src/vectordb/pgvector.rs`
- [ ] PostgreSQL 向量扩展
- [ ] create, insert, upsert, search, delete
- [ ] 相似度阈值

### 33.3 Qdrant（完整实现）
- [ ] `crates/system-v-knowledge/src/vectordb/qdrant.rs`
- [ ] 替换桩实现
- [ ] gRPC/REST API

### 33.4 Pinecone（完整实现）
- [ ] `crates/system-v-knowledge/src/vectordb/pinecone.rs`
- [ ] 替换桩实现
- [ ] REST API

### 33.5 Redis
- [ ] `crates/system-v-knowledge/src/vectordb/redis.rs`
- [ ] Redis 向量搜索

### 33.6 Chroma
- [ ] `crates/system-v-knowledge/src/vectordb/chroma.rs`
- [ ] ChromaDB 客户端

### 33.7 Milvus
- [ ] `crates/system-v-knowledge/src/vectordb/milvus.rs`
- [ ] Milvus 客户端

---

## Phase 34: 向量数据库（第二批）

### 34.1 LanceDB
- [ ] `crates/system-v-knowledge/src/vectordb/lancedb.rs`

### 34.2 Weaviate
- [ ] `crates/system-v-knowledge/src/vectordb/weaviate.rs`

### 34.3 MongoDB
- [ ] `crates/system-v-knowledge/src/vectordb/mongodb.rs`

### 34.4 Cassandra
- [ ] `crates/system-v-knowledge/src/vectordb/cassandra.rs`

### 34.5 ClickHouse
- [ ] `crates/system-v-knowledge/src/vectordb/clickhouse.rs`

### 34.6 Couchbase
- [ ] `crates/system-v-knowledge/src/vectordb/couchbase.rs`

### 34.7 SingleStore
- [ ] `crates/system-v-knowledge/src/vectordb/singlestore.rs`

### 34.8 SurrealDB
- [ ] `crates/system-v-knowledge/src/vectordb/surrealdb.rs`

### 34.9 Upstash
- [ ] `crates/system-v-knowledge/src/vectordb/upstash.rs`

### 34.10 LangChain DB
- [ ] `crates/system-v-knowledge/src/vectordb/langchaindb.rs`

### 34.11 LlamaIndex
- [ ] `crates/system-v-knowledge/src/vectordb/llamaindex.rs`

### 34.12 LightRAG
- [ ] `crates/system-v-knowledge/src/vectordb/lightrag.rs`

---

## Phase 35: 存储后端 — DB 基类与 Schema

### 35.1 DB 基类
- [ ] `crates/system-v-persistence/src/db/mod.rs` — DB 入口
- [ ] `crates/system-v-persistence/src/db/base.rs` — BaseDb trait
- [ ] SessionType / ComponentType 枚举
- [ ] Schema 版本管理
- [ ] 迁移支持

### 35.2 DB 工具
- [ ] `crates/system-v-persistence/src/db/utils.rs` — DB 工具
- [ ] `crates/system-v-persistence/src/db/filter_converter.rs` — 过滤转换器

### 35.3 DB Schema
- [ ] `crates/system-v-persistence/src/db/schemas/approval.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/culture.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/evals.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/knowledge.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/memory.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/metrics.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/scheduler.rs`

### 35.4 DB 迁移
- [ ] `crates/system-v-persistence/src/db/migrations/v1_to_v2.rs`
- [ ] `crates/system-v-persistence/src/db/migrations/v2_3_0.rs`
- [ ] `crates/system-v-persistence/src/db/migrations/v2_5_0.rs`
- [ ] `crates/system-v-persistence/src/db/migrations/v2_5_6.rs`

---

## Phase 36: 存储后端 — SQL 数据库

### 36.1 SQLite
- [ ] `crates/system-v-persistence/src/db/sqlite.rs`
- [ ] 同步实现
- [ ] 16 个表

### 36.2 PostgreSQL
- [ ] `crates/system-v-persistence/src/db/postgres.rs`
- [ ] 同步实现

### 36.3 Async PostgreSQL
- [ ] `crates/system-v-persistence/src/db/async_postgres.rs`
- [ ] 异步实现

### 36.4 MySQL
- [ ] `crates/system-v-persistence/src/db/mysql.rs`
- [ ] 同步 + 异步实现

---

## Phase 37: 存储后端 — NoSQL 与云

### 37.1 MongoDB
- [ ] `crates/system-v-persistence/src/db/mongo.rs`
- [ ] 同步 + 异步实现

### 37.2 Redis
- [ ] `crates/system-v-persistence/src/db/redis.rs`

### 37.3 DynamoDB
- [ ] `crates/system-v-persistence/src/db/dynamo.rs`

### 37.4 Firestore
- [ ] `crates/system-v-persistence/src/db/firestore.rs`

### 37.5 SingleStore
- [ ] `crates/system-v-persistence/src/db/singlestore.rs`

### 37.6 SurrealDB
- [ ] `crates/system-v-persistence/src/db/surrealdb.rs`

---

## Phase 38: 存储后端 — 文件与内存

### 38.1 JSON 文件
- [ ] `crates/system-v-persistence/src/db/json.rs`

### 38.2 GCS JSON
- [ ] `crates/system-v-persistence/src/db/gcs_json.rs`

### 38.3 In-Memory
- [ ] `crates/system-v-persistence/src/db/in_memory.rs`

---

## Phase 39: Session 系统增强

### 39.1 Session 类型
- [ ] `crates/system-v-persistence/src/session/agent.rs` — AgentSession
- [ ] `crates/system-v-persistence/src/session/team.rs` — TeamSession
- [ ] `crates/system-v-persistence/src/session/workflow.rs` — WorkflowSession

### 39.2 Session 摘要
- [ ] `crates/system-v-persistence/src/session/summary.rs` — SessionSummary
- [ ] SessionSummaryManager
- [ ] LLM 驱动的摘要生成

### 39.3 Session 状态
- [ ] `crates/system-v-persistence/src/session/state.rs` — 状态管理
- [ ] session_state 持久化
- [ ] 状态合并策略

### 39.4 Session 搜索
- [ ] `crates/system-v-persistence/src/session/search.rs` — 历史搜索
- [ ] search_past_sessions
- [ ] num_past_sessions_to_search

---

## Phase 40: Memory 系统增强

### 40.1 MemoryManager
- [ ] `crates/system-v-persistence/src/memory/manager.rs` — 统一管理
- [ ] LLM 驱动的记忆提取
- [ ] CRUD 操作（add, update, delete, clear）
- [ ] 自定义系统消息
- [ ] memory_capture_instructions

### 40.2 记忆策略
- [ ] `crates/system-v-persistence/src/memory/strategies/mod.rs` — 策略 trait
- [ ] `crates/system-v-persistence/src/memory/strategies/base.rs` — 基类
- [ ] `crates/system-v-persistence/src/memory/strategies/summarize.rs` — 摘要策略
- [ ] `crates/system-v-persistence/src/memory/strategies/types.rs` — 策略类型
- [ ] MemoryOptimizationStrategyType
- [ ] MemoryOptimizationStrategyFactory

### 40.3 嵌入式搜索
- [ ] `crates/system-v-persistence/src/memory/embedded.rs` — 向量搜索
- [ ] 语义相似度搜索

---

## Phase 41: Team 编排增强

### 41.1 Team 结构体重构
- [ ] `crates/system-v-orchestration/src/team/mod.rs` — Team 重构
- [ ] members（Agent/Team 列表）
- [ ] model 配置
- [ ] respond_directly
- [ ] delegate_to_all_members
- [ ] max_iterations
- [ ] 所有 Agent 配置选项

### 41.2 Coordinate 模式
- [ ] `crates/system-v-orchestration/src/team/coordinator.rs`
- [ ] Leader 挑选成员
- [ ] Leader 分配任务
- [ ] Leader 综合响应

### 41.3 Route 模式
- [ ] `crates/system-v-orchestration/src/team/router.rs`
- [ ] Leader 路由到专家
- [ ] 直接返回专家响应

### 41.4 Broadcast 模式
- [ ] `crates/system-v-orchestration/src/team/broadcaster.rs`
- [ ] 同时委派给所有成员
- [ ] 结果聚合

### 41.5 Tasks 模式
- [ ] `crates/system-v-orchestration/src/team/task_manager.rs`
- [ ] Task 数据类
- [ ] TaskList 管理
- [ ] TaskStatus 跟踪
- [ ] 任务依赖
- [ ] 任务分配
- [ ] 循环直到完成

### 41.6 Team 运行管理
- [ ] `crates/system-v-orchestration/src/team/run.rs` — 运行编排
- [ ] `crates/system-v-orchestration/src/team/messages.rs` — 消息构建
- [ ] `crates/system-v-orchestration/src/team/tools.rs` — 工具管理
- [ ] `crates/system-v-orchestration/src/team/hooks.rs` — Hook 执行
- [ ] `crates/system-v-orchestration/src/team/session.rs` — 会话管理
- [ ] `crates/system-v-orchestration/src/team/storage.rs` — 持久化
- [ ] `crates/system-v-orchestration/src/team/response.rs` — 响应构建
- [ ] `crates/system-v-orchestration/src/team/default_tools.rs` — 默认工具
- [ ] `crates/system-v-orchestration/src/team/task_tools.rs` — 任务工具

### 41.7 Team CLI
- [ ] `crates/system-v-orchestration/src/team/cli.rs` — Team CLI

### 41.8 Team Factory
- [ ] `crates/system-v-orchestration/src/team/factory.rs` — TeamFactory

---

## Phase 42: Workflow 增强

### 42.1 Workflow 执行引擎
- [ ] `crates/system-v-orchestration/src/workflow/engine.rs` — 执行引擎
- [ ] 步骤执行
- [ ] 状态管理
- [ ] 错误处理

### 42.2 Step 类型增强
- [ ] `crates/system-v-orchestration/src/workflow/step.rs` — Step 重构
- [ ] Agent 步骤
- [ ] Team 步骤
- [ ] 嵌套 Workflow 步骤
- [ ] Callable 步骤
- [ ] human_review（HITL）
- [ ] input_schema / output_schema
- [ ] on_error（retry/fail/skip/continue）
- [ ] timeout_seconds / retry_count

### 42.3 Steps 顺序执行
- [ ] `crates/system-v-orchestration/src/workflow/steps.rs` — Steps
- [ ] 顺序管道

### 42.4 Loop 循环
- [ ] `crates/system-v-orchestration/src/workflow/loop.rs` — Loop
- [ ] 结束条件（callable 或表达式）
- [ ] max_iterations
- [ ] forward_iteration_output
- [ ] requires_confirmation（HITL）

### 42.5 Parallel 并行
- [ ] `crates/system-v-orchestration/src/workflow/parallel.rs` — Parallel
- [ ] 并发执行
- [ ] 会话状态合并

### 42.6 Condition 条件
- [ ] `crates/system-v-orchestration/src/workflow/condition.rs` — Condition
- [ ] 评估器（callable, boolean, 表达式）
- [ ] if_steps / else_steps
- [ ] requires_confirmation（HITL）
- [ ] on_reject

### 42.7 Router 路由
- [ ] `crates/system-v-orchestration/src/workflow/router.rs` — Router
- [ ] 选择器（callable, 表达式, HITL）
- [ ] 动态步骤选择

### 42.8 CEL 表达式
- [ ] `crates/system-v-orchestration/src/workflow/cel.rs` — CEL 集成
- [ ] 表达式解析
- [ ] 表达式评估

### 42.9 Workflow Agent
- [ ] `crates/system-v-orchestration/src/workflow/agent.rs` — WorkflowAgent
- [ ] Agent 包装器

### 42.10 Workflow 工厂
- [ ] `crates/system-v-orchestration/src/workflow/factory.rs` — WorkflowFactory

### 42.11 Workflow 装饰器
- [ ] `crates/system-v-orchestration/src/workflow/decorators.rs`
- [ ] @pause 装饰器（HITL 暂停）

### 42.12 Workflow HITL
- [ ] `crates/system-v-orchestration/src/workflow/hitl.rs` — HITL 系统
- [ ] HumanReview 数据类
- [ ] requires_confirmation
- [ ] requires_user_input
- [ ] requires_output_review
- [ ] requires_iteration_review
- [ ] OnReject（skip, cancel, else_branch, retry）
- [ ] OnError（fail, skip, pause）
- [ ] OnTimeout（cancel, skip, approve）

### 42.13 Workflow Remote
- [ ] `crates/system-v-orchestration/src/workflow/remote.rs` — Remote Workflow

### 42.14 Workflow 类型与工具
- [ ] `crates/system-v-orchestration/src/workflow/types.rs` — Workflow 类型
- [ ] `crates/system-v-orchestration/src/workflow/utils.rs` — Workflow 工具

---

## Phase 43: Run 管理

### 43.1 Run 核心
- [ ] `crates/system-v-core/src/run/mod.rs` — Run 管理
- [ ] RunContext（run_id, session_id, user_id, dependencies, knowledge_filters, session_state, output_schema, messages, tools, knowledge, members）
- [ ] RunStatus 枚举
- [ ] BaseRunOutputEvent

### 43.2 Run 事件
- [ ] `crates/system-v-core/src/run/events.rs` — 事件系统
- [ ] RunEvent 枚举（run_started, run_content, run_completed, run_error, run_cancelled, run_paused, run_continued, tool_call_started, tool_call_completed, reasoning_started, reasoning_step, reasoning_completed, memory_update_started, memory_update_completed, followups_started, followups_completed, custom）
- [ ] RunOutput / RunOutputEvent
- [ ] RunInput

### 43.3 Run 取消
- [ ] `crates/system-v-core/src/run/cancel.rs` — 取消系统
- [ ] register_run()
- [ ] cancel_run() / acancel_run()
- [ ] cleanup_run()
- [ ] raise_if_cancelled()
- [ ] CancellationManager（InMemory + Redis）

### 43.4 Run 审批
- [ ] `crates/system-v-core/src/run/approval.rs` — Run 审批
- [ ] 审批请求
- [ ] 审批响应

### 43.5 Run 需求
- [ ] `crates/system-v-core/src/run/requirements.rs` — Run 需求
- [ ] RunRequirement 数据类

### 43.6 Agent Run
- [ ] `crates/system-v-core/src/run/agent.rs` — AgentRunOutput
- [ ] AgentRunOutputEvent
- [ ] AgentRunEvent

### 43.7 Team Run
- [ ] `crates/system-v-core/src/run/team.rs` — TeamRunOutput
- [ ] TeamRunOutputEvent
- [ ] TeamRunEvent

### 43.8 Workflow Run
- [ ] `crates/system-v-core/src/run/workflow.rs` — WorkflowRunOutput
- [ ] WorkflowRunOutputEvent
- [ ] WorkflowRunEvent
- [ ] Step 级别事件

---

## Phase 44: Guardrails 增强

### 44.1 Guardrails 基类
- [ ] `crates/system-v-core/src/guardrails/base.rs` — Guardrail 基类重构

### 44.2 OpenAI Moderation
- [ ] `crates/system-v-core/src/guardrails/openai.rs`
- [ ] 13 个类别检查
- [ ] sexual, harassment, hate, illicit, self-harm, violence

### 44.3 PII 检测
- [ ] `crates/system-v-core/src/guardrails/pii.rs`
- [ ] SSN, credit card, email, phone 检测
- [ ] 自定义模式
- [ ] 掩码支持

### 44.4 Prompt 注入检测
- [ ] `crates/system-v-core/src/guardrails/prompt_injection.rs`
- [ ] 18 个默认模式
- [ ] 自定义模式

---

## Phase 45: Eval 增强

### 45.1 Eval 基类
- [ ] `crates/system-v-core/src/eval/base.rs` — Eval 基类重构

### 45.2 Accuracy 评估
- [ ] `crates/system-v-core/src/eval/accuracy.rs`
- [ ] LLM-as-judge 准确度评分（1-10）

### 45.3 AgentAsJudge 评估
- [ ] `crates/system-v-core/src/eval/agent_as_judge.rs`
- [ ] 可自定义 agent-as-judge
- [ ] 数值评分（1-10）
- [ ] 二元 pass/fail

### 45.4 Performance 评估
- [ ] `crates/system-v-core/src/eval/performance.rs`
- [ ] 运行时基准测试
- [ ] 内存使用基准测试
- [ ] avg/min/max/std_dev/median/p95 指标

### 45.5 Reliability 评估
- [ ] `crates/system-v-core/src/eval/reliability.rs`
- [ ] 工具调用可靠性检查
- [ ] passed/failed/additional/missing 工具调用
- [ ] 参数检查

### 45.6 Eval 工具
- [ ] `crates/system-v-core/src/eval/utils.rs` — Eval 工具函数

---

## Phase 46: Reasoning 增强

### 46.1 ReasoningManager
- [ ] `crates/system-v-core/src/reasoning/manager.rs` — 统一管理
- [ ] 原生推理模型支持
- [ ] 默认 Chain-of-Thought
- [ ] 流式/非流式支持

### 46.2 提供商特定推理
- [ ] `crates/system-v-core/src/reasoning/openai.rs` — OpenAI 推理
- [ ] `crates/system-v-core/src/reasoning/anthropic.rs` — Anthropic 推理
- [ ] `crates/system-v-core/src/reasoning/gemini.rs` — Gemini 推理
- [ ] `crates/system-v-core/src/reasoning/deepseek.rs` — DeepSeek 推理
- [ ] `crates/system-v-core/src/reasoning/groq.rs` — Groq 推理
- [ ] `crates/system-v-core/src/reasoning/ollama.rs` — Ollama 推理
- [ ] `crates/system-v-core/src/reasoning/vertexai.rs` — VertexAI 推理
- [ ] `crates/system-v-core/src/reasoning/azure_ai_foundry.rs` — Azure AI Foundry 推理

### 46.3 ReasoningStep 增强
- [ ] title, action, result, reasoning 字段
- [ ] NextAction 枚举（CONTINUE, VALIDATE, FINAL_ANSWER, RESET）
- [ ] confidence 置信度

---

## Phase 47: Compression 增强

### 47.1 CompressionManager
- [ ] `crates/system-v-core/src/compression/manager.rs` — 统一管理
- [ ] compress_tool_results 配置
- [ ] compress_tool_results_limit
- [ ] compress_token_limit
- [ ] should_compress() 判断
- [ ] compress() 压缩
- [ ] LLM 驱动压缩

---

## Phase 48: Tracing 增强

### 48.1 OpenTelemetry 集成
- [ ] `crates/system-v-core/src/tracing/setup.rs` — OTEL 配置
- [ ] `crates/system-v-core/src/tracing/exporter.rs` — DB 导出器
- [ ] Span 导出到数据库
- [ ] Trace 分组

### 48.2 Trace/Span 增强
- [ ] 完整 Trace 数据模型
- [ ] run/session/user/agent/team/workflow ID
- [ ] error_count
- [ ] 状态跟踪

### 48.3 Tracing Schema
- [ ] `crates/system-v-core/src/tracing/schemas.rs` — Tracing Schema

---

## Phase 49: Skills 系统

### 49.1 Skill 核心
- [ ] `crates/system-v-core/src/skills/mod.rs` — Skill trait
- [ ] name, description, instructions, scripts, references
- [ ] source_path, metadata, license, compatibility
- [ ] allowed_tools

### 49.2 Skills 管理
- [ ] `crates/system-v-core/src/skills/manager.rs` — Skills 管理器
- [ ] 技能加载
- [ ] 技能注入到 Agent

### 49.3 Skill 加载器
- [ ] `crates/system-v-core/src/skills/loader/mod.rs` — 加载器 trait
- [ ] `crates/system-v-core/src/skills/loader/local.rs` — 本地文件加载
- [ ] SKILL.md 格式支持
- [ ] frontmatter 解析

### 49.4 Skill 验证
- [ ] `crates/system-v-core/src/skills/validator.rs` — 验证器

---

## Phase 50: Learning 系统

### 50.1 LearningMachine
- [ ] `crates/system-v-core/src/learn/mod.rs` — 核心
- [ ] `crates/system-v-core/src/learn/machine.rs` — LearningMachine 统一编排
- [ ] recall, processing, tool generation, maintenance

### 50.2 Learning 配置
- [ ] `crates/system-v-core/src/learn/config.rs`
- [ ] UserProfileConfig
- [ ] UserMemoryConfig
- [ ] SessionContextConfig
- [ ] EntityMemoryConfig
- [ ] LearnedKnowledgeConfig
- [ ] DecisionLogConfig
- [ ] LearningMode 枚举（ALWAYS, AGENTIC, PROPOSE, HITL）

### 50.3 Learning 存储
- [ ] `crates/system-v-core/src/learn/stores/mod.rs` — LearningStore trait
- [ ] `crates/system-v-core/src/learn/stores/protocol.rs` — 存储协议
- [ ] `crates/system-v-core/src/learn/stores/user_profile.rs` — UserProfileStore
- [ ] `crates/system-v-core/src/learn/stores/user_memory.rs` — UserMemoryStore
- [ ] `crates/system-v-core/src/learn/stores/session_context.rs` — SessionContextStore
- [ ] `crates/system-v-core/src/learn/stores/entity_memory.rs` — EntityMemoryStore
- [ ] `crates/system-v-core/src/learn/stores/learned_knowledge.rs` — LearnedKnowledgeStore
- [ ] `crates/system-v-core/src/learn/stores/decision_log.rs` — DecisionLogStore

### 50.4 Learning Schema
- [ ] `crates/system-v-core/src/learn/schemas.rs` — Learning Schema

### 50.5 Curator
- [ ] `crates/system-v-core/src/learn/curate.rs` — 记忆健康维护

---

## Phase 51: Scheduler 系统

### 51.1 ScheduleManager
- [ ] `crates/system-v-scheduler/src/lib.rs` — 新 crate
- [ ] `crates/system-v-scheduler/src/manager.rs` — 调度管理
- [ ] CRUD（create, get, update, delete, list）
- [ ] Schedule / ScheduleRun 数据类

### 51.2 Cron 解析
- [ ] `crates/system-v-scheduler/src/cron.rs` — Cron 表达式
- [ ] 标准 5 字段解析
- [ ] 特殊表达式支持

### 51.3 调度执行
- [ ] `crates/system-v-scheduler/src/executor.rs` — 执行器
- [ ] HTTP 请求触发
- [ ] 轮询完成

### 51.4 调度轮询
- [ ] `crates/system-v-scheduler/src/poller.rs` — 轮询器
- [ ] 定时检查到期调度

### 51.5 调度 CLI
- [ ] `crates/system-v-scheduler/src/cli.rs` — CLI 管理

---

## Phase 52: Approval 系统

### 52.1 Approval 核心
- [ ] `crates/system-v-core/src/approval/mod.rs` — 审批系统
- [ ] `crates/system-v-core/src/approval/decorator.rs` — @approval 装饰器/宏
- [ ] `crates/system-v-core/src/approval/types.rs` — 审批类型
- [ ] ApprovalType 枚举（required, audit）

### 52.2 HITL 集成
- [ ] 工具确认流
- [ ] 工作流确认流
- [ ] 审批记录持久化

---

## Phase 53: Context 系统

### 53.1 ContextProvider
- [ ] `crates/system-v-core/src/context/mod.rs` — ContextProvider trait
- [ ] `crates/system-v-core/src/context/provider.rs` — Provider 基类
- [ ] query() / aquery()
- [ ] status() / astatus()
- [ ] update() / aupdate()
- [ ] ContextMode 枚举（default, agent, tools）
- [ ] Status / Document / Answer 数据类

### 53.2 Context 后端
- [ ] `crates/system-v-core/src/context/fs.rs` — 文件系统
- [ ] `crates/system-v-core/src/context/db.rs` — 数据库
- [ ] `crates/system-v-core/src/context/mcp.rs` — MCP
- [ ] `crates/system-v-core/src/context/web.rs` — Web（Exa, Parallel）
- [ ] `crates/system-v-core/src/context/wiki.rs` — Wiki
- [ ] `crates/system-v-core/src/context/workspace.rs` — Workspace
- [ ] `crates/system-v-core/src/context/gdrive.rs` — Google Drive
- [ ] `crates/system-v-core/src/context/slack.rs` — Slack

### 53.3 Context 工具
- [ ] `crates/system-v-core/src/context/_utils.rs` — Context 工具

---

## Phase 54: Culture 系统

### 54.1 CultureManager
- [ ] `crates/system-v-core/src/culture/mod.rs` — 文化知识管理
- [ ] CRUD（add, update, delete, clear）
- [ ] LLM 驱动的知识捕获
- [ ] CulturalKnowledge 数据类

---

## Phase 55: 外部 Agent 适配器

### 55.1 BaseExternalAgent
- [ ] `crates/system-v-core/src/agents/mod.rs` — 适配器入口
- [ ] `crates/system-v-core/src/agents/base.rs` — 适配器基类
- [ ] AgentProtocol 实现
- [ ] run 生命周期事件
- [ ] 工具调用事件包装
- [ ] 同步/异步 run/arun/print_response

### 55.2 Claude Agent SDK
- [ ] `crates/system-v-core/src/agents/claude/mod.rs`
- [ ] `crates/system-v-core/src/agents/claude/agent.rs` — Claude Agent 实现
- [ ] allowed/disallowed tools
- [ ] permission modes
- [ ] budget limits
- [ ] MCP servers
- [ ] streaming

### 55.3 LangGraph
- [ ] `crates/system-v-core/src/agents/langgraph/mod.rs`
- [ ] `crates/system-v-core/src/agents/langgraph/agent.rs` — LangGraph 实现
- [ ] `crates/system-v-core/src/agents/langgraph/utils.rs` — 工具
- [ ] LangGraph 图包装
- [ ] 状态管理（get_state_history, get_state, update_state, replay, fork）

### 55.4 DSPy
- [ ] `crates/system-v-core/src/agents/dspy/mod.rs`
- [ ] `crates/system-v-core/src/agents/dspy/agent.rs` — DSPy 实现
- [ ] `crates/system-v-core/src/agents/dspy/utils.rs` — 工具
- [ ] DSPy 模块包装
- [ ] 自定义 LM
- [ ] streaming

---

## Phase 56: AgentOS 应用服务器

### 56.1 AgentOS 核心
- [ ] `crates/system-v-server/src/lib.rs` — 新 crate
- [ ] `crates/system-v-server/src/app.rs` — axum 应用
- [ ] `crates/system-v-server/src/config.rs` — 配置
- [ ] `crates/system-v-server/src/schema.rs` — Schema
- [ ] `crates/system-v-server/src/settings.rs` — 设置
- [ ] `crates/system-v-server/src/utils.rs` — 工具
- [ ] 路由配置
- [ ] 中间件配置

### 56.2 REST API 路由
- [ ] `crates/system-v-server/src/routers/mod.rs` — 路由入口
- [ ] `crates/system-v-server/src/routers/agents/mod.rs` — Agent API
- [ ] `crates/system-v-server/src/routers/agents/router.rs` — Agent 路由
- [ ] `crates/system-v-server/src/routers/agents/schema.rs` — Agent Schema
- [ ] `crates/system-v-server/src/routers/teams/mod.rs` — Team API
- [ ] `crates/system-v-server/src/routers/teams/router.rs` — Team 路由
- [ ] `crates/system-v-server/src/routers/teams/schema.rs` — Team Schema
- [ ] `crates/system-v-server/src/routers/workflows/mod.rs` — Workflow API
- [ ] `crates/system-v-server/src/routers/workflows/router.rs` — Workflow 路由
- [ ] `crates/system-v-server/src/routers/workflows/schema.rs` — Workflow Schema
- [ ] `crates/system-v-server/src/routers/sessions/mod.rs` — Session API
- [ ] `crates/system-v-server/src/routers/sessions/session.rs` — Session 路由
- [ ] `crates/system-v-server/src/routers/memory/mod.rs` — Memory API
- [ ] `crates/system-v-server/src/routers/memory/memory.rs` — Memory 路由
- [ ] `crates/system-v-server/src/routers/memory/schema.rs` — Memory Schema
- [ ] `crates/system-v-server/src/routers/knowledge/mod.rs` — Knowledge API
- [ ] `crates/system-v-server/src/routers/knowledge/knowledge.rs` — Knowledge 路由
- [ ] `crates/system-v-server/src/routers/knowledge/schema.rs` — Knowledge Schema
- [ ] `crates/system-v-server/src/routers/metrics/mod.rs` — Metrics API
- [ ] `crates/system-v-server/src/routers/metrics/metrics.rs` — Metrics 路由
- [ ] `crates/system-v-server/src/routers/metrics/schema.rs` — Metrics Schema
- [ ] `crates/system-v-server/src/routers/traces/mod.rs` — Traces API
- [ ] `crates/system-v-server/src/routers/traces/traces.rs` — Traces 路由
- [ ] `crates/system-v-server/src/routers/traces/schema.rs` — Traces Schema
- [ ] `crates/system-v-server/src/routers/evals/mod.rs` — Evals API
- [ ] `crates/system-v-server/src/routers/evals/evals.rs` — Evals 路由
- [ ] `crates/system-v-server/src/routers/evals/schema.rs` — Evals Schema
- [ ] `crates/system-v-server/src/routers/evals/utils.rs` — Evals 工具
- [ ] `crates/system-v-server/src/routers/schedules/mod.rs` — Schedules API
- [ ] `crates/system-v-server/src/routers/schedules/router.rs` — Schedules 路由
- [ ] `crates/system-v-server/src/routers/schedules/schema.rs` — Schedules Schema
- [ ] `crates/system-v-server/src/routers/approvals/mod.rs` — Approvals API
- [ ] `crates/system-v-server/src/routers/approvals/router.rs` — Approvals 路由
- [ ] `crates/system-v-server/src/routers/approvals/schema.rs` — Approvals Schema
- [ ] `crates/system-v-server/src/routers/registry/mod.rs` — Registry API
- [ ] `crates/system-v-server/src/routers/registry/registry.rs` — Registry 路由
- [ ] `crates/system-v-server/src/routers/components/mod.rs` — Components API
- [ ] `crates/system-v-server/src/routers/components/components.rs` — Components 路由
- [ ] `crates/system-v-server/src/routers/health.rs` — Health API
- [ ] `crates/system-v-server/src/routers/home.rs` — Home API
- [ ] `crates/system-v-server/src/routers/database.rs` — Database API

### 56.3 WebSocket
- [ ] `crates/system-v-server/src/ws/mod.rs` — WebSocket 处理
- [ ] 实时 streaming
- [ ] 事件推送

### 56.4 认证
- [ ] `crates/system-v-server/src/auth/mod.rs` — JWT 认证
- [ ] Bearer token 安全
- [ ] RBAC 权限范围
- [ ] agent_os:admin
- [ ] per-resource 权限

### 56.5 中间件
- [ ] `crates/system-v-server/src/middleware/jwt.rs` — JWT 中间件
- [ ] `crates/system-v-server/src/middleware/trailing_slash.rs` — 尾部斜杠

### 56.6 接口
- [ ] `crates/system-v-server/src/interfaces/base.rs` — 接口基类
- [ ] `crates/system-v-server/src/interfaces/a2a/mod.rs` — A2A 协议
- [ ] `crates/system-v-server/src/interfaces/a2a/a2a.rs` — A2A 实现
- [ ] `crates/system-v-server/src/interfaces/a2a/router.rs` — A2A 路由
- [ ] `crates/system-v-server/src/interfaces/a2a/utils.rs` — A2A 工具
- [ ] `crates/system-v-server/src/interfaces/agui/mod.rs` — AG-UI
- [ ] `crates/system-v-server/src/interfaces/agui/agui.rs` — AG-UI 实现
- [ ] `crates/system-v-server/src/interfaces/agui/router.rs` — AG-UI 路由
- [ ] `crates/system-v-server/src/interfaces/agui/utils.rs` — AG-UI 工具
- [ ] `crates/system-v-server/src/interfaces/slack/mod.rs` — Slack 机器人
- [ ] `crates/system-v-server/src/interfaces/slack/slack.rs` — Slack 实现
- [ ] `crates/system-v-server/src/interfaces/slack/router.rs` — Slack 路由
- [ ] `crates/system-v-server/src/interfaces/slack/events.rs` — Slack 事件
- [ ] `crates/system-v-server/src/interfaces/slack/helpers.rs` — Slack 工具
- [ ] `crates/system-v-server/src/interfaces/slack/security.rs` — Slack 安全
- [ ] `crates/system-v-server/src/interfaces/slack/state.rs` — Slack 状态
- [ ] `crates/system-v-server/src/interfaces/telegram/mod.rs` — Telegram 机器人
- [ ] `crates/system-v-server/src/interfaces/telegram/telegram.rs` — Telegram 实现
- [ ] `crates/system-v-server/src/interfaces/telegram/router.rs` — Telegram 路由
- [ ] `crates/system-v-server/src/interfaces/telegram/events.rs` — Telegram 事件
- [ ] `crates/system-v-server/src/interfaces/telegram/formatting.rs` — Telegram 格式化
- [ ] `crates/system-v-server/src/interfaces/telegram/helpers.rs` — Telegram 工具
- [ ] `crates/system-v-server/src/interfaces/telegram/security.rs` — Telegram 安全
- [ ] `crates/system-v-server/src/interfaces/telegram/state.rs` — Telegram 状态
- [ ] `crates/system-v-server/src/interfaces/whatsapp/mod.rs` — WhatsApp 机器人
- [ ] `crates/system-v-server/src/interfaces/whatsapp/whatsapp.rs` — WhatsApp 实现
- [ ] `crates/system-v-server/src/interfaces/whatsapp/router.rs` — WhatsApp 路由
- [ ] `crates/system-v-server/src/interfaces/whatsapp/helpers.rs` — WhatsApp 工具
- [ ] `crates/system-v-server/src/interfaces/whatsapp/security.rs` — WhatsApp 安全

### 56.7 MCP 服务器
- [ ] `crates/system-v-server/src/mcp/mod.rs` — MCP 服务器集成

### 56.8 AgentOS 管理器
- [ ] `crates/system-v-server/src/managers.rs` — 管理器
- [ ] `crates/system-v-server/src/scopes.rs` — 作用域

---

## Phase 57: Remote/A2A 系统

### 57.1 Remote 核心
- [ ] `crates/system-v-core/src/remote/mod.rs` — Remote 基类
- [ ] RemoteAgent — HTTP 调用远程 Agent
- [ ] RemoteTeam — HTTP 调用远程 Team
- [ ] RemoteWorkflow — HTTP 调用远程 Workflow
- [ ] RemoteDb — 数据库代理
- [ ] RemoteKnowledge — 知识代理

### 57.2 A2A 客户端
- [ ] `crates/system-v-client/src/client/a2a/mod.rs` — A2A 协议
- [ ] AgentCard schema
- [ ] A2A 客户端

---

## Phase 58: CLI 工具

### 58.1 Agent CLI
- [ ] `crates/system-v-cli/src/lib.rs` — 新 crate
- [ ] 交互式对话
- [ ] 多行输入
- [ ] 命令处理

### 58.2 Team CLI
- [ ] Team 管理命令

### 58.3 Workflow CLI
- [ ] Workflow 管理命令

### 58.4 Scheduler CLI
- [ ] 调度管理命令

### 58.5 DB CLI
- [ ] 数据库迁移命令

---

## Phase 59: 测试与文档

### 59.1 单元测试
- [ ] 每个模块的单元测试
- [ ] 目标：80%+ 代码覆盖率

### 59.2 集成测试
- [ ] Agent 端到端测试
- [ ] Team 编排测试
- [ ] Workflow 执行测试
- [ ] 知识管道测试

### 59.3 性能测试
- [ ] 基准测试
- [ ] 内存分析
- [ ] 并发测试

### 59.4 文档
- [ ] API 文档（rustdoc）
- [ ] 用户指南
- [ ] 迁移指南（从 agno）
- [ ] 示例代码

### 59.5 发布
- [ ] crates.io 发布
- [ ] 版本管理
- [ ] CI/CD 配置

---

## 统计

| Phase | 任务数 | 说明 |
|-------|--------|------|
| Phase 1 | ~30 | 基础设施（已完成） |
| Phase 2 | ~120 | 通用类型 + Utils + API + Cloud + Integrations |
| Phase 3 | ~25 | 模型提供商基础设施 |
| Phase 4 | ~15 | OpenAI 生态 |
| Phase 5 | ~10 | Anthropic |
| Phase 6 | ~15 | Google 生态 |
| Phase 7 | ~15 | 云平台（AWS, Azure） |
| Phase 8 | ~20 | 高性能推理（Groq, Cerebras, SambaNova, DeepInfra, Fireworks） |
| Phase 9 | ~25 | 开源与本地（Ollama, vLLM, Llama.cpp, LMStudio, HuggingFace, Meta） |
| Phase 10 | ~20 | 中间件与路由（LiteLLM, OpenRouter, Portkey, LangDB, Requesty） |
| Phase 11 | ~25 | 专业提供商（Mistral, Cohere, DeepSeek, Together, Perplexity, NVIDIA, IBM） |
| Phase 12 | ~20 | 亚洲提供商（DashScope, Moonshot, InternLM, SiliconFlow, Nebius） |
| Phase 13 | ~25 | 其他提供商（xAI, AIMLAPI, CometAPI, N1N, NeoSantara, Nexus, Vercel） |
| Phase 14 | ~100 | Agent 结构体与配置 |
| Phase 15 | ~60 | Agent 运行循环 |
| Phase 16 | ~25 | 工具系统基础设施 |
| Phase 17 | ~30 | Web 搜索与爬虫（25 个） |
| Phase 18 | ~20 | 代码执行与文件（16 个） |
| Phase 19 | ~15 | 通信工具（10 个） |
| Phase 20 | ~12 | 项目管理工具（9 个） |
| Phase 21 | ~10 | Google 套件（8 个） |
| Phase 22 | ~10 | GitHub/Git 与 DevOps（8 个） |
| Phase 23 | ~8 | 数据库工具（6 个） |
| Phase 24 | ~20 | 媒体与创意（16 个） |
| Phase 25 | ~12 | 金融与社交（10 个） |
| Phase 26 | ~10 | MCP 与知识工具（8 个） |
| Phase 27 | ~20 | 其他工具（15 个） |
| Phase 28 | ~25 | Embedder（19 个） |
| Phase 29 | ~8 | Reranker（4 个） |
| Phase 30 | ~25 | Reader（18 个） |
| Phase 31 | ~12 | Chunking（8 个） |
| Phase 32 | ~25 | Loader + Remote Content + Knowledge 重构 |
| Phase 33 | ~25 | 向量数据库（第一批） |
| Phase 34 | ~20 | 向量数据库（第二批） |
| Phase 35 | ~25 | DB 基类与 Schema |
| Phase 36 | ~15 | SQL 数据库 |
| Phase 37 | ~20 | NoSQL 与云存储 |
| Phase 38 | ~5 | 文件与内存存储 |
| Phase 39 | ~20 | Session 系统增强 |
| Phase 40 | ~20 | Memory 系统增强 |
| Phase 41 | ~40 | Team 编排增强 |
| Phase 42 | ~50 | Workflow 增强 |
| Phase 43 | ~30 | Run 管理 |
| Phase 44 | ~15 | Guardrails 增强 |
| Phase 45 | ~15 | Eval 增强 |
| Phase 46 | ~20 | Reasoning 增强 |
| Phase 47 | ~8 | Compression 增强 |
| Phase 48 | ~15 | Tracing 增强 |
| Phase 49 | ~15 | Skills 系统 |
| Phase 50 | ~30 | Learning 系统 |
| Phase 51 | ~15 | Scheduler 系统 |
| Phase 52 | ~10 | Approval 系统 |
| Phase 53 | ~20 | Context 系统 |
| Phase 54 | ~5 | Culture 系统 |
| Phase 55 | ~25 | 外部 Agent 适配器 |
| Phase 56 | ~120 | AgentOS 应用服务器 |
| Phase 57 | ~15 | Remote/A2A 系统 |
| Phase 58 | ~15 | CLI 工具 |
| Phase 59 | ~25 | 测试与文档 |
| **总计** | **~1,800** | **全量重写** |

---

## 新增模块清单（本次更新补充）

| 模块 | agno 位置 | 对应 Phase |
|------|-----------|-----------|
| utils/（50+ 文件） | agno/utils/ | Phase 2.7-2.9 |
| api/（客户端 SDK） | agno/api/ | Phase 2.10-2.11 |
| cloud/aws/s3/ | agno/cloud/ | Phase 2.12 |
| integrations/discord/ | agno/integrations/ | Phase 2.13 |
| client/os.py | agno/client/ | Phase 2.14 |
| knowledge/remote_content/ | agno/knowledge/remote_content/ | Phase 32.2 |
| Gemini 独立提供商 | agno/models/google/ | Phase 6 |
| Morph 模型工具 | agno/tools/models/ | Phase 27.6 |
| 5 个遗漏 Reader | docling, firecrawl, tavily, s3, llms_txt | Phase 30.7 |
| 8 个遗漏 Embedder | fireworks, together, nebius, vllm, voyageai, openai_like, aws_bedrock, langdb | Phase 28.6 |
| 3 个遗漏 VectorDB | langchaindb, llamaindex, lightrag | Phase 34.10-34.12 |
| 3 个遗漏存储 | singlestore, surrealdb, gcs_json | Phase 37.5, 37.6, 38.2 |
