# agno Agent 系统深度分析

> 源码位置: `libs/agno/agno/agent/agent.py` (1,731 行)

## 概述

Agent 是 agno 框架的核心类，采用 `@dataclass(init=False)` 模式定义。它是一个高度可配置的 AI agent 运行时，支持 LLM 调用、工具执行、知识检索、记忆管理、会话持久化等完整生命周期。

Agent 类本身约 95 个配置字段，通过 `__init__` 方法初始化，实际构造逻辑分散在 `agent/` 子模块中：

```
agno/agent/
├── agent.py          # Agent 类定义 (1,731 行)
├── _run.py           # 运行循环核心逻辑
├── _init.py          # 初始化辅助
├── _messages.py      # 消息构建
├── _tools.py         # 工具管理
├── _default_tools.py # 默认工具 (search_knowledge, read_chat_history 等)
├── _session.py       # 会话管理
├── _storage.py       # 存储管理
├── _managers.py      # Manager 编排
├── _cli.py           # CLI 交互
└── _utils.py         # 工具函数
```

## 配置字段分类

### 1. 基础设置 (Agent Settings)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `model` | `Optional[Model]` | `None` | 主模型 |
| `fallback_models` | `Optional[List[Union[Model, str]]]` | `None` | 回退模型列表 |
| `fallback_config` | `Optional[FallbackConfig]` | `None` | 高级回退配置（错误路由） |
| `name` | `Optional[str]` | `None` | Agent 名称 |
| `id` | `Optional[str]` | `None` | UUID，自动生成 |

### 2. 用户与会话 (User & Session)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `user_id` | `Optional[str]` | `None` | 默认用户 ID |
| `session_id` | `Optional[str]` | `None` | 会话 ID，自动生成 |
| `session_state` | `Optional[Dict]` | `None` | 持久化会话状态 |
| `add_session_state_to_context` | `bool` | `False` | 将状态注入上下文 |
| `enable_agentic_state` | `bool` | `False` | 允许 agent 动态更新状态 |
| `overwrite_db_session_state` | `bool` | `False` | 覆盖 DB 中的状态 |
| `cache_session` | `bool` | `False` | 内存缓存会话 |
| `search_past_sessions` | `Optional[bool]` | `False` | 搜索历史会话 |
| `enable_session_summaries` | `bool` | `False` | 自动生成会话摘要 |

### 3. 记忆系统 (Memory)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `memory_manager` | `Optional[MemoryManager]` | `None` | 记忆管理器 |
| `enable_agentic_memory` | `bool` | `False` | 允许 agent 管理用户记忆 |
| `update_memory_on_run` | `bool` | `False` | 运行后更新记忆 |
| `add_memories_to_context` | `Optional[bool]` | `None` | 将记忆注入上下文 |

### 4. 历史记录 (History)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `add_history_to_context` | `bool` | `False` | 将历史消息加入上下文 |
| `num_history_runs` | `Optional[int]` | `None` | 包含的历史运行数 |
| `num_history_messages` | `Optional[int]` | `None` | 包含的历史消息数 |
| `max_tool_calls_from_history` | `Optional[int]` | `None` | 历史工具调用上限 |

### 5. 知识系统 (Knowledge / RAG)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `knowledge` | `Optional[KnowledgeProtocol]` | `None` | 知识源 |
| `knowledge_filters` | `Optional[Union[Dict, List[FilterExpr]]]` | `None` | 知识过滤器 |
| `enable_agentic_knowledge_filters` | `Optional[bool]` | `False` | 允许 agent 选择过滤器 |
| `add_knowledge_to_context` | `bool` | `False` | 将知识注入上下文 |
| `knowledge_retriever` | `Optional[Callable]` | `None` | 自定义检索函数 |
| `references_format` | `Literal["json", "yaml"]` | `"json"` | 引用格式 |

### 6. 工具系统 (Tools)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `tools` | `Optional[Union[List, Callable]]` | `None` | 工具列表或工厂函数 |
| `tool_call_limit` | `Optional[int]` | `None` | 最大工具调用次数 |
| `tool_choice` | `Optional[Union[str, Dict]]` | `None` | 工具选择策略 |
| `tool_hooks` | `Optional[List[Callable]]` | `None` | 工具调用中间件 |
| `read_chat_history` | `bool` | `False` | 启用读取聊天历史工具 |
| `search_knowledge` | `bool` | `True` | 启用知识搜索工具 (Agentic RAG) |
| `update_knowledge` | `bool` | `False` | 启用知识更新工具 |
| `read_tool_call_history` | `bool` | `False` | 启用读取工具调用历史 |

### 7. 钩子系统 (Hooks)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `pre_hooks` | `Optional[List]` | `None` | 处理前钩子（含 Guardrail/Eval） |
| `post_hooks` | `Optional[List]` | `None` | 处理后钩子（含 Guardrail/Eval） |

