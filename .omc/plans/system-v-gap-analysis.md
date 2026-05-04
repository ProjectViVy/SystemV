# system-v 全量重写差距分析

## Context

system-v 是 agno Python AI agent framework 的 Rust 重写。Phase 1 已完成基础框架搭建（3,902 行代码，89 个测试），但与 agno 的完整功能集相比差距巨大。agno 实际规模为 303,196 行 Python 代码，34 个顶级模块，42 个模型提供商，141 个工具，18 个向量数据库，13 个存储后端。

## 现状总结

| 维度 | agno | system-v | 差距 |
|------|------|----------|------|
| 代码量 | 303,196 行 | 3,902 行 | ~78x |
| 顶级模块 | 34 个 | 4 个 crate | 30 个缺失 |
| 模型提供商 | 42 个 | 0 个（仅 rig-core wrapper） | 完全缺失 |
| 工具集成 | 141 个 | 0 个（仅有 Tool trait） | 完全缺失 |
| 向量数据库 | 18 个后端 | 1 个（InMemory）+ 2 桩 | 严重不足 |
| 存储后端 | 13 个 | 0 个（仅 InMemory） | 完全缺失 |
| Agent 类 | ~95 配置字段 | 无 Agent 结构体 | 完全缺失 |
| Agent 适配器 | Claude/DSPy/LangGraph | 无 | 完全缺失 |
| AgentOS | FastAPI 应用服务器 | 无 | 完全缺失 |
| Team 编排 | 4 种模式 + 任务系统 | 枚举定义，无执行逻辑 | 严重不足 |
| Workflow | Step/Condition/Loop/Parallel/Router/CEL | 仅拓扑排序 | 严重不足 |
| 知识系统 | Loader/Chunker/Embedder/Reranker/Reader | 基础 Loader + Chunker | 不足 |
| 记忆系统 | MemoryManager + 策略 | 基础 InMemory | 不足 |
| 会话系统 | 多后端 + 摘要 | InMemory only | 不足 |
| 调度器 | Cron + 轮询 | 无 | 完全缺失 |
| 审批系统 | HITL + 确认流 | 无 | 完全缺失 |
| Skills | 结构化技能系统 | 无 | 完全缺失 |
| Learning | LearningMachine (6 存储) | 无 | 完全缺失 |
| Context | 多后端上下文提供者 | 无 | 完全缺失 |
| Culture | 文化知识管理 | 无 | 完全缺失 |
| A2A | Agent-to-Agent 协议 | 无 | 完全缺失 |
| Registry | 对象注册表 | 无 | 完全缺失 |
| Factory | 配置驱动创建 | 无 | 完全缺失 |
| Filters | 搜索过滤 DSL | 无 | 完全缺失 |
| Media | 多媒体类型 | 无 | 完全缺失 |
| Exceptions | 完整异常层次 | 基础错误类型 | 不足 |
| Metrics | 会话/消息/工具指标 | 基础 TokenUsage | 不足 |
| 评估 | 完整 Eval 框架 | 基础 TestCase/Benchmark | 不足 |
| 追踪 | OpenTelemetry 集成 | 自定义 Span/Trace | 不足 |
| Utils | 50+ 工具模块 | 无 | 完全缺失 |
| API | FastAPI 应用服务器 | 无 | 完全缺失 |
| Client | Python SDK 客户端 | 无 | 完全缺失 |
| Cloud | AWS/S3 集成 | 无 | 完全缺失 |
| Integrations | Discord/Slack 等 | 无 | 完全缺失 |

---

## 新增发现的模块（Phase 1 核对时遗漏）

以下 5 个模块在最初的差距分析中完全遗漏，现已补充到项目看板：

### 1. `utils/` — 50+ 工具模块
agno 的 `utils/` 包含大量通用工具函数：
- 字符串处理、JSON 操作、日期时间
- 文件 I/O、路径处理、序列化
- 网络工具、重试逻辑、速率限制
- 日志、配置解析、验证

### 2. `api/` — FastAPI 应用服务器
agno 的 `api/` 是完整的 REST/WebSocket 服务器：
- Agent/Team/Workflow 生命周期 API
- Session/Memory/Knowledge CRUD
- Eval/Trace/Schedule/Approval 管理
- WebSocket streaming
- JWT 认证

### 3. `client/` — Python SDK 客户端
agno 的 `client/` 是 AgentOS 的客户端 SDK：
- Agent/Team/Workflow 远程调用
- Session/Memory 远程管理
- 异步支持

### 4. `cloud/` — AWS/S3 集成
agno 的 `cloud/` 提供云存储集成：
- S3 文件读写
- GCS 支持
- Azure Blob 支持

