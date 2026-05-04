# Phase 13: 平台集成

> 本阶段实现 system-v 的平台集成，包括 Client SDK、Cloud 服务、
> Discord/Slack/Telegram/WhatsApp 深度集成。
> 平台集成是生产部署和用户体验的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/client/` — 客户端 SDK
- `agno/cloud/` — 云服务集成
- `agno/integrations/` — 第三方集成

---

## system-v 当前状态

- Phase 2 已规划 Client SDK 和 Cloud 集成
- Phase 11 已规划 Slack/Telegram/WhatsApp 机器人接口
- 无具体实现

---

## 详细任务列表

### 13.1 Client SDK

#### 13.1.1 API 客户端

- [ ] `crates/system-v-client/src/lib.rs` — 新 crate
- [ ] `crates/system-v-client/src/api/mod.rs` — API 客户端入口
- [ ] `crates/system-v-client/src/api/agent.rs` — Agent API 客户端
- [ ] `crates/system-v-client/src/api/team.rs` — Team API 客户端
- [ ] `crates/system-v-client/src/api/workflow.rs` — Workflow API 客户端
- [ ] `crates/system-v-client/src/api/evals.rs` — Evals API 客户端
- [ ] `crates/system-v-client/src/api/os.rs` — AgentOS API 客户端
- [ ] `crates/system-v-client/src/api/routes.rs` — 路由定义
- [ ] `crates/system-v-client/src/api/settings.rs` — 客户端配置

#### 13.1.2 API Schema

- [ ] `crates/system-v-client/src/schemas/mod.rs` — Schema 入口
- [ ] `crates/system-v-client/src/schemas/agent.rs` — Agent Schema
- [ ] `crates/system-v-client/src/schemas/team.rs` — Team Schema
- [ ] `crates/system-v-client/src/schemas/workflows.rs` — Workflow Schema
- [ ] `crates/system-v-client/src/schemas/evals.rs` — Evals Schema
- [ ] `crates/system-v-client/src/schemas/os.rs` — OS Schema
- [ ] `crates/system-v-client/src/schemas/response.rs` — 响应 Schema
- [ ] `crates/system-v-client/src/schemas/utils.rs` — Schema 工具

#### 13.1.3 客户端

- [ ] `crates/system-v-client/src/client/mod.rs` — 客户端入口
- [ ] `crates/system-v-client/src/client/os.rs` — AgentOS 客户端
- [ ] `crates/system-v-client/src/client/a2a/mod.rs` — A2A 客户端
- [ ] `crates/system-v-client/src/client/a2a/client.rs` — A2A 协议实现
- [ ] `crates/system-v-client/src/client/a2a/schemas.rs` — A2A Schema
- [ ] `crates/system-v-client/src/client/a2a/utils.rs` — A2A 工具

---

### 13.2 Cloud 云服务集成

#### 13.2.1 AWS

- [ ] `crates/system-v-core/src/cloud/mod.rs` — 云服务入口
- [ ] `crates/system-v-core/src/cloud/aws/mod.rs` — AWS 基类
- [ ] `crates/system-v-core/src/cloud/aws/s3/mod.rs` — S3 客户端
- [ ] `crates/system-v-core/src/cloud/aws/s3/bucket.rs` — Bucket 操作
- [ ] `crates/system-v-core/src/cloud/aws/s3/object.rs` — Object 操作
- [ ] `crates/system-v-core/src/cloud/aws/s3/api_client.rs` — S3 API 客户端

**AWS S3 功能:**
- Bucket 列表
- Object 上传/下载
- Object 删除
- 预签名 URL
- 分片上传

#### 13.2.2 GCP（Google Cloud Platform）

- [ ] `crates/system-v-core/src/cloud/gcp/mod.rs` — GCP 基类
- [ ] `crates/system-v-core/src/cloud/gcs/mod.rs` — GCS 客户端
- [ ] GCS Bucket 操作
- [ ] GCS Object 操作

#### 13.2.3 Azure

- [ ] `crates/system-v-core/src/cloud/azure/mod.rs` — Azure 基类
- [ ] `crates/system-v-core/src/cloud/azure/blob/mod.rs` — Blob Storage 客户端
- [ ] Blob Container 操作
- [ ] Blob Object 操作

---

### 13.3 Discord 深度集成

- [ ] `crates/system-v-core/src/integrations/mod.rs` — 集成入口
- [ ] `crates/system-v-core/src/integrations/discord/mod.rs` — Discord 深度集成
- [ ] `crates/system-v-core/src/integrations/discord/client.rs` — Discord 客户端

**Discord 功能:**
- Bot 连接
- 消息接收/发送
- 嵌入消息
- 按钮交互
- 斜杠命令
- 语音频道

---

### 13.4 Slack 深度集成

- [ ] `crates/system-v-core/src/integrations/slack/mod.rs` — Slack 深度集成
- [ ] `crates/system-v-core/src/integrations/slack/client.rs` — Slack 客户端

**Slack 功能:**
- Bot 连接
- 消息接收/发送
- Block Kit 交互
- 斜杠命令
- Workflow Builder 集成
- App Home

---

### 13.5 Telegram 深度集成

- [ ] `crates/system-v-core/src/integrations/telegram/mod.rs` — Telegram 深度集成
- [ ] `crates/system-v-core/src/integrations/telegram/client.rs` — Telegram 客户端

**Telegram 功能:**
- Bot 连接
- 消息接收/发送
- 内联键盘
- 斜杠命令
- 媒体发送
- 群组支持

---

### 13.6 WhatsApp 深度集成

- [ ] `crates/system-v-core/src/integrations/whatsapp/mod.rs` — WhatsApp 深度集成
- [ ] `crates/system-v-core/src/integrations/whatsapp/client.rs` — WhatsApp 客户端

**WhatsApp 功能:**
- Business API 连接
- 消息接收/发送
- 模板消息
- 媒体发送
- 交互式消息

---

### 13.7 其他平台集成

- [ ] `crates/system-v-core/src/integrations/webex/mod.rs` — Webex 集成
- [ ] `crates/system-v-core/src/integrations/teams/mod.rs` — Microsoft Teams 集成
- [ ] `crates/system-v-core/src/integrations/x/mod.rs` — X (Twitter) 集成

---

## 验收标准

- [ ] Client SDK 可连接到 AgentOS 服务器
- [ ] Client SDK 支持所有 API 端点
- [ ] Client SDK 支持流式响应
- [ ] AWS S3 可正常读写对象
- [ ] GCS 可正常读写对象
- [ ] Azure Blob 可正常读写对象
- [ ] Discord Bot 可接收和回复消息
- [ ] Slack Bot 可接收和回复消息
- [ ] Telegram Bot 可接收和回复消息
- [ ] WhatsApp Bot 可接收和回复消息

---

## 依赖

- Phase 11: API 服务器（REST API 端点）
- Phase 12: 工具库（HTTP 客户端、加密工具）

---

## 下一步

进入 Phase 14: 发布准备，完善文档、基准测试、CLI、crates.io 发布。