### 8. 推理系统 (Reasoning)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `reasoning` | `bool` | `False` | 启用逐步推理 |
| `reasoning_model` | `Optional[Model]` | `None` | 推理专用模型 |
| `reasoning_agent` | `Optional[Agent]` | `None` | 推理专用 Agent |
| `reasoning_min_steps` | `int` | `1` | 最小推理步数 |
| `reasoning_max_steps` | `int` | `10` | 最大推理步数 |

### 9. 输出控制 (Output)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `input_schema` | `Optional[Type[BaseModel]]` | `None` | 输入验证 schema |
| `output_schema` | `Optional[Union[Type, Dict]]` | `None` | 输出结构化 schema |
| `parser_model` | `Optional[Model]` | `None` | 解析模型 |
| `output_model` | `Optional[Model]` | `None` | 输出结构化模型 |
| `structured_outputs` | `Optional[bool]` | `None` | 使用模型原生结构化输出 |
| `use_json_mode` | `bool` | `False` | JSON 模式（非 schema 模式） |
| `save_response_to_file` | `Optional[str]` | `None` | 保存响应到文件 |
| `retries` | `int` | `0` | 重试次数 |
| `exponential_backoff` | `bool` | `False` | 指数退避 |

### 10. 流式输出 (Streaming)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `stream` | `Optional[bool]` | `None` | 流式输出 |
| `stream_events` | `Optional[bool]` | `None` | 流式中间步骤 |
| `store_events` | `bool` | `False` | 持久化事件 |

### 11. 系统消息 (System Message)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `system_message` | `Optional[Union[str, Callable, Message]]` | `None` | 自定义系统消息 |
| `description` | `Optional[str]` | `None` | Agent 描述 |
| `instructions` | `Optional[Union[str, List, Callable]]` | `None` | 指令列表 |
| `expected_output` | `Optional[str]` | `None` | 期望输出格式 |
| `markdown` | `bool` | `False` | Markdown 格式输出 |
| `add_datetime_to_context` | `bool` | `False` | 添加时间上下文 |
| `add_location_to_context` | `bool` | `False` | 添加位置上下文 |

### 12. 学习与文化 (Learning & Culture)

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `learning` | `Optional[Union[bool, LearningMachine]]` | `None` | 学习机器 |
| `add_learnings_to_context` | `bool` | `True` | 将学习内容注入上下文 |
| `culture_manager` | `Optional[CultureManager]` | `None` | 文化管理器 |
| `enable_agentic_culture` | `bool` | `False` | 允许 agent 管理文化知识 |

### 13. 其他

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `dependencies` | `Optional[Dict]` | `None` | 外部依赖 |
| `skills` | `Optional[Skills]` | `None` | 结构化技能 |
| `role` | `Optional[str]` | `None` | 团队中的角色 |
| `team_id` | `Optional[str]` | `None` | 所属团队 ID |
| `workflow_id` | `Optional[str]` | `None` | 所属工作流 ID |
| `compress_tool_results` | `bool` | `False` | 压缩工具结果 |
| `debug_mode` | `bool` | `False` | 调试模式 |
| `telemetry` | `bool` | `True` | 遥测 |
| `followups` | `bool` | `False` | 自动生成后续问题 |

## 核心运行流程

```
Agent.run() / Agent.arun()
  │
  ├─ 1. _init: 初始化 session_id, run_id, 加载 session
  ├─ 2. _messages: 构建系统消息 + 用户消息 + 历史 + 知识上下文
  ├─ 3. _managers: 运行 pre_hooks (Guardrails, Evals)
  ├─ 4. _run: 核心循环
  │     ├─ 调用 model.generate() / model.agenerate()
  │     ├─ 解析工具调用 → 执行工具 → 注入结果
  │     ├─ 重复直到无工具调用或达到限制
  │     └─ 处理 reasoning 循环 (如果启用)
  ├─ 5. _tools: 处理工具结果存储
  ├─ 6. _session: 保存 session 到 DB
  ├─ 7. _managers: 运行 post_hooks
  └─ 8. 返回 RunOutput
```

## 关键设计模式

1. **dataclass(init=False)**: 字段声明与构造分离，支持复杂的初始化逻辑
2. **Manager 模式**: MemoryManager, CultureManager, ReasoningManager, CompressionManager 各司其职
3. **Protocol 接口**: KnowledgeProtocol 定义知识源契约
4. **Callable Factory**: tools 和 knowledge 支持运行时工厂函数
5. **Hook 链**: pre_hooks / post_hooks 支持 Guardrail 和 Eval 作为一等公民
6. **Fallback 链**: 主模型 → fallback_models → fallback_config 错误路由

## 与 system-v 的映射

| agno 概念 | system-v (Rust) 映射 |
|-----------|---------------------|
| Agent dataclass | `Agent` struct |
| Model trait | `rig-core::CompletionModel` |
| KnowledgeProtocol | `KnowledgeStore` trait |
| MemoryManager | `MemoryManager` struct |
| Tools / Toolkit | `Tool` trait + `ToolRegistry` |
| RunOutput | `AgentResponse` |
| Session | `Session` struct + DB persistence |
| Hooks | `pre_hooks` / `post_hooks` Vec of closures |
