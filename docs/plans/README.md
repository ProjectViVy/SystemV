# system-v 全量重写项目看板

> 从 0 到 1 完整重写 agno Python AI agent framework 为 Rust

---

## 项目规模对比

| 指标 | agno (Python) | system-v (Rust) | 完成度 |
|------|---------------|-----------------|--------|
| 代码行数 | 303,196 | 3,902 | ~1.3% |
| 顶级模块 | 34 | 4 (core, knowledge, orchestration, persistence) | — |
| 模型提供商 | 42 | 0 (基础 trait 已完成) | 0% |
| 工具 | 141 | 0 (基础 trait 已完成) | 0% |
| 向量数据库 | 18 | 1 (InMemory) | ~5.5% |
| 存储后端 | 13 | 1 (InMemory) | ~7.7% |

---

## 阶段总览

| 阶段 | 名称 | 任务数 | 状态 | 优先级 |
|------|------|--------|------|--------|
| Phase 1 | 基础设施 | ~30 | 已完成 | P0 |
| Phase 2 | 通用类型与基础设施 | ~120 | 待开始 | P0 |
| Phase 3 | Agent 核心 | ~160 | 待开始 | P0 |
| Phase 4 | 模型提供商 | ~300 | 待开始 | P0 |
| Phase 5 | 工具系统 | ~250 | 待开始 | P1 |
| Phase 6 | 知识系统 | ~120 | 待开始 | P1 |
| Phase 7 | 编排系统 | ~100 | 待开始 | P2 |
| Phase 8 | 持久化系统 | ~85 | 待开始 | P1 |
| Phase 9 | 调度系统 | ~15 | 待开始 | P2 |
| Phase 10 | 扩展系统 | ~100 | 待开始 | P2 |
| Phase 11 | API 服务器 | ~120 | 待开始 | P3 |
| Phase 12 | 工具库 (Utils) | ~80 | 待开始 | P1 |
| Phase 13 | 平台集成 | ~40 | 待开始 | P3 |
| Phase 14 | 发布准备 | ~25 | 待开始 | P4 |
| **总计** | | **~1,800** | | |

---

## 优先级分层

### P0: Agent + Models（核心可用性）
- Phase 1: 基础设施
- Phase 2: 通用类型与基础设施
- Phase 3: Agent 核心
- Phase 4: 模型提供商

### P1: Tools + Storage + Knowledge（功能完整性）
- Phase 5: 工具系统
- Phase 6: 知识系统
- Phase 8: 持久化系统
- Phase 12: 工具库

### P2: Orchestration + Scheduler（高级功能）
- Phase 7: 编排系统
- Phase 9: 调度系统
- Phase 10: 扩展系统

### P3: Server + Integrations（生产部署）
- Phase 11: API 服务器
- Phase 13: 平台集成

### P4: Polish（发布质量）
- Phase 14: 发布准备

---

## 依赖关系图

```
Phase 1 (基础设施)
  └─> Phase 2 (通用类型)
        ├─> Phase 3 (Agent 核心)
        │     ├─> Phase 4 (模型提供商)
        │     │     └─> Phase 5 (工具系统)
        │     │           └─> Phase 6 (知识系统)
        │     ├─> Phase 7 (编排系统)
        │     ├─> Phase 8 (持久化系统)
        │     └─> Phase 9 (调度系统)
        └─> Phase 10 (扩展系统)
              └─> Phase 11 (API 服务器)
                    └─> Phase 13 (平台集成)
                          └─> Phase 14 (发布准备)
```

关键依赖说明：
- Phase 2 依赖 Phase 1（基础 trait 和 crate 结构）
- Phase 3 依赖 Phase 2（通用类型、错误系统、指标系统）
- Phase 4 依赖 Phase 3（模型 trait 和 Message 类型）
- Phase 5 依赖 Phase 4（需要模型提供商进行工具测试）
- Phase 6 依赖 Phase 5（部分 Reader 使用爬虫工具）
- Phase 7 依赖 Phase 3（Team/Workflow 使用 Agent）
- Phase 8 依赖 Phase 2（使用通用类型和过滤器）
- Phase 9 依赖 Phase 7（调度触发编排）
- Phase 10 依赖 Phase 7（扩展系统使用编排）
- Phase 11 依赖 Phase 7 + Phase 8（服务器需要编排和持久化）
- Phase 12 依赖 Phase 2（工具库是通用基础设施）
- Phase 13 依赖 Phase 11（平台集成使用服务器）
- Phase 14 依赖所有前置阶段

---

## 文件索引

| 文件 | 内容 |
|------|------|
| [phase-01-foundation.md](./phase-01-foundation.md) | Phase 1: 基础设施（已完成） |
| [phase-02-common-types.md](./phase-02-common-types.md) | Phase 2: 通用类型与基础设施 |
| [phase-03-agent.md](./phase-03-agent.md) | Phase 3: Agent 核心 |
| [phase-04-models.md](./phase-04-models.md) | Phase 4: 模型提供商 |
| [phase-05-tools.md](./phase-05-tools.md) | Phase 5: 工具系统 |
| [phase-06-knowledge.md](./phase-06-knowledge.md) | Phase 6: 知识系统 |
| [phase-07-orchestration.md](./phase-07-orchestration.md) | Phase 7: 编排系统 |
| [phase-08-persistence.md](./phase-08-persistence.md) | Phase 8: 持久化系统 |
| [phase-09-scheduler.md](./phase-09-scheduler.md) | Phase 9: 调度系统 |
| [phase-10-extensions.md](./phase-10-extensions.md) | Phase 10: 扩展系统 |
| [phase-11-server.md](./phase-11-server.md) | Phase 11: API 服务器 |
| [phase-12-utils.md](./phase-12-utils.md) | Phase 12: 工具库 |
| [phase-13-integrations.md](./phase-13-integrations.md) | Phase 13: 平台集成 |
| [phase-14-polish.md](./phase-14-polish.md) | Phase 14: 发布准备 |
