# Phase 3: Agent 核心

> 本阶段实现 system-v 的 Agent 核心，包括 Agent 数据结构（~95 配置字段）、
> RunContext、RunOutput、消息构建、流式处理、工具管理、Hook 执行、会话管理、
> 响应处理、CLI 接口等。Agent 是整个框架的核心组件。

---

## 状态: 待开始

---

## agno 范围

- `agno/agent/` — Agent 核心实现
- `agno/run/` — Run 管理
- `agno/models/` — 模型基类和消息类型

---

## system-v 当前状态

- Phase 1 已完成基础 Tool trait 和 CompletionModel trait
- 无 Agent 结构体
- 无运行循环
- 无消息构建系统
- 无 Run 管理

---

## 详细任务列表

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

### 3.7 Agent 数据结构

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

### 3.8 Agent 运行编排

- [ ] `crates/system-v-core/src/agent/run.rs` — 运行编排
- [ ] run() / arun() 方法
- [ ] print_response() / aprint_response() 方法
- [ ] 流式响应处理
- [ ] 工具调用循环（最大调用次数限制）
- [ ] 重试逻辑（指数退避）
- [ ] 取消支持

### 3.9 Agent 消息构建

- [ ] `crates/system-v-core/src/agent/messages.rs` — 消息构建
- [ ] 系统消息构建（description + instructions + expected_output + additional_context + context）
- [ ] 用户消息构建（dependencies + session_state + knowledge context）
- [ ] 历史消息注入
- [ ] 会话摘要注入
- [ ] 记忆上下文注入
- [ ] 学习上下文注入
- [ ] 文化上下文注入
- [ ] 压缩上下文注入

### 3.10 Agent 工具管理

- [ ] `crates/system-v-core/src/agent/tools.rs` — 工具准备
- [ ] 工具解析（Toolkit/Callable/Function/Dict）
- [ ] 工具 schema 生成
- [ ] 工具调用执行
- [ ] 工具结果处理
- [ ] 工具缓存
- [ ] 工具确认（HITL）

### 3.11 Agent Hook 执行

- [ ] `crates/system-v-core/src/agent/hooks.rs` — Hook 执行
- [ ] execute_pre_hooks()
- [ ] execute_post_hooks()
- [ ] Guardrail 作为 Hook 执行
- [ ] Eval 作为 Hook 执行
- [ ] 后台 Hook 执行

### 3.12 Agent Session 管理

- [ ] `crates/system-v-core/src/agent/session.rs` — 会话加载
- [ ] 会话创建/加载
- [ ] 会话缓存
- [ ] 会话摘要管理

### 3.13 Agent 存储

- [ ] `crates/system-v-core/src/agent/storage.rs` — 持久化
- [ ] 会话保存
- [ ] Run 输出保存
- [ ] 历史管理

### 3.14 Agent 响应处理

- [ ] `crates/system-v-core/src/agent/response.rs` — 响应构建
- [ ] 结构化输出解析
- [ ] 输出 schema 验证
- [ ] Parser model 调用
- [ ] Output model 调用
- [ ] 保存响应到文件

### 3.15 Agent Protocol

- [ ] `crates/system-v-core/src/agent/protocol.rs` — Agent 协议
- [ ] AgentProtocol trait（id, name, arun）
- [ ] 运行时可检查协议

### 3.16 Agent CLI

- [ ] `crates/system-v-core/src/agent/cli.rs` — CLI 接口
- [ ] 交互式对话
- [ ] 多行输入
- [ ] 命令处理

### 3.17 Agent 默认工具

- [ ] `crates/system-v-core/src/agent/default_tools.rs` — 内置工具
- [ ] read_chat_history 工具
- [ ] search_knowledge 工具
- [ ] update_knowledge 工具
- [ ] read_tool_call_history 工具

### 3.18 Agent Factory

- [ ] `crates/system-v-core/src/agent/factory.rs` — AgentFactory
- [ ] 配置驱动创建
- [ ] Schema 验证

### 3.19 Agent 遥测

- [ ] `crates/system-v-core/src/agent/telemetry.rs` — 遥测
- [ ] 使用统计
- [ ] 错误报告

### 3.20 Run 管理

- [ ] `crates/system-v-core/src/run/mod.rs` — Run 管理
- [ ] RunContext（run_id, session_id, user_id, dependencies, knowledge_filters, session_state, output_schema, messages, tools, knowledge, members）
- [ ] RunStatus 枚举
- [ ] BaseRunOutputEvent
- [ ] RunEvent 枚举（run_started, run_content, run_completed, run_error, run_cancelled, run_paused, run_continued, tool_call_started, tool_call_completed, reasoning_started, reasoning_step, reasoning_completed, memory_update_started, memory_update_completed, followups_started, followups_completed, custom）
- [ ] RunOutput / RunOutputEvent
- [ ] RunInput
- [ ] register_run() / cancel_run() / acancel_run() / cleanup_run() / raise_if_cancelled()
- [ ] CancellationManager（InMemory + Redis）
- [ ] Run 审批（Approval 请求/响应）
- [ ] RunRequirement 数据类
- [ ] AgentRunOutput / AgentRunOutputEvent / AgentRunEvent

---

## 验收标准

- [ ] Agent 可通过 `Agent::new().run("hello")` 执行基本对话
- [ ] 支持流式和非流式两种模式
- [ ] 工具调用循环正常工作（最大调用次数限制）
- [ ] 系统消息和用户消息正确构建
- [ ] 历史、记忆、知识上下文正确注入
- [ ] 结构化输出（JSON Schema）正常解析
- [ ] 重试逻辑（指数退避）正常工作
- [ ] Run 取消机制正常工作
- [ ] CLI 交互式对话可用

---

## 依赖

- Phase 1: 基础设施（已完成）
- Phase 2: 通用类型与基础设施（错误系统、指标系统、过滤器）

---

## 下一步

进入 Phase 4: 模型提供商，为 Agent 提供具体的模型实现。
