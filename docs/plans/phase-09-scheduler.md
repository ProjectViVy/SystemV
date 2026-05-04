# Phase 9: 调度系统

> 本阶段实现 system-v 的调度系统，包括 ScheduleManager、Cron 解析、调度执行、
> 调度轮询、CLI 管理。
> 调度系统是定时任务和自动化工作流的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/scheduler/` — 调度系统

---

## system-v 当前状态

- 无调度系统实现

---

## 详细任务列表

### 9.1 ScheduleManager

- [ ] `crates/system-v-scheduler/src/lib.rs` — 新 crate
- [ ] `crates/system-v-scheduler/src/manager.rs` — 调度管理
- [ ] CRUD（create, get, update, delete, list）
- [ ] Schedule / ScheduleRun 数据类

**Schedule 数据类字段:**
- schedule_id — 调度 ID
- name — 调度名称
- description — 调度描述
- cron_expression — Cron 表达式
- agent_id / team_id / workflow_id — 关联的 Agent/Team/Workflow
- input — 输入数据
- enabled — 是否启用
- created_at / updated_at — 时间戳

**ScheduleRun 数据类字段:**
- run_id — 运行 ID
- schedule_id — 调度 ID
- status — 运行状态（pending, running, completed, failed）
- started_at / completed_at — 时间戳
- result — 运行结果
- error — 错误信息

---

### 9.2 Cron 解析

- [ ] `crates/system-v-scheduler/src/cron.rs` — Cron 表达式
- [ ] 标准 5 字段解析（分钟, 小时, 日, 月, 星期）
- [ ] 特殊表达式支持（@yearly, @monthly, @weekly, @daily, @hourly）
- [ ] 时区支持
- [ ] 下次执行时间计算

**支持的 Cron 语法:**
- `*` — 任意值
- `*/N` — 每 N 个单位
- `N-M` — 范围
- `N,M,P` — 列表
- `L` — 最后一天
- `W` — 最近的工作日
- `#` — 第 N 个星期几

---

### 9.3 调度执行

- [ ] `crates/system-v-scheduler/src/executor.rs` — 执行器
- [ ] HTTP 请求触发（调用 AgentOS API）
- [ ] 轮询完成
- [ ] 超时处理
- [ ] 错误重试

**执行流程:**
1. 检查调度是否到期
2. 创建 ScheduleRun 记录
3. 发送 HTTP 请求到 AgentOS API
4. 轮询运行状态
5. 更新 ScheduleRun 记录
6. 处理超时和错误

---

### 9.4 调度轮询

- [ ] `crates/system-v-scheduler/src/poller.rs` — 轮询器
- [ ] 定时检查到期调度
- [ ] 并发执行多个调度
- [ ] 错误隔离（单个调度失败不影响其他）

**轮询配置:**
- poll_interval — 轮询间隔（默认 60 秒）
- max_concurrent_runs — 最大并发运行数
- run_timeout — 运行超时时间

---

### 9.5 调度 CLI

- [ ] `crates/system-v-scheduler/src/cli.rs` — CLI 管理
- [ ] `schedule create` — 创建调度
- [ ] `schedule list` — 列出调度
- [ ] `schedule get <id>` — 获取调度详情
- [ ] `schedule update <id>` — 更新调度
- [ ] `schedule delete <id>` — 删除调度
- [ ] `schedule enable <id>` — 启用调度
- [ ] `schedule disable <id>` — 禁用调度
- [ ] `schedule runs <id>` — 查看运行历史
- [ ] `schedule run <id>` — 手动触发运行

---

### 9.6 调度存储

- [ ] `crates/system-v-scheduler/src/storage.rs` — 调度存储
- [ ] 与 Phase 8 持久化系统集成
- [ ] Schedule 表 CRUD
- [ ] ScheduleRun 表 CRUD

---

### 9.7 调度 API

- [ ] 与 Phase 11 API 服务器集成
- [ ] REST API 路由（create, list, get, update, delete）
- [ ] WebSocket 实时状态推送

---

## 验收标准

- [ ] ScheduleManager 支持完整的 CRUD 操作
- [ ] Cron 解析器支持标准语法和特殊表达式
- [ ] 调度可按 Cron 表达式自动触发
- [ ] 调度执行支持超时和错误重试
- [ ] 调度轮询支持并发执行
- [ ] CLI 可管理调度的完整生命周期
- [ ] 调度数据可持久化到数据库

---

## 依赖

- Phase 7: 编排系统（调度触发 Team/Workflow）
- Phase 8: 持久化系统（调度数据存储）

---

## 下一步

进入 Phase 10: 扩展系统，实现 Guardrails、Eval、Reasoning 等扩展功能。