### 5. `integrations/` — 外部平台集成
agno 的 `integrations/` 提供平台级集成：
- Discord 机器人
- Slack 机器人
- Telegram 机器人
- WhatsApp 集成

---

## 差距详细分析

### 1. Agent 核心（完全缺失） — 最高优先级

agno 的 `Agent` 是整个框架的核心，拥有 ~95 个配置字段：

**system-v 缺失的关键功能：**
- `Agent` 结构体（当前完全没有）
- Agent 生命周期管理（init → run → response）
- System message 构建（description, instructions, expected_output, additional_context）
- User message 构建（dependencies, session_state, knowledge context）
- 历史消息管理（add_history_to_context, num_history_runs）
- 响应模型（input_schema, output_schema, parser_model, output_model）
- 重试机制（retries, delay_between_retries, exponential_backoff）
- 多媒体支持（Audio, Image, Video, File）
- Streaming 响应（RunOutputEvent 流）
- CLI 支持（_cli.py）
- 默认工具（read_chat_history, search_knowledge, update_knowledge）

**需要实现：**
```
crates/system-v-core/src/agent/mod.rs  — Agent 结构体 + 配置
crates/system-v-core/src/agent/run.rs  — 执行循环
crates/system-v-core/src/agent/response.rs — 响应处理
crates/system-v-core/src/agent/context.rs — 上下文构建
```

### 2. 模型提供商（完全缺失） — 最高优先级

agno 支持 42 个模型提供商，每个都有独立的实现：

**agno 完整提供商列表（42个）：**
1. OpenAI (GPT-4o, Responses API)
2. Anthropic (Claude)
3. Google (Gemini)
4. Google Vertex AI
5. Azure OpenAI
6. AWS Bedrock
7. Mistral
8. Cohere
9. Groq
10. DeepSeek
11. Fireworks
12. Together
13. Ollama
14. LMStudio
15. vLLM
16. Llama.cpp
17. HuggingFace
18. IBM WatsonX
19. NVIDIA
20. DeepInfra
21. SambaNova
22. Perplexity
23. OpenRouter
24. Portkey
25. Moonshot
26. Cerebras
27. DashScope
28. Nebius
29. SiliconFlow
30. InternLM
31. Nexus
32. LangDB
33. LiteLLM
34. Requesty
35. AIMLAPI
36. CometAPI
37. N1N
38. NeoSantara
39. Meta Llama
40. Vercel
41. xAI (Grok)
42. Anthropic (Claude) [已含]

**system-v 现状：** 仅通过 rig-core wrapper 支持动态分发，但没有直接的提供商实现。

**需要实现（按优先级）：**
```
crates/system-v-models/src/openai/mod.rs     — OpenAI (GPT-4o, etc.)
crates/system-v-models/src/anthropic/mod.rs  — Claude
crates/system-v-models/src/google/mod.rs     — Gemini
crates/system-v-models/src/aws/mod.rs        — Bedrock
crates/system-v-models/src/ollama/mod.rs     — 本地模型
crates/system-v-models/src/groq/mod.rs       — Groq
crates/system-v-models/src/mistral/mod.rs    — Mistral
crates/system-v-models/src/deepseek/mod.rs   — DeepSeek
crates/system-v-models/src/fireworks/mod.rs  — Fireworks
crates/system-v-models/src/together/mod.rs   — Together
crates/system-v-models/src/nvidia/mod.rs     — NVIDIA
crates/system-v-models/src/vertexai/mod.rs   — Vertex AI
crates/system-v-models/src/azure/mod.rs      — Azure OpenAI
crates/system-v-models/src/cohere/mod.rs     — Cohere
crates/system-v-models/src/xai/mod.rs        — xAI (Grok)
```

### 3. 工具集成（完全缺失） — 高优先级

agno 有 141 个工具集成，system-v 只有 Tool trait。

**agno 的工具分类（141个）：**

**搜索与Web（15个）：** websearch, bravesearch, duckduckgo, serper, serpapi, tavily, exa, searxng, linkup, jina, llms_txt, perplexity, baidusearch, valyu, openweather

**爬虫与抓取（12个）：** firecrawl, crawl4ai, newspaper, newspaper4k, trafilatura, spider, brightdata, oxylabs, apify, scrapegraph, agentql, docling

**文件与代码（10个）：** file, file_generation, python, shell, coding, workspace, local_file_system, csv_toolkit, pandas, duckdb

**数据库（4个）：** sql, postgres, redshift, neo4j

**通信（10个）：** email, gmail, aws_ses, resend, slack, discord, telegram, whatsapp, twilio, webex

**项目管理（8个）：** notion, clickup, linear, trello, todoist, jira, confluence, bitbucket

