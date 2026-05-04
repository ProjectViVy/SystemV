# Phase 11: API 服务器

> 本阶段实现 system-v 的 AgentOS 应用服务器，包括 REST API、WebSocket、认证、
> 中间件、接口（A2A、AG-UI、Slack、Telegram、WhatsApp）、MCP 服务器。
> API 服务器是生产部署和平台集成的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/app/` — AgentOS 应用服务器

---

## system-v 当前状态

- 无 API 服务器实现

---

## 详细任务列表

### 11.1 AgentOS 核心

- [ ] `crates/system-v-server/src/lib.rs` — 新 crate
- [ ] `crates/system-v-server/src/app.rs` — axum 应用
- [ ] `crates/system-v-server/src/config.rs` — 配置
- [ ] `crates/system-v-server/src/schema.rs` — Schema
- [ ] `crates/system-v-server/src/settings.rs` — 设置
- [ ] `crates/system-v-server/src/utils.rs` — 工具
- [ ] 路由配置
- [ ] 中间件配置

---

### 11.2 REST API 路由

#### 11.2.1 Agent API

- [ ] `crates/system-v-server/src/routers/agents/mod.rs` — Agent API
- [ ] `crates/system-v-server/src/routers/agents/router.rs` — Agent 路由
- [ ] `crates/system-v-server/src/routers/agents/schema.rs` — Agent Schema
- [ ] POST /agents/{agent_id}/run — 运行 Agent
- [ ] POST /agents/{agent_id}/run/stream — 流式运行 Agent
- [ ] GET /agents/{agent_id}/sessions — 获取会话列表
- [ ] GET /agents/{agent_id}/sessions/{session_id} — 获取会话详情

#### 11.2.2 Team API

- [ ] `crates/system-v-server/src/routers/teams/mod.rs` — Team API
- [ ] `crates/system-v-server/src/routers/teams/router.rs` — Team 路由
- [ ] `crates/system-v-server/src/routers/teams/schema.rs` — Team Schema
- [ ] POST /teams/{team_id}/run — 运行 Team
- [ ] POST /teams/{team_id}/run/stream — 流式运行 Team

#### 11.2.3 Workflow API

- [ ] `crates/system-v-server/src/routers/workflows/mod.rs` — Workflow API
- [ ] `crates/system-v-server/src/routers/workflows/router.rs` — Workflow 路由
- [ ] `crates/system-v-server/src/routers/workflows/schema.rs` — Workflow Schema
- [ ] POST /workflows/{workflow_id}/run — 运行 Workflow
- [ ] POST /workflows/{workflow_id}/run/stream — 流式运行 Workflow

#### 11.2.4 Session API

- [ ] `crates/system-v-server/src/routers/sessions/mod.rs` — Session API
- [ ] `crates/system-v-server/src/routers/sessions/session.rs` — Session 路由
- [ ] GET /sessions — 获取会话列表
- [ ] GET /sessions/{session_id} — 获取会话详情
- [ ] DELETE /sessions/{session_id} — 删除会话

#### 11.2.5 Memory API

- [ ] `crates/system-v-server/src/routers/memory/mod.rs` — Memory API
- [ ] `crates/system-v-server/src/routers/memory/memory.rs` — Memory 路由
- [ ] `crates/system-v-server/src/routers/memory/schema.rs` — Memory Schema
- [ ] GET /memories — 获取记忆列表
- [ ] POST /memories — 创建记忆
- [ ] PUT /memories/{memory_id} — 更新记忆
- [ ] DELETE /memories/{memory_id} — 删除记忆

#### 11.2.6 Knowledge API

- [ ] `crates/system-v-server/src/routers/knowledge/mod.rs` — Knowledge API
- [ ] `crates/system-v-server/src/routers/knowledge/knowledge.rs` — Knowledge 路由
- [ ] `crates/system-v-server/src/routers/knowledge/schema.rs` — Knowledge Schema
- [ ] POST /knowledge/load — 加载知识
- [ ] POST /knowledge/search — 搜索知识
- [ ] DELETE /knowledge/{knowledge_id} — 删除知识

#### 11.2.7 Metrics API

- [ ] `crates/system-v-server/src/routers/metrics/mod.rs` — Metrics API
- [ ] `crates/system-v-server/src/routers/metrics/metrics.rs` — Metrics 路由
- [ ] `crates/system-v-server/src/routers/metrics/schema.rs` — Metrics Schema
- [ ] GET /metrics — 获取指标

#### 11.2.8 Traces API

- [ ] `crates/system-v-server/src/routers/traces/mod.rs` — Traces API
- [ ] `crates/system-v-server/src/routers/traces/traces.rs` — Traces 路由
- [ ] `crates/system-v-server/src/routers/traces/schema.rs` — Traces Schema
- [ ] GET /traces — 获取追踪

#### 11.2.9 Evals API

- [ ] `crates/system-v-server/src/routers/evals/mod.rs` — Evals API
- [ ] `crates/system-v-server/src/routers/evals/evals.rs` — Evals 路由
- [ ] `crates/system-v-server/src/routers/evals/schema.rs` — Evals Schema
- [ ] `crates/system-v-server/src/routers/evals/utils.rs` — Evals 工具
- [ ] POST /evals/run — 运行评估
- [ ] GET /evals/results — 获取评估结果

#### 11.2.10 Schedules API

- [ ] `crates/system-v-server/src/routers/schedules/mod.rs` — Schedules API
- [ ] `crates/system-v-server/src/routers/schedules/router.rs` — Schedules 路由
- [ ] `crates/system-v-server/src/routers/schedules/schema.rs` — Schedules Schema
- [ ] CRUD /schedules — 调度管理

#### 11.2.11 Approvals API

- [ ] `crates/system-v-server/src/routers/approvals/mod.rs` — Approvals API
- [ ] `crates/system-v-server/src/routers/approvals/router.rs` — Approvals 路由
- [ ] `crates/system-v-server/src/routers/approvals/schema.rs` — Approvals Schema
- [ ] GET /approvals — 获取待审批列表
- [ ] POST /approvals/{approval_id}/approve — 批准
- [ ] POST /approvals/{approval_id}/reject — 拒绝

#### 11.2.12 其他 API

- [ ] `crates/system-v-server/src/routers/registry/mod.rs` — Registry API
- [ ] `crates/system-v-server/src/routers/registry/registry.rs` — Registry 路由
- [ ] `crates/system-v-server/src/routers/components/mod.rs` — Components API
- [ ] `crates/system-v-server/src/routers/components/components.rs` — Components 路由
- [ ] `crates/system-v-server/src/routers/health.rs` — Health API
- [ ] `crates/system-v-server/src/routers/home.rs` — Home API
- [ ] `crates/system-v-server/src/routers/database.rs` — Database API

---

### 11.3 WebSocket

- [ ] `crates/system-v-server/src/ws/mod.rs` — WebSocket 处理
- [ ] 实时 streaming
- [ ] 事件推送
- [ ] 连接管理

---

### 11.4 认证

- [ ] `crates/system-v-server/src/auth/mod.rs` — JWT 认证
- [ ] Bearer token 安全
- [ ] RBAC 权限范围
- [ ] agent_os:admin
- [ ] per-resource 权限

---

### 11.5 中间件

- [ ] `crates/system-v-server/src/middleware/jwt.rs` — JWT 中间件
- [ ] `crates/system-v-server/src/middleware/trailing_slash.rs` — 尾部斜杠

---

### 11.6 接口

#### 11.6.1 A2A 协议

- [ ] `crates/system-v-server/src/interfaces/a2a/mod.rs` — A2A 协议
- [ ] `crates/system-v-server/src/interfaces/a2a/a2a.rs` — A2A 实现
- [ ] `crates/system-v-server/src/interfaces/a2a/router.rs` — A2A 路由
- [ ] `crates/system-v-server/src/interfaces/a2a/utils.rs` — A2A 工具

#### 11.6.2 AG-UI

- [ ] `crates/system-v-server/src/interfaces/agui/mod.rs` — AG-UI
- [ ] `crates/system-v-server/src/interfaces/agui/agui.rs` — AG-UI 实现
- [ ] `crates/system-v-server/src/interfaces/agui/router.rs` — AG-UI 路由
- [ ] `crates/system-v-server/src/interfaces/agui/utils.rs` — AG-UI 工具

#### 11.6.3 Slack 机器人

- [ ] `crates/system-v-server/src/interfaces/slack/mod.rs` — Slack 机器人
- [ ] `crates/system-v-server/src/interfaces/slack/slack.rs` — Slack 实现
- [ ] `crates/system-v-server/src/interfaces/slack/router.rs` — Slack 路由
- [ ] `crates/system-v-server/src/interfaces/slack/events.rs` — Slack 事件
- [ ] `crates/system-v-server/src/interfaces/slack/helpers.rs` — Slack 工具
- [ ] `crates/system-v-server/src/interfaces/slack/security.rs` — Slack 安全
- [ ] `crates/system-v-server/src/interfaces/slack/state.rs` — Slack 状态

#### 11.6.4 Telegram 机器人

- [ ] `crates/system-v-server/src/interfaces/telegram/mod.rs` — Telegram 机器人
- [ ] `crates/system-v-server/src/interfaces/telegram/telegram.rs` — Telegram 实现
- [ ] `crates/system-v-server/src/interfaces/telegram/router.rs` — Telegram 路由
- [ ] `crates/system-v-server/src/interfaces/telegram/events.rs` — Telegram 事件
- [ ] `crates/system-v-server/src/interfaces/telegram/formatting.rs` — Telegram 格式化
- [ ] `crates/system-v-server/src/interfaces/telegram/helpers.rs` — Telegram 工具
- [ ] `crates/system-v-server/src/interfaces/telegram/security.rs` — Telegram 安全
- [ ] `crates/system-v-server/src/interfaces/telegram/state.rs` — Telegram 状态

#### 11.6.5 WhatsApp 机器人

- [ ] `crates/system-v-server/src/interfaces/whatsapp/mod.rs` — WhatsApp 机器人
- [ ] `crates/system-v-server/src/interfaces/whatsapp/whatsapp.rs` — WhatsApp 实现
- [ ] `crates/system-v-server/src/interfaces/whatsapp/router.rs` — WhatsApp 路由
- [ ] `crates/system-v-server/src/interfaces/whatsapp/helpers.rs` — WhatsApp 工具
- [ ] `crates/system-v-server/src/interfaces/whatsapp/security.rs` — WhatsApp 安全

---

### 11.7 MCP 服务器

- [ ] `crates/system-v-server/src/mcp/mod.rs` — MCP 服务器集成

---

### 11.8 AgentOS 管理器

- [ ] `crates/system-v-server/src/managers.rs` — 管理器
- [ ] `crates/system-v-server/src/scopes.rs` — 作用域

---

### 11.9 接口基类

- [ ] `crates/system-v-server/src/interfaces/base.rs` — 接口基类

---

## 验收标准

- [ ] AgentOS 可启动并监听 HTTP 请求
- [ ] REST API 支持所有 Agent/Team/Workflow 操作
- [ ] WebSocket 支持实时 streaming
- [ ] JWT 认证正常工作
- [ ] A2A 协议可与其他 AgentOS 实例通信
- [ ] Slack/Telegram/WhatsApp 机器人可接收和回复消息
- [ ] MCP 服务器可被外部客户端调用
- [ ] 所有 API 端点有对应的测试

---

## 依赖

- Phase 7: 编排系统（Team/Workflow 执行）
- Phase 8: 持久化系统（数据存储）
- Phase 9: 调度系统（调度 API）
- Phase 10: 扩展系统（Guardrails、Eval、Approval）

---

## 下一步

进入 Phase 12: 工具库，实现 50+ 通用工具模块。
