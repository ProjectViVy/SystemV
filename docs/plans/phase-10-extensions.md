# Phase 10: 扩展系统

> 本阶段实现 system-v 的扩展系统，包括 Guardrails、Eval、Reasoning、Context、
> Culture、Skills、A2A、Approval、Compression、Tracing 等。
> 扩展系统是 Agent 能力增强和安全控制的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/guardrails/` — 安全护栏
- `agno/eval/` — 评估系统
- `agno/reasoning/` — 推理系统
- `agno/context/` — 上下文系统
- `agno/culture/` — 文化系统
- `agno/skills/` — 技能系统
- `agno/agents/` — 外部 Agent 适配器

---

## system-v 当前状态

- Phase 1 已完成基础 Guardrails（ContentFilter, LengthLimit）
- Phase 1 已完成基础 Reasoning（ReasoningChain, ChainOfThoughtPrompt）
- Phase 1 已完成基础 Eval（TestCase, BenchmarkSuite）
- Phase 1 已完成基础 Compression（RecentMessages, SummarizeOlder）
- Phase 1 已完成基础 Tracing（Span, Trace, TraceCollector）
- 无增强实现

---

## 详细任务列表

### 10.1 Guardrails 增强

#### 10.1.1 Guardrails 基类

- [ ] `crates/system-v-core/src/guardrails/base.rs` — Guardrail 基类重构

#### 10.1.2 OpenAI Moderation

- [ ] `crates/system-v-core/src/guardrails/openai.rs`
- [ ] 13 个类别检查
- [ ] sexual, harassment, hate, illicit, self-harm, violence

#### 10.1.3 PII 检测

- [ ] `crates/system-v-core/src/guardrails/pii.rs`
- [ ] SSN, credit card, email, phone 检测
- [ ] 自定义模式
- [ ] 掩码支持

#### 10.1.4 Prompt 注入检测

- [ ] `crates/system-v-core/src/guardrails/prompt_injection.rs`
- [ ] 18 个默认模式
- [ ] 自定义模式

---

### 10.2 Eval 增强

#### 10.2.1 Eval 基类

- [ ] `crates/system-v-core/src/eval/base.rs` — Eval 基类重构

#### 10.2.2 Accuracy 评估

- [ ] `crates/system-v-core/src/eval/accuracy.rs`
- [ ] LLM-as-judge 准确度评分（1-10）

#### 10.2.3 AgentAsJudge 评估

- [ ] `crates/system-v-core/src/eval/agent_as_judge.rs`
- [ ] 可自定义 agent-as-judge
- [ ] 数值评分（1-10）
- [ ] 二元 pass/fail

#### 10.2.4 Performance 评估

- [ ] `crates/system-v-core/src/eval/performance.rs`
- [ ] 运行时基准测试
- [ ] 内存使用基准测试
- [ ] avg/min/max/std_dev/median/p95 指标

#### 10.2.5 Reliability 评估

- [ ] `crates/system-v-core/src/eval/reliability.rs`
- [ ] 工具调用可靠性检查
- [ ] passed/failed/additional/missing 工具调用
- [ ] 参数检查

#### 10.2.6 Eval 工具

- [ ] `crates/system-v-core/src/eval/utils.rs` — Eval 工具函数

---

### 10.3 Reasoning 增强

#### 10.3.1 ReasoningManager

- [ ] `crates/system-v-core/src/reasoning/manager.rs` — 统一管理
- [ ] 原生推理模型支持
- [ ] 默认 Chain-of-Thought
- [ ] 流式/非流式支持

#### 10.3.2 提供商特定推理

- [ ] `crates/system-v-core/src/reasoning/openai.rs` — OpenAI 推理
- [ ] `crates/system-v-core/src/reasoning/anthropic.rs` — Anthropic 推理
- [ ] `crates/system-v-core/src/reasoning/gemini.rs` — Gemini 推理
- [ ] `crates/system-v-core/src/reasoning/deepseek.rs` — DeepSeek 推理
- [ ] `crates/system-v-core/src/reasoning/groq.rs` — Groq 推理
- [ ] `crates/system-v-core/src/reasoning/ollama.rs` — Ollama 推理
- [ ] `crates/system-v-core/src/reasoning/vertexai.rs` — VertexAI 推理
- [ ] `crates/system-v-core/src/reasoning/azure_ai_foundry.rs` — Azure AI Foundry 推理

#### 10.3.3 ReasoningStep 增强

- [ ] title, action, result, reasoning 字段
- [ ] NextAction 枚举（CONTINUE, VALIDATE, FINAL_ANSWER, RESET）
- [ ] confidence 置信度

---

### 10.4 Context 系统

#### 10.4.1 ContextProvider

- [ ] `crates/system-v-core/src/context/mod.rs` — ContextProvider trait
- [ ] `crates/system-v-core/src/context/provider.rs` — Provider 基类
- [ ] query() / aquery()
- [ ] status() / astatus()
- [ ] update() / aupdate()
- [ ] ContextMode 枚举（default, agent, tools）
- [ ] Status / Document / Answer 数据类

#### 10.4.2 Context 后端

- [ ] `crates/system-v-core/src/context/fs.rs` — 文件系统
- [ ] `crates/system-v-core/src/context/db.rs` — 数据库
- [ ] `crates/system-v-core/src/context/mcp.rs` — MCP
- [ ] `crates/system-v-core/src/context/web.rs` — Web（Exa, Parallel）
- [ ] `crates/system-v-core/src/context/wiki.rs` — Wiki
- [ ] `crates/system-v-core/src/context/workspace.rs` — Workspace
- [ ] `crates/system-v-core/src/context/gdrive.rs` — Google Drive
- [ ] `crates/system-v-core/src/context/slack.rs` — Slack

#### 10.4.3 Context 工具

- [ ] `crates/system-v-core/src/context/_utils.rs` — Context 工具

---

### 10.5 Culture 系统

- [ ] `crates/system-v-core/src/culture/mod.rs` — 文化知识管理
- [ ] CRUD（add, update, delete, clear）
- [ ] LLM 驱动的知识捕获
- [ ] CulturalKnowledge 数据类

---

### 10.6 Skills 系统

#### 10.6.1 Skill 核心

- [ ] `crates/system-v-core/src/skills/mod.rs` — Skill trait
- [ ] name, description, instructions, scripts, references
- [ ] source_path, metadata, license, compatibility
- [ ] allowed_tools

#### 10.6.2 Skills 管理

- [ ] `crates/system-v-core/src/skills/manager.rs` — Skills 管理器
- [ ] 技能加载
- [ ] 技能注入到 Agent

#### 10.6.3 Skill 加载器

- [ ] `crates/system-v-core/src/skills/loader/mod.rs` — 加载器 trait
- [ ] `crates/system-v-core/src/skills/loader/local.rs` — 本地文件加载
- [ ] SKILL.md 格式支持
- [ ] frontmatter 解析

#### 10.6.4 Skill 验证

- [ ] `crates/system-v-core/src/skills/validator.rs` — 验证器

---

### 10.7 A2A（Agent-to-Agent）

#### 10.7.1 Remote 核心

- [ ] `crates/system-v-core/src/remote/mod.rs` — Remote 基类
- [ ] RemoteAgent — HTTP 调用远程 Agent
- [ ] RemoteTeam — HTTP 调用远程 Team
- [ ] RemoteWorkflow — HTTP 调用远程 Workflow
- [ ] RemoteDb — 数据库代理
- [ ] RemoteKnowledge — 知识代理

#### 10.7.2 A2A 客户端

- [ ] `crates/system-v-client/src/client/a2a/mod.rs` — A2A 协议
- [ ] AgentCard schema
- [ ] A2A 客户端

---

### 10.8 Approval 系统

- [ ] `crates/system-v-core/src/approval/mod.rs` — 审批系统
- [ ] `crates/system-v-core/src/approval/decorator.rs` — @approval 装饰器/宏
- [ ] `crates/system-v-core/src/approval/types.rs` — 审批类型
- [ ] ApprovalType 枚举（required, audit）
- [ ] 工具确认流
- [ ] 工作流确认流
- [ ] 审批记录持久化

---

### 10.9 Compression 增强

- [ ] `crates/system-v-core/src/compression/manager.rs` — 统一管理
- [ ] compress_tool_results 配置
- [ ] compress_tool_results_limit
- [ ] compress_token_limit
- [ ] should_compress() 判断
- [ ] compress() 压缩
- [ ] LLM 驱动压缩

---

### 10.10 Tracing 增强

#### 10.10.1 OpenTelemetry 集成

- [ ] `crates/system-v-core/src/tracing/setup.rs` — OTEL 配置
- [ ] `crates/system-v-core/src/tracing/exporter.rs` — DB 导出器
- [ ] Span 导出到数据库
- [ ] Trace 分组

#### 10.10.2 Trace/Span 增强

- [ ] 完整 Trace 数据模型
- [ ] run/session/user/agent/team/workflow ID
- [ ] error_count
- [ ] 状态跟踪

#### 10.10.3 Tracing Schema

- [ ] `crates/system-v-core/src/tracing/schemas.rs` — Tracing Schema

---

### 10.11 外部 Agent 适配器

#### 10.11.1 BaseExternalAgent

- [ ] `crates/system-v-core/src/agents/mod.rs` — 适配器入口
- [ ] `crates/system-v-core/src/agents/base.rs` — 适配器基类
- [ ] AgentProtocol 实现
- [ ] run 生命周期事件
- [ ] 工具调用事件包装
- [ ] 同步/异步 run/arun/print_response

#### 10.11.2 Claude Agent SDK

- [ ] `crates/system-v-core/src/agents/claude/mod.rs`
- [ ] `crates/system-v-core/src/agents/claude/agent.rs` — Claude Agent 实现
- [ ] allowed/disallowed tools
- [ ] permission modes
- [ ] budget limits
- [ ] MCP servers
- [ ] streaming

#### 10.11.3 LangGraph

- [ ] `crates/system-v-core/src/agents/langgraph/mod.rs`
- [ ] `crates/system-v-core/src/agents/langgraph/agent.rs` — LangGraph 实现
- [ ] `crates/system-v-core/src/agents/langgraph/utils.rs` — 工具
- [ ] LangGraph 图包装
- [ ] 状态管理（get_state_history, get_state, update_state, replay, fork）

#### 10.11.4 DSPy

- [ ] `crates/system-v-core/src/agents/dspy/mod.rs`
- [ ] `crates/system-v-core/src/agents/dspy/agent.rs` — DSPy 实现
- [ ] `crates/system-v-core/src/agents/dspy/utils.rs` — 工具
- [ ] DSPy 模块包装
- [ ] 自定义 LM
- [ ] streaming

---

## 验收标准

- [ ] Guardrails 支持 OpenAI Moderation、PII 检测、Prompt 注入检测
- [ ] Eval 支持 Accuracy、AgentAsJudge、Performance、Reliability 评估
- [ ] Reasoning 支持 8 个提供商的原生推理
- [ ] Context 支持 8 种后端（fs, db, mcp, web, wiki, workspace, gdrive, slack）
- [ ] Culture 支持文化知识管理
- [ ] Skills 支持技能加载和注入
- [ ] A2A 支持远程 Agent/Team/Workflow 调用
- [ ] Approval 支持工具和工作流确认
- [ ] Compression 支持 LLM 驱动压缩
- [ ] Tracing 支持 OpenTelemetry 集成
- [ ] 外部 Agent 适配器支持 Claude、LangGraph、DSPy

---

## 依赖

- Phase 1: 基础设施（基础 Guardrails、Reasoning、Eval、Compression、Tracing）
- Phase 2: 通用类型（错误系统、指标系统）
- Phase 3: Agent 核心（Agent 结构体和运行循环）
- Phase 7: 编排系统（Team/Workflow 集成）

---

## 下一步

进入 Phase 11: API 服务器，实现 AgentOS 应用服务器。