**Google 套件（7个）：** google_calendar, google_drive, google_maps, google_slides, google_sheets, google_bigquery, gmail

**云与DevOps（6个）：** github, gitlab, docker, aws_lambda, daytona, e2b

**媒体与创意（12个）：** dalle, fal, replicate, giphy, unsplash, cartesia, eleven_labs, desi_vocal, lumalab, mlx_transcribe, moviepy_video, opencv

**金融（4个）：** yfinance, financial_datasets, openbb, evm

**社交（5个）：** reddit, x, youtube, spotify, hackernews

**AI/ML（5个）：** openai, models_labs, azure_openai, gemini, groq

**MCP（3个）：** mcp, multi_mcp, mcp_toolbox

**知识与记忆（4个）：** knowledge, memory, mem0, zep

**调度（2个）：** scheduler, sleep

**其他（15个）：** calculator, webbrowser, website, webtools, wikipedia, arxiv, pubmed, visualization, shopify, salesforce, zendesk, calcom, brandfetch, user_control_flow, user_feedback

**MCP 工具（21个）：** brave_search, filesystem, github, gitlab, google_maps, postgres, redis, puppeteer, slack, sentry, linear, notion, memory, discord, resend, supabase, exa, tavily, filesystem_extended, fetch, time

**需要实现（按优先级）：**
```
crates/system-v-tools/src/web/search.rs     — Web 搜索
crates/system-v-tools/src/code/python.rs    — Python 执行
crates/system-v-tools/src/code/shell.rs     — Shell 执行
crates/system-v-tools/src/file/mod.rs       — 文件操作
crates/system-v-tools/src/github/mod.rs     — GitHub API
crates/system-v-tools/src/sql/mod.rs        — SQL 查询
crates/system-v-tools/src/slack/mod.rs      — Slack
... 至少 20 个常用工具
```

### 4. 存储后端（完全缺失） — 高优先级

agno 有 13 个存储后端，system-v 只有 InMemory。

**agno 完整存储后端（13个）：**
1. SQLite
2. PostgreSQL
3. Async PostgreSQL
4. MySQL
5. MongoDB
6. Redis
7. JSON file
8. In-Memory
9. DynamoDB
10. Firestore
11. GCS JSON
12. SingleStore
13. SurrealDB

**agno DB 表（16个）：**
agno_sessions, agno_memories, agno_culture, agno_metrics, agno_eval_runs, agno_knowledge, agno_traces, agno_spans, agno_schema_versions, agno_components, agno_component_configs, agno_component_links, agno_learnings, agno_schedules, agno_schedule_runs, agno_approvals

**需要实现：**
```
crates/system-v-persistence/src/session/sqlite.rs    — SQLite
crates/system-v-persistence/src/session/postgres.rs  — PostgreSQL
crates/system-v-persistence/src/session/redis.rs     — Redis
crates/system-v-persistence/src/memory/sqlite.rs     — SQLite 记忆
crates/system-v-persistence/src/memory/postgres.rs   — PostgreSQL 记忆
```

### 5. 向量数据库（严重不足） — 高优先级

agno 有 18 个向量数据库后端，system-v 只有 InMemory + 2 个桩。

**agno 完整向量数据库（18个）：**
1. PgVector (PostgreSQL)
2. Chroma
3. Qdrant
4. Pinecone
5. Weaviate
6. Milvus
7. LanceDB
8. Redis
9. MongoDB
10. Cassandra
11. ClickHouse
12. Couchbase
13. SingleStore
14. SurrealDB
15. Upstash
16. LangChain DB
17. LlamaIndex
18. LightRAG

**需要实现：**
```
crates/system-v-knowledge/src/vectordb/pgvector.rs   — pgvector
crates/system-v-knowledge/src/vectordb/qdrant.rs     — Qdrant（实现桩）
crates/system-v-knowledge/src/vectordb/pinecone.rs   — Pinecone（实现桩）
crates/system-v-knowledge/src/vectordb/redis.rs      — Redis
crates/system-v-knowledge/src/vectordb/chroma.rs     — Chroma
crates/system-v-knowledge/src/vectordb/milvus.rs     — Milvus
```

### 6. 知识系统（不足） — 中优先级

agno 的知识系统比 system-v 丰富得多：

**agno 完整知识组件：**

**Embedder（19个）：** OpenAI, Azure OpenAI, Google, Cohere, Ollama, HuggingFace, Jina, Mistral, Together, Fireworks, Nebius, vLLM, FastEmbed, SentenceTransformer, VoyageAI, AWS Bedrock, LangDB, OpenAI-Like

**Reranker（5个）：** Cohere, Infinity, SentenceTransformer, AWS Bedrock

