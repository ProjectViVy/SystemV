# Phase 4: 模型提供商

> 本阶段实现 system-v 的 42 个模型提供商，分为 4 个子阶段。
> 模型提供商是 Agent 与 LLM 交互的桥梁，每个提供商实现 Model trait。

---

## 状态: 待开始

---

## agno 范围

- `agno/models/` — 全部 42 个模型提供商

---

## system-v 当前状态

- Phase 1 已完成 CompletionModel trait 和 rig-core 集成
- Phase 3 将完成 Model trait 重构和 Message 类型
- 无具体提供商实现

---

## 详细任务列表

### 4.1 P0: 核心提供商（4 个）

#### 4.1.1 OpenAI

- [ ] `crates/system-v-models/src/openai/mod.rs`
- [ ] `crates/system-v-models/src/openai/chat.rs` — Chat Completions API
- [ ] `crates/system-v-models/src/openai/responses.rs` — Responses API
- [ ] `crates/system-v-models/src/openai/like.rs` — OpenAI 兼容接口
- [ ] GPT-4o, GPT-4o-mini, GPT-4-turbo 支持
- [ ] Streaming 支持
- [ ] Function calling 支持
- [ ] Vision 支持
- [ ] Structured outputs 支持
- [ ] JSON mode 支持
- [ ] 通用 OpenAI 兼容提供商支持（自定义 base_url, headers）

#### 4.1.2 Anthropic

- [ ] `crates/system-v-models/src/anthropic/mod.rs`
- [ ] `crates/system-v-models/src/anthropic/claude.rs` — Claude 实现
- [ ] Claude 4 Opus, Claude 4 Sonnet, Claude 3.5 Haiku 支持
- [ ] Messages API
- [ ] Streaming 支持
- [ ] Tool use 支持
- [ ] Vision 支持
- [ ] Extended thinking 支持
- [ ] PDF 支持

#### 4.1.3 Google

- [ ] `crates/system-v-models/src/google/mod.rs`
- [ ] `crates/system-v-models/src/google/gemini.rs` — Gemini 实现
- [ ] `crates/system-v-models/src/google/utils.rs` — Google 特定工具
- [ ] Gemini 2.5 Pro, Gemini 2.5 Flash 支持
- [ ] GenerateContent API
- [ ] Streaming 支持
- [ ] Function calling 支持
- [ ] Vision/Video/Audio 支持
- [ ] Grounding 支持

#### 4.1.4 AWS Bedrock

- [ ] `crates/system-v-models/src/aws/mod.rs`
- [ ] `crates/system-v-models/src/aws/bedrock.rs` — Bedrock 实现
- [ ] `crates/system-v-models/src/aws/claude.rs` — Bedrock Claude
- [ ] AWS 认证（IAM, STS）
- [ ] 多模型支持
- [ ] Streaming 支持

---

### 4.2 P1: 主流提供商（8 个）

#### 4.2.1 Groq

- [ ] `crates/system-v-models/src/groq/mod.rs`
- [ ] Groq 实现
- [ ] 低延迟推理支持
- [ ] Streaming 支持

#### 4.2.2 Mistral

- [ ] `crates/system-v-models/src/mistral/mod.rs`
- [ ] Mistral 实现
- [ ] Function calling
- [ ] Streaming

#### 4.2.3 DeepSeek

- [ ] `crates/system-v-models/src/deepseek/mod.rs`
- [ ] DeepSeek 实现
- [ ] 推理模型支持

#### 4.2.4 Ollama

- [ ] `crates/system-v-models/src/ollama/mod.rs`
- [ ] `crates/system-v-models/src/ollama/chat.rs` — Chat 实现
- [ ] `crates/system-v-models/src/ollama/responses.rs` — Responses 实现
- [ ] 本地模型支持
- [ ] 模型管理（pull, list）

#### 4.2.5 Cohere

- [ ] `crates/system-v-models/src/cohere/mod.rs`
- [ ] `crates/system-v-models/src/cohere/chat.rs` — CohereChat 实现
- [ ] RAG 支持
- [ ] Tool use

#### 4.2.6 Fireworks

- [ ] `crates/system-v-models/src/fireworks/mod.rs`
- [ ] Fireworks 实现
- [ ] 快速推理支持

#### 4.2.7 Together

- [ ] `crates/system-v-models/src/together/mod.rs`
- [ ] Together 实现

#### 4.2.8 NVIDIA

- [ ] `crates/system-v-models/src/nvidia/mod.rs`
- [ ] Nvidia 实现

---

### 4.3 P2: 扩展提供商（9 个）

#### 4.3.1 Vertex AI

