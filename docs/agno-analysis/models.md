# agno 模型提供商分析

> 源码位置: `libs/agno/agno/models/` (41 个提供商目录)

## 概述

agno 通过统一的 `Model` 基类抽象了 41 个 LLM 提供商。每个提供商是一个独立子目录，包含该提供商的 API 适配逻辑。

## 基类架构

```
models/
├── base.py           # Model ABC — 所有提供商的基类
├── fallback.py       # FallbackConfig — 回退模型配置
├── message.py        # Message, Citations, MessageReferences
├── metrics.py        # RunMetrics — 运行指标
├── response.py       # ToolExecution — 工具执行结果
├── defaults.py       # 默认模型配置
├── utils.py          # 共享工具函数
└── __init__.py       # 导出
```

### Model 基类核心接口

```python
class Model(ABC):
    id: str                          # 模型 ID (如 "gpt-4o")
    name: Optional[str]              # 显示名
    provider: Optional[str]          # 提供商名

    @abstractmethod
    def response(self, messages, **kwargs) -> ModelResponse: ...

    @abstractmethod
    async def aresponse(self, messages, **kwargs) -> ModelResponse: ...

    def invoke_stream(self, messages, **kwargs) -> Iterator: ...
    async def ainvoke_stream(self, messages, **kwargs) -> AsyncIterator: ...
```

## 41 个提供商分类

### P0 — 主流提供商 (必须首先实现)

| 提供商 | 目录 | 说明 | API 协议 |
|--------|------|------|----------|
| OpenAI | `openai/` | GPT 系列 + Responses API | REST + Streaming |
| Anthropic | `anthropic/` | Claude 系列 | REST + Streaming |
| Google | `google/` | Gemini 系列 | REST + Streaming |
| Ollama | `ollama/` | 本地模型运行 | REST |
| Groq | `groq/` | 高速推理 | REST + Streaming |

### P1 — 主流云提供商

| 提供商 | 目录 | 说明 |
|--------|------|------|
| AWS Bedrock | `aws/` | AWS 托管模型 |
| Azure OpenAI | `azure/` | Azure 托管 OpenAI |
| Vertex AI | `vertexai/` | GCP 托管模型 |
| Mistral | `mistral/` | Mistral 系列 |
| Cohere | `cohere/` | Cohere 系列 |
| DeepSeek | `deepseek/` | DeepSeek 系列 |
| xAI | `xai/` | Grok 系列 |
| Together | `together/` | Together AI 托管 |
| Fireworks | `fireworks/` | Fireworks AI 托管 |

### P2 — 中型提供商

| 提供商 | 目录 | 说明 |
|--------|------|------|
| HuggingFace | `huggingface/` | HF Inference API |
| NVIDIA | `nvidia/` | NVIDIA NIM |
| Cerebras | `cerebras/` | Cerebras 推理 |
| SambaNova | `sambanova/` | SambaNova 推理 |
| Perplexity | `perplexity/` | Perplexity AI |
| LiteLLM | `litellm/` | 统一代理层 |
| OpenRouter | `openrouter/` | 多模型路由 |
| vLLM | `vllm/` | 本地高性能推理 |
| LM Studio | `lmstudio/` | 本地模型 |
| llama.cpp | `llama_cpp/` | 本地 C++ 推理 |

### P3 — 长尾提供商

| 提供商 | 目录 | 说明 |
|--------|------|------|
| AIML API | `aimlapi/` | AIML 聚合 |
| DashScope | `dashscope/` | 阿里云通义 |
| DeepInfra | `deepinfra/` | DeepInfra 托管 |
| IBM | `ibm/` | IBM watsonx |
| InternLM | `internlm/` | 书生模型 |
| LangDB | `langdb/` | LangDB |
| Meta | `meta/` | Llama 系列 (通过 Meta API) |
| Moonshot | `moonshot/` | Kimi / Moonshot |
| Nebius | `nebius/` | Nebius 托管 |
| Neosantara | `neosantara/` | Neosantara AI |
| Nexus | `nexus/` | Nexus AI |
| Portkey | `portkey/` | Portkey 网关 |
| Requesty | `requesty/` | Requesty 网关 |
| SiliconFlow | `siliconflow/` | 硅基流动 |
| Vercel | `vercel/` | Vercel AI SDK |
| CometAPI | `cometapi/` | Comet API |
| N1N | `n1n/` | N1N |

## 实现复杂度分析

每个提供商需要实现：

1. **API 适配**: 请求格式、认证方式、端点 URL
2. **消息格式转换**: agno Message ↔ 提供商原生格式
3. **流式处理**: SSE/WebSocket 解析、增量输出
4. **工具调用格式**: function calling schema 转换
5. **错误处理**: 速率限制、超时、认证失败
6. **特殊功能**: 如 OpenAI 的 structured outputs, Anthropic 的 extended thinking

### 典型提供商实现结构

```
openai/
├── __init__.py
├── openai.py          # OpenAIChat / OpenAIResponses 实现
├── like.py            # OpenAI-compatible 通用基类
└── utils.py           # 格式转换工具
```

### OpenAI-like 提供商

多个提供商使用 OpenAI 兼容 API，可通过 `OpenAILike` 基类共享实现：
- Groq, Fireworks, Together, SambaNova, Cerebras, DeepInfra, LM Studio, vLLM, OpenRouter, Portkey, Requesty, Nebius, SiliconFlow, AIML API, CometAPI, N1N

这大幅降低了实现工作量 — 约 16 个提供商可以基于 OpenAI 适配器快速实现。

## system-v 实现策略

```
rig-core (vendored)
├── openai provider      → 直接支持
├── anthropic provider   → 直接支持
└── 其他提供商 → 通过 OpenAI-compatible 接口适配

system-v 扩展
├── Model trait 统一抽象
├── Provider enum 注册所有提供商
└── 每个提供商一个 module
```

### 优先级映射

| 优先级 | 提供商 | 预估工作量 |
|--------|--------|-----------|
| P0 | OpenAI, Anthropic, Google, Ollama, Groq | 各 2-3 天 |
| P1 | AWS, Azure, Vertex, Mistral, Cohere, DeepSeek, xAI, Together, Fireworks | 各 1-2 天 |
| P2 | HuggingFace, NVIDIA, Cerebras, SambaNova, Perplexity, LiteLLM, OpenRouter, vLLM, LM Studio, llama.cpp | 各 0.5-1 天 |
| P3 | 其余 17 个 | 各 0.5 天 (OpenAI-like 快速适配) |

## 关键技术挑战

1. **消息格式差异**: 每个提供商的消息格式不同 (特别是多模态内容)
2. **流式协议**: SSE 解析、增量 JSON、工具调用流式检测
3. **结构化输出**: OpenAI JSON Schema vs Anthropic tool_use vs 其他
4. **速率限制**: 各提供商的限流策略不同
5. **认证方式**: API Key, OAuth, IAM, Service Account 等