**Reader（20+个）：** PDF, DOCX, PPTX, CSV, Excel, JSON, Markdown, Text, Arxiv, Website, YouTube, Wikipedia, LLMs.txt, S3, Firecrawl, Tavily, Docling, Web Search, Field-Labeled CSV

**Chunking（8个）：** Fixed, Recursive, Semantic, Markdown, Document, Code, Agentic, Row

**Loader（6个）：** S3, Azure Blob, GCS, GitHub, SharePoint

**需要实现：**
```
crates/system-v-knowledge/src/embedder/mod.rs        — Embedder trait + 实现
crates/system-v-knowledge/src/embedder/openai.rs     — OpenAI embeddings
crates/system-v-knowledge/src/reranker/mod.rs        — Reranker trait + 实现
crates/system-v-knowledge/src/loaders/s3.rs          — S3 loader
crates/system-v-knowledge/src/loaders/gcs.rs         — GCS loader
crates/system-v-knowledge/src/chunking/recursive.rs  — 递归分块
crates/system-v-knowledge/src/chunking/semantic.rs   — 语义分块
crates/system-v-knowledge/src/chunking/markdown.rs   — Markdown 分块
```

### 7. Team 编排（严重不足） — 中优先级

agno 的 Team 有完整的执行逻辑：

**缺失功能：**
- Coordinate 模式（Leader 挑选成员、分配任务、综合响应）
- Route 模式（Leader 路由到专家，直接返回专家响应）
- Broadcast 模式（同时委派给所有成员）
- Tasks 模式（自主任务分解，共享任务列表，循环直到完成）
- 任务系统（task.py, _task_tools.py）
- Team 存储（_storage.py）
- Team 会话（_session.py）
- Team 运行管理（_run.py）

**需要实现：**
```
crates/system-v-orchestration/src/team/coordinator.rs — Coordinate 模式
crates/system-v-orchestration/src/team/router.rs      — Route 模式
crates/system-v-orchestration/src/team/broadcaster.rs — Broadcast 模式
crates/system-v-orchestration/src/team/task_manager.rs — Tasks 模式
crates/system-v-orchestration/src/team/runner.rs      — Team 执行引擎
```

### 8. Workflow（严重不足） — 中优先级

agno 的 Workflow 有丰富的步骤类型：

**缺失功能：**
- Step 执行引擎（当前只记录结果，不执行）
- Condition 步骤（条件分支）
- Loop 步骤（循环执行）
- Parallel 步骤（并行执行）
- Router 步骤（基于条件路由）
- Agent 步骤（调用 Agent）
- Steps 步骤（顺序子步骤）
- Workflow 工厂（factory.py）
- Workflow 运行管理（run.py）
- Workflow 会话（session.py）
- Decorators（decorators.py）
- HITL（Human-in-the-Loop）确认

**需要实现：**
```
crates/system-v-orchestration/src/workflow/engine.rs    — 执行引擎
crates/system-v-orchestration/src/workflow/condition.rs — 条件步骤
crates/system-v-orchestration/src/workflow/loop.rs      — 循环步骤
crates/system-v-orchestration/src/workflow/parallel.rs  — 并行步骤
crates/system-v-orchestration/src/workflow/router.rs    — 路由步骤
crates/system-v-orchestration/src/workflow/agent_step.rs — Agent 步骤
crates/system-v-orchestration/src/workflow/hitl.rs      — HITL 确认
```

### 9. Utils 工具库（完全缺失） — 中优先级

agno 的 `utils/` 包含 50+ 通用工具模块：

**缺失功能：**
- 字符串处理工具（slugify, truncate, sanitize）
- JSON 操作（merge, diff, patch, validate）
- 日期时间工具（format, parse, timezone）
- 文件 I/O 工具（read, write, watch, tail）
- 路径处理（resolve, normalize, glob）
- 网络工具（http client, rate limit, retry）
- 日志工具（structured logging, log levels）
- 配置解析（YAML, TOML, env vars）
- 验证工具（schema validation, type checking）
- 序列化工具（msgpack, protobuf, avro）

**需要实现：**
```
crates/system-v-core/src/utils/mod.rs        — 工具入口
crates/system-v-core/src/utils/string.rs     — 字符串工具
crates/system-v-core/src/utils/json.rs       — JSON 工具
crates/system-v-core/src/utils/datetime.rs   — 日期时间
crates/system-v-core/src/utils/io.rs         — 文件 I/O
crates/system-v-core/src/utils/network.rs    — 网络工具
crates/system-v-core/src/utils/config.rs     — 配置解析
crates/system-v-core/src/utils/validation.rs — 验证工具
```

### 10. API 应用服务器（完全缺失） — 低优先级

agno 的 `api/` 是完整的 REST/WebSocket 服务器：