- [ ] `crates/system-v-models/src/vertexai/mod.rs`
- [ ] VertexAiClaude 实现
- [ ] VertexAiGemini 实现
- [ ] GCP 认证
- [ ] 项目/区域配置

#### 4.3.2 Azure OpenAI

- [ ] `crates/system-v-models/src/azure/mod.rs`
- [ ] `crates/system-v-models/src/azure/openai_chat.rs` — Azure OpenAI Chat
- [ ] `crates/system-v-models/src/azure/claude.rs` — Azure Claude
- [ ] `crates/system-v-models/src/azure/ai_foundry.rs` — AI Foundry
- [ ] Azure AD 认证
- [ ] Deployment 配置

#### 4.3.3 LMStudio

- [ ] `crates/system-v-models/src/lmstudio/mod.rs`
- [ ] LMStudio 实现

#### 4.3.4 vLLM

- [ ] `crates/system-v-models/src/vllm/mod.rs`
- [ ] vLLM 实现
- [ ] OpenAI 兼容接口

#### 4.3.5 Llama.cpp

- [ ] `crates/system-v-models/src/llama_cpp/mod.rs`
- [ ] LlamaCpp 实现
- [ ] 本地推理

#### 4.3.6 HuggingFace

- [ ] `crates/system-v-models/src/huggingface/mod.rs`
- [ ] HuggingFace 实现
- [ ] Inference API

#### 4.3.7 Perplexity

- [ ] `crates/system-v-models/src/perplexity/mod.rs`
- [ ] Perplexity 实现
- [ ] 搜索增强

#### 4.3.8 OpenRouter

- [ ] `crates/system-v-models/src/openrouter/mod.rs`
- [ ] `crates/system-v-models/src/openrouter/openrouter.rs` — OpenRouter 实现
- [ ] `crates/system-v-models/src/openrouter/responses.rs` — Responses API
- [ ] 多提供商路由

#### 4.3.9 xAI

- [ ] `crates/system-v-models/src/xai/mod.rs`
- [ ] Grok 实现

---

### 4.4 P3: 其余提供商（21 个）

#### 高性能推理

- [ ] `crates/system-v-models/src/cerebras/mod.rs` — Cerebras（超快推理）
- [ ] `crates/system-v-models/src/sambanova/mod.rs` — SambaNova（高速推理）
- [ ] `crates/system-v-models/src/deepinfra/mod.rs` — DeepInfra

#### 中间件与路由

- [ ] `crates/system-v-models/src/litellm/mod.rs` — LiteLLM（100+ 提供商路由）
- [ ] `crates/system-v-models/src/portkey/mod.rs` — Portkey（AI 网关路由）
- [ ] `crates/system-v-models/src/langdb/mod.rs` — LangDB
- [ ] `crates/system-v-models/src/requesty/mod.rs` — Requesty

#### 专业提供商

- [ ] `crates/system-v-models/src/ibm/mod.rs` — IBM WatsonX
- [ ] `crates/system-v-models/src/meta/mod.rs` — Meta Llama

#### 亚洲提供商

- [ ] `crates/system-v-models/src/dashscope/mod.rs` — DashScope（阿里云）
- [ ] `crates/system-v-models/src/moonshot/mod.rs` — Moonshot（月之暗面）
- [ ] `crates/system-v-models/src/internlm/mod.rs` — InternLM（书生）
- [ ] `crates/system-v-models/src/siliconflow/mod.rs` — SiliconFlow
- [ ] `crates/system-v-models/src/nebius/mod.rs` — Nebius

#### 其他提供商

- [ ] `crates/system-v-models/src/aimlapi/mod.rs` — AIMLAPI
- [ ] `crates/system-v-models/src/cometapi/mod.rs` — CometAPI
- [ ] `crates/system-v-models/src/n1n/mod.rs` — N1N
- [ ] `crates/system-v-models/src/neosantara/mod.rs` — NeoSantara
- [ ] `crates/system-v-models/src/nexus/mod.rs` — Nexus
- [ ] `crates/system-v-models/src/vercel/mod.rs` — Vercel v0

---

## 验收标准

- [ ] 每个提供商实现 Model trait（response, response_stream）
- [ ] P0 提供商支持完整功能（streaming, function calling, vision）
- [ ] P1 提供商支持基本功能（streaming, function calling）
- [ ] P2/P3 提供商支持基本对话
- [ ] 所有提供商通过集成测试（需要 API key）
- [ ] FallbackConfig 在提供商间正常工作

---

## 依赖

- Phase 1: 基础设施（CompletionModel trait）
- Phase 2: 通用类型（错误系统、指标系统）
- Phase 3: Agent 核心（Model trait 重构、Message 类型）

---

## 下一步

进入 Phase 5: 工具系统，为 Agent 提供工具调用能力。
