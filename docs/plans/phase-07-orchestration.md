# Phase 7: 编排系统

> 本阶段实现 system-v 的编排系统，包括 Team 执行（4 种模式）、Workflow 引擎（6 种步骤类型）、
> Task 系统、CEL 表达式、HITL（人机协作）。
> 编排系统是多 Agent 协作和复杂工作流的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/team/` — Team 编排
- `agno/workflow/` — Workflow 引擎

---

## system-v 当前状态

- Phase 1 已完成基础 Team（消息传递）和 Workflow（拓扑排序）
- 无 Team 执行模式
- 无 Workflow 步骤类型
- 无 Task 系统
- 无 CEL 表达式
- 无 HITL 系统

---

## 详细任务列表

### 7.1 Team 执行（4 种模式）

#### 7.1.1 Team 结构体重构

- [ ] `crates/system-v-orchestration/src/team/mod.rs` — Team 重构
- [ ] members（Agent/Team 列表）
- [ ] model 配置
- [ ] respond_directly
- [ ] delegate_to_all_members
- [ ] max_iterations
- [ ] 所有 Agent 配置选项

#### 7.1.2 Coordinate 模式

- [ ] `crates/system-v-orchestration/src/team/coordinator.rs`
- [ ] Leader 挑选成员
- [ ] Leader 分配任务
- [ ] Leader 综合响应

#### 7.1.3 Route 模式

- [ ] `crates/system-v-orchestration/src/team/router.rs`
- [ ] Leader 路由到专家
- [ ] 直接返回专家响应

#### 7.1.4 Broadcast 模式

- [ ] `crates/system-v-orchestration/src/team/broadcaster.rs`
- [ ] 同时委派给所有成员
- [ ] 结果聚合

#### 7.1.5 Tasks 模式

- [ ] `crates/system-v-orchestration/src/team/task_manager.rs`
- [ ] Task 数据类
- [ ] TaskList 管理
- [ ] TaskStatus 跟踪
- [ ] 任务依赖
- [ ] 任务分配
- [ ] 循环直到完成

#### 7.1.6 Team 运行管理

- [ ] `crates/system-v-orchestration/src/team/run.rs` — 运行编排
- [ ] `crates/system-v-orchestration/src/team/messages.rs` — 消息构建
- [ ] `crates/system-v-orchestration/src/team/tools.rs` — 工具管理
- [ ] `crates/system-v-orchestration/src/team/hooks.rs` — Hook 执行
- [ ] `crates/system-v-orchestration/src/team/session.rs` — 会话管理
- [ ] `crates/system-v-orchestration/src/team/storage.rs` — 持久化
- [ ] `crates/system-v-orchestration/src/team/response.rs` — 响应构建
- [ ] `crates/system-v-orchestration/src/team/default_tools.rs` — 默认工具
- [ ] `crates/system-v-orchestration/src/team/task_tools.rs` — 任务工具

#### 7.1.7 Team CLI

- [ ] `crates/system-v-orchestration/src/team/cli.rs` — Team CLI

#### 7.1.8 Team Factory

- [ ] `crates/system-v-orchestration/src/team/factory.rs` — TeamFactory

---

### 7.2 Workflow 引擎（6 种步骤类型）

#### 7.2.1 Workflow 执行引擎

- [ ] `crates/system-v-orchestration/src/workflow/engine.rs` — 执行引擎
- [ ] 步骤执行
- [ ] 状态管理
- [ ] 错误处理

#### 7.2.2 Step 类型增强

- [ ] `crates/system-v-orchestration/src/workflow/step.rs` — Step 重构
- [ ] Agent 步骤
- [ ] Team 步骤
- [ ] 嵌套 Workflow 步骤
- [ ] Callable 步骤
- [ ] human_review（HITL）
- [ ] input_schema / output_schema
- [ ] on_error（retry/fail/skip/continue）
- [ ] timeout_seconds / retry_count

#### 7.2.3 Steps 顺序执行

- [ ] `crates/system-v-orchestration/src/workflow/steps.rs` — Steps
- [ ] 顺序管道

#### 7.2.4 Loop 循环

- [ ] `crates/system-v-orchestration/src/workflow/loop.rs` — Loop
- [ ] 结束条件（callable 或表达式）
- [ ] max_iterations
- [ ] forward_iteration_output
- [ ] requires_confirmation（HITL）

#### 7.2.5 Parallel 并行

- [ ] `crates/system-v-orchestration/src/workflow/parallel.rs` — Parallel
- [ ] 并发执行
- [ ] 会话状态合并

#### 7.2.6 Condition 条件

- [ ] `crates/system-v-orchestration/src/workflow/condition.rs` — Condition
- [ ] 评估器（callable, boolean, 表达式）
- [ ] if_steps / else_steps
- [ ] requires_confirmation（HITL）
- [ ] on_reject

#### 7.2.7 Router 路由

- [ ] `crates/system-v-orchestration/src/workflow/router.rs` — Router
- [ ] 选择器（callable, 表达式, HITL）
- [ ] 动态步骤选择

---

### 7.3 Task 系统

- [ ] Task 数据类（id, name, description, status, assigned_to, dependencies）
- [ ] TaskList 管理（add, remove, update, list）
- [ ] TaskStatus 跟踪（pending, in_progress, completed, failed）
- [ ] 任务依赖图
- [ ] 任务分配算法

---

### 7.4 CEL 表达式

- [ ] `crates/system-v-orchestration/src/workflow/cel.rs` — CEL 集成
- [ ] 表达式解析
- [ ] 表达式评估
- [ ] 与 Workflow 步骤集成

---

### 7.5 HITL（人机协作）

- [ ] `crates/system-v-orchestration/src/workflow/hitl.rs` — HITL 系统
- [ ] HumanReview 数据类
- [ ] requires_confirmation
- [ ] requires_user_input
- [ ] requires_output_review
- [ ] requires_iteration_review
- [ ] OnReject（skip, cancel, else_branch, retry）
- [ ] OnError（fail, skip, pause）
- [ ] OnTimeout（cancel, skip, approve）

---

### 7.6 Workflow 其他

- [ ] `crates/system-v-orchestration/src/workflow/agent.rs` — WorkflowAgent
- [ ] `crates/system-v-orchestration/src/workflow/factory.rs` — WorkflowFactory
- [ ] `crates/system-v-orchestration/src/workflow/decorators.rs` — @pause 装饰器
- [ ] `crates/system-v-orchestration/src/workflow/remote.rs` — Remote Workflow
- [ ] `crates/system-v-orchestration/src/workflow/types.rs` — Workflow 类型
- [ ] `crates/system-v-orchestration/src/workflow/utils.rs` — Workflow 工具

---

### 7.7 Team Run 管理

- [ ] `crates/system-v-core/src/run/team.rs` — TeamRunOutput
- [ ] TeamRunOutputEvent
- [ ] TeamRunEvent

### 7.8 Workflow Run 管理

- [ ] `crates/system-v-core/src/run/workflow.rs` — WorkflowRunOutput
- [ ] WorkflowRunOutputEvent
- [ ] WorkflowRunEvent
- [ ] Step 级别事件

---

## 验收标准

- [ ] Team 支持 4 种执行模式（coordinate, route, broadcast, tasks）
- [ ] Workflow 支持 6 种步骤类型（agent, team, workflow, callable, human_review, steps）
- [ ] Workflow 支持循环、并行、条件、路由
- [ ] Task 系统支持任务依赖和状态跟踪
- [ ] CEL 表达式可在条件和路由中使用
- [ ] HITL 系统支持确认、输入、审查
- [ ] Team 和 Workflow 支持流式响应
- [ ] Team 和 Workflow 支持会话持久化

---

## 依赖

- Phase 1: 基础设施（基础 Team 和 Workflow）
- Phase 2: 通用类型（错误系统、指标系统）
- Phase 3: Agent 核心（Agent 结构体和运行循环）

---

## 下一步

进入 Phase 8: 持久化系统，实现存储后端和会话管理。