**缺失功能：**
- Agent/Team/Workflow 生命周期 API
- Session/Memory/Knowledge CRUD
- Eval/Trace/Schedule/Approval 管理
- WebSocket streaming
- JWT 认证
- MCP 服务器集成

**需要实现：**
```
crates/system-v-server/src/app.rs        — 主应用
crates/system-v-server/src/router/       — API 路由
crates/system-v-server/src/auth/         — 认证
crates/system-v-server/src/ws/           — WebSocket
```

### 11. Client SDK（完全缺失） — 低优先级

agno 的 `client/` 是 AgentOS 的客户端 SDK：

**缺失功能：**
- Agent/Team/Workflow 远程调用
- Session/Memory 远程管理
- 异步支持
- 重试和错误处理

**需要实现：**
```
crates/system-v-client/src/lib.rs        — 客户端入口
crates/system-v-client/src/agent.rs      — Agent 客户端
crates/system-v-client/src/team.rs       — Team 客户端
crates/system-v-client/src/workflow.rs   — Workflow 客户端
```

### 12. Cloud 集成（完全缺失） — 低优先级

agno 的 `cloud/` 提供云存储集成：

**缺失功能：**
- S3 文件读写
- GCS 支持
- Azure Blob 支持

**需要实现：**
```
crates/system-v-cloud/src/s3.rs          — S3 集成
crates/system-v-cloud/src/gcs.rs         — GCS 集成
crates/system-v-cloud/src/azure.rs       — Azure Blob
```

### 13. Integrations 平台集成（完全缺失） — 低优先级

agno 的 `integrations/` 提供平台级集成：

**缺失功能：**
- Discord 机器人
- Slack 机器人
- Telegram 机器人
- WhatsApp 集成

**需要实现：**
```
crates/system-v-integrations/src/discord.rs   — Discord 机器人
crates/system-v-integrations/src/slack.rs     — Slack 机器人
crates/system-v-integrations/src/telegram.rs  — Telegram 机器人
crates/system-v-integrations/src/whatsapp.rs  — WhatsApp 集成
```

### 14. 调度器（完全缺失） — 中优先级

agno 有完整的调度系统：

**缺失功能：**
- Cron 调度（cron.py）
- 调度管理器（manager.py）
- 调度执行器（executor.py）
- 调度轮询器（poller.py）
- CLI 管理（cli.py）

**需要实现：**
```
crates/system-v-scheduler/src/cron.rs     — Cron 解析
crates/system-v-scheduler/src/manager.rs  — 调度管理
crates/system-v-scheduler/src/executor.rs — 调度执行
```

### 15. 审批系统（完全缺失） — 低优先级

agno 有 HITL（Human-in-the-Loop）审批系统：

**缺失功能：**
- 审批装饰器（decorator.py）
- 审批类型（types.py）
- 审批工作流

**需要实现：**
```
crates/system-v-core/src/approval/mod.rs  — 审批系统
```

### 16. Skills 系统（完全缺失） — 低优先级

agno 有结构化的技能系统：

**缺失功能：**
- 技能定义（skill.py）
- Agent 技能（agent_skills.py）
- 技能加载器（loaders/）
- 技能验证器（validator.py）

**需要实现：**
```
crates/system-v-core/src/skills/mod.rs    — Skill trait
crates/system-v-core/src/skills/loader.rs — 技能加载
```

### 17. Learning 系统（完全缺失） — 低优先级

agno 有统一的学习能力：

**缺失功能：**
- LearningMachine
- 学习策略
- 6 种存储类型（UserProfile, UserMemory, SessionContext, EntityMemory, LearnedKnowledge, DecisionLog）

**需要实现：**
```
crates/system-v-core/src/learn/mod.rs — Learning 系统
```

### 18. Run 管理（完全缺失） — 中优先级

agno 有完整的运行管理：

**缺失功能：**
- RunContext
- RunOutput / RunOutputEvent
- RunStatus
- Cancellation management
- Run requirements

**需要实现：**
```
crates/system-v-core/src/run/mod.rs       — Run 管理
crates/system-v-core/src/run/context.rs   — RunContext
crates/system-v-core/src/run/output.rs    — RunOutput
crates/system-v-core/src/run/cancel.rs    — 取消管理
```

### 19. Session 系统（不足） — 中优先级

agno 的 Session 系统比 system-v 丰富得多：

**缺失功能：**
- AgentSession / TeamSession / WorkflowSession
- SessionSummary / SessionSummaryManager
- Session state 管理
- Session search
- 多后端存储

**需要实现：**
```
crates/system-v-persistence/src/session/summary.rs  — 会话摘要
crates/system-v-persistence/src/session/state.rs    — 会话状态
crates/system-v-persistence/src/session/search.rs   — 会话搜索
```

