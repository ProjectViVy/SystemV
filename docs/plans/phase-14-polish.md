# Phase 14: 发布准备

> 本阶段完成 system-v 的发布准备，包括文档、基准测试、CLI 工具、crates.io 发布。
> 这是项目的最后一个阶段，确保项目达到生产质量。

---

## 状态: 待开始

---

## agno 范围

- `agno/cli/` — CLI 工具
- `tests/` — 测试套件
- `docs/` — 文档

---

## system-v 当前状态

- 无 CLI 工具
- 无完整测试套件
- 无用户文档
- 无基准测试

---

## 详细任务列表

### 14.1 CLI 工具

#### 14.1.1 Agent CLI

- [ ] `crates/system-v-cli/src/lib.rs` — 新 crate
- [ ] 交互式对话
- [ ] 多行输入
- [ ] 命令处理

**CLI 命令:**
- `system-v agent run` — 运行 Agent
- `system-v agent chat` — 交互式对话
- `system-v agent list` — 列出 Agent
- `system-v agent get <id>` — 获取 Agent 详情

#### 14.1.2 Team CLI

- [ ] Team 管理命令
- `system-v team run` — 运行 Team
- `system-v team list` — 列出 Team
- `system-v team get <id>` — 获取 Team 详情

#### 14.1.3 Workflow CLI

- [ ] Workflow 管理命令
- `system-v workflow run` — 运行 Workflow
- `system-v workflow list` — 列出 Workflow
- `system-v workflow get <id>` — 获取 Workflow 详情

#### 14.1.4 Scheduler CLI

- [ ] 调度管理命令
- `system-v schedule create` — 创建调度
- `system-v schedule list` — 列出调度
- `system-v schedule get <id>` — 获取调度详情
- `system-v schedule update <id>` — 更新调度
- `system-v schedule delete <id>` — 删除调度

#### 14.1.5 DB CLI

- [ ] 数据库迁移命令
- `system-v db migrate` — 运行迁移
- `system-v db status` — 迁移状态
- `system-v db reset` — 重置数据库

#### 14.1.6 Server CLI

- [ ] 服务器管理命令
- `system-v server start` — 启动服务器
- `system-v server stop` — 停止服务器
- `system-v server status` — 服务器状态

---

### 14.2 测试

#### 14.2.1 单元测试

- [ ] 每个模块的单元测试
- [ ] 目标：80%+ 代码覆盖率
- [ ] 测试工具：cargo-tarpaulin

**测试模块:**
- core crate 单元测试
- knowledge crate 单元测试
- orchestration crate 单元测试
- persistence crate 单元测试
- models crate 单元测试
- tools crate 单元测试
- server crate 单元测试
- client crate 单元测试
- scheduler crate 单元测试
- cli crate 单元测试

#### 14.2.2 集成测试

- [ ] Agent 端到端测试
- [ ] Team 编排测试
- [ ] Workflow 执行测试
- [ ] 知识管道测试
- [ ] 存储后端测试
- [ ] API 服务器测试

**集成测试场景:**
- Agent 对话（OpenAI, Anthropic, Google）
- Agent 工具调用
- Team 编排（4 种模式）
- Workflow 执行（6 种步骤类型）
- RAG 管道（Reader → Chunker → Embedder → VectorDB → Search）
- Session 持久化
- Memory 管理
- REST API 端点
- WebSocket streaming

#### 14.2.3 性能测试

- [ ] 基准测试
- [ ] 内存分析
- [ ] 并发测试

**基准测试指标:**
- Agent 响应延迟
- 工具调用延迟
- 向量搜索延迟
- 数据库查询延迟
- API 请求吞吐量
- 内存使用量
- 并发 Agent 数量

---

### 14.3 文档

#### 14.3.1 API 文档

- [ ] rustdoc 文档生成
- [ ] 每个公开类型和函数的文档注释
- [ ] 示例代码
- [ ] 文档覆盖率检查

#### 14.3.2 用户指南

- [ ] 快速开始指南
- [ ] Agent 使用指南
- [ ] Team 使用指南
- [ ] Workflow 使用指南
- [ ] 知识系统使用指南
- [ ] 工具系统使用指南
- [ ] 模型提供商配置指南
- [ ] 存储后端配置指南
- [ ] API 服务器部署指南
- [ ] CLI 使用指南

#### 14.3.3 迁移指南

- [ ] 从 agno 迁移指南
- [ ] API 对照表
- [ ] 配置迁移
- [ ] 数据迁移

#### 14.3.4 示例代码

- [ ] 基础 Agent 示例
- [ ] 工具调用示例
- [ ] RAG 示例
- [ ] Team 编排示例
- [ ] Workflow 示例
- [ ] API 服务器示例
- [ ] CLI 使用示例

---

### 14.4 发布

#### 14.4.1 crates.io 发布

- [ ] 发布 system-v-core
- [ ] 发布 system-v-knowledge
- [ ] 发布 system-v-orchestration
- [ ] 发布 system-v-persistence
- [ ] 发布 system-v-models
- [ ] 发布 system-v-tools
- [ ] 发布 system-v-server
- [ ] 发布 system-v-client
- [ ] 发布 system-v-scheduler
- [ ] 发布 system-v-cli

**发布检查清单:**
- [ ] 版本号遵循语义化版本
- [ ] CHANGELOG.md 更新
- [ ] LICENSE 文件
- [ ] README.md 更新
- [ ] 文档构建成功
- [ ] 所有测试通过
- [ ] 无安全漏洞（cargo audit）
- [ ] 无未使用依赖（cargo udeps）

#### 14.4.2 版本管理

- [ ] 语义化版本策略
- [ ] 版本号管理脚本
- [ ] 发布分支策略

#### 14.4.3 CI/CD 配置

- [ ] GitHub Actions 工作流
- [ ] 自动测试（push, PR）
- [ ] 自动文档生成
- [ ] 自动发布（tag 触发）
- [ ] 代码质量检查（clippy, fmt）
- [ ] 安全审计（cargo audit）

---

### 14.5 性能优化

- [ ] 热点代码优化
- [ ] 内存分配优化
- [ ] 并发性能优化
- [ ] 编译时间优化

---

### 14.6 安全审计

- [ ] 依赖安全检查（cargo audit）
- [ ] 代码安全审查
- [ ] 敏感数据处理审查
- [ ] API 安全审查

---

## 验收标准

- [ ] CLI 工具可正常使用所有命令
- [ ] 单元测试覆盖率达到 80%+
- [ ] 集成测试全部通过
- [ ] 性能基准测试完成
- [ ] API 文档完整且准确
- [ ] 用户指南覆盖所有功能
- [ ] 迁移指南可帮助 agno 用户迁移
- [ ] 示例代码可正常运行
- [ ] 所有 crate 可发布到 crates.io
- [ ] CI/CD 工作流正常工作
- [ ] 无安全漏洞
- [ ] 性能满足生产要求

---

## 依赖

- Phase 1-13: 所有前置阶段

---

## 项目完成

当所有验收标准满足时，system-v 项目正式发布，成为 agno 的 Rust 替代方案。
