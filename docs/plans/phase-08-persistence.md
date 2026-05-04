# Phase 8: 持久化系统

> 本阶段实现 system-v 的持久化系统，包括存储后端（13 种）、DB Schema（16 张表）、
> Session 系统、Memory 系统、Learning 系统（6 种存储）。
> 持久化系统是数据持久化和状态管理的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/db/` — 数据库后端
- `agno/session/` — 会话系统
- `agno/memory/` — 记忆系统
- `agno/learn/` — 学习系统

---

## system-v 当前状态

- Phase 1 已完成基础 Memory（InMemory）和 Session（InMemory）
- 无数据库后端
- 无 DB Schema
- 无会话摘要
- 无记忆管理器
- 无学习系统

---

## 详细任务列表

### 8.1 存储后端（13 种）

#### 8.1.1 DB 基类与 Schema

- [ ] `crates/system-v-persistence/src/db/mod.rs` — DB 入口
- [ ] `crates/system-v-persistence/src/db/base.rs` — BaseDb trait
- [ ] SessionType / ComponentType 枚举
- [ ] Schema 版本管理
- [ ] 迁移支持
- [ ] `crates/system-v-persistence/src/db/utils.rs` — DB 工具
- [ ] `crates/system-v-persistence/src/db/filter_converter.rs` — 过滤转换器

#### 8.1.2 DB Schema（16 张表）

- [ ] `crates/system-v-persistence/src/db/schemas/approval.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/culture.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/evals.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/knowledge.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/memory.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/metrics.rs`
- [ ] `crates/system-v-persistence/src/db/schemas/scheduler.rs`

#### 8.1.3 DB 迁移

- [ ] `crates/system-v-persistence/src/db/migrations/v1_to_v2.rs`
- [ ] `crates/system-v-persistence/src/db/migrations/v2_3_0.rs`
- [ ] `crates/system-v-persistence/src/db/migrations/v2_5_0.rs`
- [ ] `crates/system-v-persistence/src/db/migrations/v2_5_6.rs`

#### 8.1.4 SQL 数据库

- [ ] `crates/system-v-persistence/src/db/sqlite.rs` — SQLite（同步，16 张表）
- [ ] `crates/system-v-persistence/src/db/postgres.rs` — PostgreSQL（同步）
- [ ] `crates/system-v-persistence/src/db/async_postgres.rs` — Async PostgreSQL
- [ ] `crates/system-v-persistence/src/db/mysql.rs` — MySQL（同步 + 异步）

#### 8.1.5 NoSQL 与云存储

- [ ] `crates/system-v-persistence/src/db/mongo.rs` — MongoDB（同步 + 异步）
- [ ] `crates/system-v-persistence/src/db/redis.rs` — Redis
- [ ] `crates/system-v-persistence/src/db/dynamo.rs` — DynamoDB
- [ ] `crates/system-v-persistence/src/db/firestore.rs` — Firestore
- [ ] `crates/system-v-persistence/src/db/singlestore.rs` — SingleStore
- [ ] `crates/system-v-persistence/src/db/surrealdb.rs` — SurrealDB

#### 8.1.6 文件与内存存储

- [ ] `crates/system-v-persistence/src/db/json.rs` — JSON 文件
- [ ] `crates/system-v-persistence/src/db/gcs_json.rs` — GCS JSON
- [ ] `crates/system-v-persistence/src/db/in_memory.rs` — In-Memory

---

### 8.2 DB Schema（16 张表）

详细表结构待设计，包括但不限于：
- agents — Agent 配置和状态
- sessions — 会话数据
- runs — 运行记录
- messages — 消息历史
- tools — 工具调用记录
- knowledge — 知识文档
- embeddings — 向量嵌入
- memories — 记忆数据
- metrics — 指标数据
- traces — 追踪数据
- evals — 评估数据
- schedules — 调度数据
- approvals — 审批数据
- cultures — 文化知识
- learnings — 学习数据
- users — 用户数据

---

### 8.3 Session 系统

#### 8.3.1 Session 类型

- [ ] `crates/system-v-persistence/src/session/agent.rs` — AgentSession
- [ ] `crates/system-v-persistence/src/session/team.rs` — TeamSession
- [ ] `crates/system-v-persistence/src/session/workflow.rs` — WorkflowSession

#### 8.3.2 Session 摘要

- [ ] `crates/system-v-persistence/src/session/summary.rs` — SessionSummary
- [ ] SessionSummaryManager
- [ ] LLM 驱动的摘要生成

#### 8.3.3 Session 状态

- [ ] `crates/system-v-persistence/src/session/state.rs` — 状态管理
- [ ] session_state 持久化
- [ ] 状态合并策略

#### 8.3.4 Session 搜索

- [ ] `crates/system-v-persistence/src/session/search.rs` — 历史搜索
- [ ] search_past_sessions
- [ ] num_past_sessions_to_search

---

### 8.4 Memory 系统

#### 8.4.1 MemoryManager

- [ ] `crates/system-v-persistence/src/memory/manager.rs` — 统一管理
- [ ] LLM 驱动的记忆提取
- [ ] CRUD 操作（add, update, delete, clear）
- [ ] 自定义系统消息
- [ ] memory_capture_instructions

#### 8.4.2 记忆策略

- [ ] `crates/system-v-persistence/src/memory/strategies/mod.rs` — 策略 trait
- [ ] `crates/system-v-persistence/src/memory/strategies/base.rs` — 基类
- [ ] `crates/system-v-persistence/src/memory/strategies/summarize.rs` — 摘要策略
- [ ] `crates/system-v-persistence/src/memory/strategies/types.rs` — 策略类型
- [ ] MemoryOptimizationStrategyType
- [ ] MemoryOptimizationStrategyFactory

#### 8.4.3 嵌入式搜索

- [ ] `crates/system-v-persistence/src/memory/embedded.rs` — 向量搜索
- [ ] 语义相似度搜索

---

### 8.5 Learning 系统（6 种存储）

#### 8.5.1 LearningMachine

- [ ] `crates/system-v-core/src/learn/mod.rs` — 核心
- [ ] `crates/system-v-core/src/learn/machine.rs` — LearningMachine 统一编排
- [ ] recall, processing, tool generation, maintenance

#### 8.5.2 Learning 配置

- [ ] `crates/system-v-core/src/learn/config.rs`
- [ ] UserProfileConfig
- [ ] UserMemoryConfig
- [ ] SessionContextConfig
- [ ] EntityMemoryConfig
- [ ] LearnedKnowledgeConfig
- [ ] DecisionLogConfig
- [ ] LearningMode 枚举（ALWAYS, AGENTIC, PROPOSE, HITL）

#### 8.5.3 Learning 存储

- [ ] `crates/system-v-core/src/learn/stores/mod.rs` — LearningStore trait
- [ ] `crates/system-v-core/src/learn/stores/protocol.rs` — 存储协议
- [ ] `crates/system-v-core/src/learn/stores/user_profile.rs` — UserProfileStore
- [ ] `crates/system-v-core/src/learn/stores/user_memory.rs` — UserMemoryStore
- [ ] `crates/system-v-core/src/learn/stores/session_context.rs` — SessionContextStore
- [ ] `crates/system-v-core/src/learn/stores/entity_memory.rs` — EntityMemoryStore
- [ ] `crates/system-v-core/src/learn/stores/learned_knowledge.rs` — LearnedKnowledgeStore
- [ ] `crates/system-v-core/src/learn/stores/decision_log.rs` — DecisionLogStore

#### 8.5.4 Learning Schema

- [ ] `crates/system-v-core/src/learn/schemas.rs` — Learning Schema

#### 8.5.5 Curator

- [ ] `crates/system-v-core/src/learn/curate.rs` — 记忆健康维护

---

## 验收标准

- [ ] SQLite 后端支持完整的 CRUD 操作
- [ ] PostgreSQL 后端支持同步和异步操作
- [ ] DB Schema 支持版本管理和迁移
- [ ] Session 系统支持 Agent/Team/Workflow 三种会话类型
- [ ] Session 摘要可由 LLM 生成
- [ ] Memory 系统支持 LLM 驱动的记忆提取
- [ ] Learning 系统支持 6 种存储类型
- [ ] 所有后端通过集成测试

---

## 依赖

- Phase 1: 基础设施（基础 Memory 和 Session trait）
- Phase 2: 通用类型（过滤器 DSL、指标系统）

---

## 下一步

进入 Phase 9: 调度系统，实现定时任务调度。