### 20. Memory 系统（不足） — 中优先级

agno 的 Memory 系统更丰富：

**缺失功能：**
- MemoryManager（统一管理）
- 记忆策略（strategies/）
- 用户记忆 vs 会话记忆
- 嵌入式记忆搜索
- 记忆更新/删除策略

**需要实现：**
```
crates/system-v-persistence/src/memory/manager.rs    — MemoryManager
crates/system-v-persistence/src/memory/strategies/   — 记忆策略
crates/system-v-persistence/src/memory/embedded.rs   — 嵌入式搜索
```

### 21. Compression（不足） — 低优先级

agno 有 CompressionManager，system-v 只有策略 trait。

**需要实现：**
```
crates/system-v-core/src/compression/manager.rs — CompressionManager
```

### 22. Context 管理（完全缺失） — 中优先级

agno 有完整的上下文管理：

**缺失功能：**
- ContextProvider 基类（query/aquery, status/astatus, update/aupdate）
- ContextMode（default, agent, tools）
- 8 个后端：Database, FileSystem, GoogleDrive, MCP, Slack, Web, Wiki, Workspace

**需要实现：**
```
crates/system-v-core/src/context/mod.rs      — ContextProvider trait
crates/system-v-core/src/context/fs.rs       — 文件系统
crates/system-v-core/src/context/db.rs       — 数据库
crates/system-v-core/src/context/mcp.rs      — MCP
crates/system-v-core/src/context/web.rs      — Web
```

### 23. Agent 适配器（完全缺失） — 低优先级

agno 支持外部 Agent 框架适配：

**缺失功能：**
- BaseExternalAgent 基类
- Claude Agent SDK 适配器
- DSPy 适配器
- LangGraph 适配器

**需要实现：**
```
crates/system-v-core/src/agents/base.rs      — BaseExternalAgent
crates/system-v-core/src/agents/claude.rs    — Claude SDK 适配
crates/system-v-core/src/agents/langgraph.rs — LangGraph 适配
```

### 24. Culture 文化知识（完全缺失） — 低优先级

agno 有实验性的文化知识管理：

**缺失功能：**
- CultureManager
- 文化知识 CRUD
- LLM 驱动的知识捕获

**需要实现：**
```
crates/system-v-core/src/culture/mod.rs — CultureManager
```

### 25. A2A 协议（完全缺失） — 低优先级

agno 支持 Google Agent-to-Agent 协议：

**缺失功能：**
- A2A 客户端
- A2A 服务器
- A2A 协议模式

**需要实现：**
```
crates/system-v-core/src/a2a/mod.rs — A2A 协议
```

### 26. Registry 对象注册表（完全缺失） — 低优先级

agno 有中央对象注册表用于序列化/反序列化：

**缺失功能：**
- Registry 管理非序列化对象
- 工具、模型、数据库、向量数据库、模式、函数、Agent、Team 注册
- 工作流重新水化支持

**需要实现：**
```
crates/system-v-core/src/registry/mod.rs — Registry
```

### 27. Factory 工厂模式（完全缺失） — 低优先级

agno 使用工厂模式进行配置驱动创建：

**缺失功能：**
- BaseFactory
- AgentFactory
- TeamFactory
- WorkflowFactory
- RequestContext / TrustedContext

**需要实现：**
```
crates/system-v-core/src/factory/mod.rs — Factory trait
```

### 28. Filters 搜索过滤 DSL（完全缺失） — 低优先级

agno 有完整的搜索过滤表达式 DSL：

**缺失功能：**
- FilterExpr 基类
- EQ, NEQ, GT, GTE, LT, LTE, IN, CONTAINS, STARTSWITH
- AND, OR, NOT 逻辑运算符
- 运算符重载（|, &, ~）

**需要实现：**
```
crates/system-v-core/src/filters/mod.rs — FilterExpr DSL
```

### 29. Media 多媒体类型（完全缺失） — 低优先级

agno 支持多媒体输入/输出：

**缺失功能：**
- Image 数据类
- Audio 数据类
- Video 数据类
- File 数据类

**需要实现：**
```
crates/system-v-core/src/media/mod.rs — Image, Audio, Video, File
```

### 30. Exceptions 异常层次（不足） — 低优先级

agno 有完整的异常层次：

**缺失功能：**
- AgentRunException
- RetryAgentRun
- StopAgentRun
- RunCancelledException
- AgnoError
- ModelProviderError
- ModelRateLimitError
- ContextWindowExceededError
- ModelAuthenticationError
- EvalError
- InputCheckError / OutputCheckError
- CheckTrigger enum

**需要实现：**
```
crates/system-v-core/src/error/mod.rs — 完整异常层次
```

### 31. Metrics 指标系统（不足） — 低优先级

agno 有丰富的指标系统：

**缺失功能：**
- SessionMetrics
- MessageMetrics
- ToolCallMetrics
- RunMetrics
- ModelType enum

**需要实现：**
```
crates/system-v-core/src/metrics/mod.rs — 指标系统
```

---

## 实施计划

### Phase 2: Agent 核心 + 模型提供商（最高优先级）

**目标：** 实现可用的 Agent 和主要模型提供商

1. **Agent 结构体** — 核心配置、生命周期、执行循环
2. **OpenAI 提供商** — 最常用的模型
3. **Anthropic 提供商** — Claude 模型
4. **Google 提供商** — Gemini 模型
5. **Run 管理** — RunContext, RunOutput, 取消

**验收标准：**
- Agent 可以使用 OpenAI/Anthropic/Google 模型执行对话
- Agent 支持工具调用
- Agent 支持 streaming 响应
- 至少 50 个新测试

### Phase 3: 工具集成 + 存储后端（高优先级）

**目标：** 实现常用工具和持久化存储

1. **Web 搜索工具** — bravesearch, duckduckgo, tavily
2. **代码工具** — python, shell
3. **文件工具** — file, csv
4. **GitHub 工具** — github API
5. **SQLite 存储** — 会话和记忆持久化
6. **PostgreSQL 存储** — 生产级存储
7. **Redis 存储** — 缓存和会话

**验收标准：**
- 至少 10 个工具可用
- Agent 可以使用工具执行任务
- 会话和记忆可以持久化到 SQLite/PostgreSQL
- 至少 40 个新测试

### Phase 4: 知识系统增强（高优先级）

**目标：** 完善 RAG 管道

1. **Embedder 系统** — OpenAI, Cohere, 本地模型
2. **Reranker 系统** — Cohere, 本地模型
3. **更多 Loader** — S3, GCS, GitHub
4. **更多 Chunker** — recursive, semantic, markdown
5. **向量数据库** — pgvector, qdrant, redis

**验收标准：**
- 完整的 RAG 管道：Load → Chunk → Embed → Store → Query → Rerank
- 至少 5 个向量数据库后端可用
- 至少 30 个新测试

### Phase 5: 编排系统（中优先级）

**目标：** 完善 Team 和 Workflow

1. **Team 执行引擎** — Coordinate, Route, Broadcast, Tasks 模式
2. **Workflow 执行引擎** — Condition, Loop, Parallel, Router 步骤
3. **HITL 确认** — 人工审批流程
4. **任务系统** — 任务分解和跟踪

**验收标准：**
- Team 可以使用 4 种模式编排 Agent
- Workflow 可以执行复杂的 DAG
- 支持 HITL 确认
- 至少 30 个新测试

### Phase 6: 调度 + 审批 + Skills（中优先级）

**目标：** 补充辅助系统

1. **调度器** — Cron 调度
2. **审批系统** — HITL 审批
3. **Skills 系统** — 结构化技能
4. **Learning 系统** — 统一学习

**验收标准：**
- Agent 可以定时执行
- 支持人工审批流程
- 至少 20 个新测试

### Phase 7: 更多提供商 + 工具（低优先级）

**目标：** 扩展生态

1. **更多模型提供商** — groq, mistral, deepseek, ollama, etc.
2. **更多工具** — slack, discord, notion, linear, etc.
3. **更多存储** — mongo, dynamo, firestore, etc.
4. **更多向量数据库** — milvus, chroma, lancedb, etc.

**验收标准：**
- 至少 20 个模型提供商
- 至少 30 个工具
- 至少 10 个存储后端
- 至少 10 个向量数据库

### Phase 8: AgentOS + 高级功能（低优先级）

**目标：** 应用服务器和高级功能

1. **AgentOS** — FastAPI 风格的应用服务器（axum）
2. **REST API** — agents, teams, workflows, sessions, memory, knowledge
3. **WebSocket** — 实时 streaming
4. **A2A 协议** — Agent-to-Agent 通信
5. **Context 提供者** — fs, db, mcp, web
6. **Culture** — 文化知识管理
7. **Registry** — 对象注册表
8. **Factory** — 配置驱动创建
9. **Filters** — 搜索过滤 DSL
10. **Media** — 多媒体类型

### Phase 9: Utils + Client + Cloud + Integrations（低优先级）

**目标：** 补充通用工具和平台集成

1. **Utils** — 50+ 通用工具模块
2. **Client SDK** — AgentOS 客户端
3. **Cloud** — AWS/S3/GCS/Azure 集成
4. **Integrations** — Discord/Slack/Telegram/WhatsApp

**验收标准：**
- Utils 覆盖常见操作
- Client 可以远程调用 AgentOS
- Cloud 集成可用
- 至少 2 个平台集成可用

### Phase 10: Polish + 发布（低优先级）

**目标：** 准备 v1.0 发布

1. **文档** — API 文档、指南、示例
2. **性能优化** — 基准测试、性能分析
3. **CLI** — 命令行工具
4. **发布** — crates.io

---

## 验证方法

每个 Phase 完成后：
1. `cargo test --workspace` — 所有测试通过
2. `cargo build --workspace` — 无编译错误
3. `cargo clippy --workspace` — 无警告
4. 示例可以运行
5. 与 agno 的功能对比表更新

---

## agno 架构模式（system-v 应遵循）

1. **Dataclass-first 设计** — Agent, Team, Workflow, Step, Task 都是 dataclass（Rust 中用 struct）
2. **Protocol-based 多态** — AgentProtocol, KnowledgeProtocol 用于鸭子类型（Rust 中用 trait）
3. **ABC 用于扩展点** — Model, VectorDb, BaseDb, BaseGuardrail, BaseEval, ChunkingStrategy, Embedder（Rust 中用 trait）
4. **双同步/异步** — 每个公共 API 都有同步和异步变体（Rust 中主要用 async）
5. **Toolkit + Function 模型** — 工具要么是 Function（单个可调用），要么是 Toolkit（分组函数）
6. **Manager 模式** — MemoryManager, CultureManager, ReasoningManager, CompressionManager, ScheduleManager
7. **Factory 模式** — AgentFactory, TeamFactory, WorkflowFactory 用于配置驱动创建
8. **Registry** — 中央注册表用于非序列化对象
9. **HITL（Human-in-the-Loop）** — 贯穿工具、工作流和审批
10. **CEL 表达式** — 用于声明式工作流条件
11. **FallbackConfig** — 错误特定的模型回退路由
12. **LearningMachine** — 统一学习，6 种存储类型

---

## agno 完整组件清单

### Guardrails（3个内置 + 自定义）
- OpenAIModerationGuardrail（13 个类别：sexual, harassment, hate, illicit, self-harm, violence）
- PIIDetectionGuardrail（SSN, credit card, email, phone + 自定义模式 + 掩码）
- PromptInjectionGuardrail（18 个默认模式）

### Eval 类型（4个）
- AccuracyEval — LLM-as-judge 准确度评分（1-10）
- AgentAsJudgeEval — 可自定义 agent-as-judge 评估
- PerformanceEval — 运行时和内存基准测试
- ReliabilityEval — 工具调用可靠性检查

### Reasoning 提供商（8个）
- OpenAI, Anthropic, Gemini, DeepSeek, Groq, Ollama, VertexAI, Azure AI Foundry

### 接口（5个）
- A2A — Agent-to-Agent 协议
- AG-UI — Agent-User 接口
- Slack — Slack 机器人
- Telegram — Telegram 机器人
- WhatsApp — WhatsApp 机器人

### 外部 Agent 适配器（3个）
- ClaudeAgent — Claude Agent SDK
- DSPyAgent — DSPy 模块
- LangGraphAgent — LangGraph 图

### Learning 存储（6个）
- UserProfile — 长期结构化用户画像
- UserMemory — 非结构化用户观察
- SessionContext — 当前会话状态/目标/计划
- EntityMemory — 外部实体知识
- LearnedKnowledge — 可复用洞察/模式（向量存储）
- DecisionLog — 决策跟踪

### Media 类型（4个）
- Image — url, filepath, content, format, mime_type, detail
- Video — url, filepath, content, format, mime_type
- Audio — url, filepath, content, format, mime_type, duration
- File — url, filepath, content, filename, mime_type

---

## 风险

1. **范围巨大** — agno 有 303,196 行代码，完全重写需要大量时间
2. **依赖复杂** — 很多工具依赖外部 API 和 SDK
3. **rig-core 限制** — 通过 rig-core wrapper 可能无法访问所有功能
4. **测试覆盖** — 需要大量测试来保证质量
5. **API 设计差异** — Python 和 Rust 的惯用法不同，需要重新设计 API

## 建议

1. **优先实现 Agent 核心** — 这是所有其他功能的基础
2. **先实现 3-5 个主要模型提供商** — OpenAI, Anthropic, Google
3. **先实现 5-10 个常用工具** — 搜索、代码、文件
4. **先实现 SQLite 存储** — 最简单的持久化方案
5. **遵循 agno 架构模式** — Manager, Factory, Registry, Protocol
6. **逐步扩展** — 每个 Phase 增加一批功能
7. **保持与 agno 的 API 兼容性** — 方便用户迁移
