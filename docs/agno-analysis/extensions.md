# Agno 扩展系统分析

## 概述

Agno 的扩展系统包含了丰富的工具集、客户端 SDK、云集成、通信集成、上下文提供者、文化系统、注册表模式、工厂模式、过滤 DSL、媒体类型、护栏、评估、推理提供者和 Agent 适配器。

## 1. Utils 工具集（50+ 模块）

### 完整模块列表

| 模块 | 文件路径 | 说明 |
|------|----------|------|
| agent | `utils/agent.py` | Agent 工具函数 |
| audio | `utils/audio.py` | 音频处理 |
| callables | `utils/callables.py` | 可调用对象工具 |
| certs | `utils/certs.py` | 证书处理 |
| code_execution | `utils/code_execution.py` | 代码执行 |
| common | `utils/common.py` | 通用工具 |
| cryptography | `utils/cryptography.py` | 加密工具 |
| dttm | `utils/dttm.py` | 日期时间工具 |
| enum | `utils/enum.py` | 枚举工具 |
| env | `utils/env.py` | 环境变量工具 |
| events | `utils/events.py` | 事件处理 |
| format_str | `utils/format_str.py` | 字符串格式化 |
| functions | `utils/functions.py` | 函数工具 |
| gemini | `utils/gemini.py` | Gemini 模型工具 |
| hooks | `utils/hooks.py` | 钩子函数 |
| http | `utils/http.py` | HTTP 请求工具 |
| json_schema | `utils/json_schema.py` | JSON Schema 工具 |
| knowledge | `utils/knowledge.py` | 知识工具 |
| location | `utils/location.py` | 位置服务 |
| log | `utils/log.py` | 日志工具 |
| mcp | `utils/mcp.py` | MCP 工具 |
| media | `utils/media.py` | 媒体处理 |
| merge_dict | `utils/merge_dict.py` | 字典合并 |
| message | `utils/message.py` | 消息处理 |
| names | `utils/names.py` | 名称生成 |
| openai | `utils/openai.py` | OpenAI 工具 |
| os | `utils/os.py` | 操作系统工具 |
| pickle | `utils/pickle.py` | 序列化工具 |
| pprint | `utils/pprint.py` | 美化打印 |
| prompts | `utils/prompts.py` | 提示词工具 |
| reasoning | `utils/reasoning.py` | 推理工具 |
| remote | `utils/remote.py` | 远程调用工具 |
| response | `utils/response.py` | 响应处理 |
| response_iterator | `utils/response_iterator.py` | 响应迭代器 |
| safe_formatter | `utils/safe_formatter.py` | 安全格式化 |
| serialize | `utils/serialize.py` | 序列化工具 |
| shell | `utils/shell.py` | Shell 命令工具 |
| streamlit | `utils/streamlit.py` | Streamlit 集成 |
| string | `utils/string.py` | 字符串工具 |
| team | `utils/team.py` | Team 工具 |
| timer | `utils/timer.py` | 计时器 |
| tokens | `utils/tokens.py` | Token 计数 |
| tools | `utils/tools.py` | 工具管理 |
| web | `utils/web.py` | Web 工具 |
| yaml_io | `utils/yaml_io.py` | YAML 读写 |

### 模型特定工具

| 模块 | 文件路径 | 说明 |
|------|----------|------|
| ai_foundry | `utils/models/ai_foundry.py` | Azure AI Foundry |
| claude | `utils/models/claude.py` | Claude 模型工具 |
| cohere | `utils/models/cohere.py` | Cohere 模型工具 |
| llama | `utils/models/llama.py` | LLaMA 模型工具 |
| mistral | `utils/models/mistral.py` | Mistral 模型工具 |
| openai_responses | `utils/models/openai_responses.py` | OpenAI Responses |
| schema_utils | `utils/models/schema_utils.py` | Schema 工具 |
| watsonx | `utils/models/watsonx.py` | WatsonX 模型工具 |

### 打印响应工具

| 模块 | 文件路径 | 说明 |
|------|----------|------|
| agent | `utils/print_response/agent.py` | Agent 响应打印 |
| team | `utils/print_response/team.py` | Team 响应打印 |
| workflow | `utils/print_response/workflow.py` | Workflow 响应打印 |

## 2. Client SDK

```python
# 文件：libs/agno/agno/client/
```

客户端 SDK 提供了与 AgentOS 服务交互的 Python 客户端库。

## 3. Cloud 云集成

```python
# 文件：libs/agno/agno/cloud/
```

支持的云平台：
- AWS（S3、Bedrock）
- Google Cloud Storage
- Azure Blob Storage

## 4. Integrations 通信集成

### Discord

```python
# 文件：libs/agno/agno/integrations/discord/client.py
class DiscordClient:
    """Discord 机器人集成"""
```

### Slack

```python
# 文件：libs/agno/agno/os/interfaces/slack/
class Slack:
    """Slack 应用集成"""
    # 包含事件处理、路由、安全、状态管理
```

### Telegram

```python
# 文件：libs/agno/agno/os/interfaces/telegram/
class Telegram:
    """Telegram 机器人集成"""
    # 包含事件处理、格式化、路由、安全、状态管理
```

### WhatsApp

```python
# 文件：libs/agno/agno/os/interfaces/whatsapp/
class WhatsApp:
    """WhatsApp 集成"""
    # 包含路由、安全、辅助函数
```

## 5. Context 上下文提供者（8种）

### 基类

```python
# 文件：libs/agno/agno/context/provider.py
class ContextProvider(ABC):
    def __init__(
        self,
        id: str,
        *,
        name: str | None = None,
        mode: ContextMode = ContextMode.default,
        model: Model | None = None,
        read: bool = True,
        write: bool = True,
    ): ...

    @abstractmethod
    def query(self, question: str, *, run_context=None) -> Answer: ...
    @abstractmethod
    async def aquery(self, question: str, *, run_context=None) -> Answer: ...
    def update(self, instruction: str, *, run_context=None) -> Answer: ...
    async def aupdate(self, instruction: str, *, run_context=None) -> Answer: ...
    @abstractmethod
    def status(self) -> Status: ...
    @abstractmethod
    async def astatus(self) -> Status: ...
    def get_tools(self) -> list: ...
```

### 上下文模式

```python
# 文件：libs/agno/agno/context/mode.py
class ContextMode(Enum):
    default = "default"  # 提供者推荐的暴露方式
    agent = "agent"      # 包装为子 Agent
    tools = "tools"      # 暴露底层工具
```

### 数据结构

```python
@dataclass
class Status:
    ok: bool
    detail: str = ""

@dataclass
class Document:
    id: str
    name: str
    uri: str | None = None
    source: str | None = None
    snippet: str | None = None

@dataclass
class Answer:
    results: list[Document] = field(default_factory=list)
    text: str | None = None
```

### 所有上下文提供者

| 提供者 | 文件路径 | 说明 |
|--------|----------|------|
| Database | `context/database/provider.py` | 数据库查询 |
| FileSystem | `context/fs/provider.py` | 文件系统访问 |
| GoogleDrive | `context/gdrive/provider.py` | Google Drive 访问 |
| MCP | `context/mcp/provider.py` | MCP 服务器上下文 |
| Slack | `context/slack/provider.py` | Slack 频道/消息 |
| Web | `context/web/provider.py` | Web 搜索（Exa、Parallel） |
| Wiki | `context/wiki/provider.py` | Wiki 知识库 |
| Workspace | `context/workspace/provider.py` | 工作空间文件 |

### Web 提供者详情

```python
# 文件：libs/agno/agno/context/web/
# 支持多种搜索引擎
- exa.py          # Exa 搜索
- exa_mcp.py      # Exa MCP 集成
- parallel.py      # Parallel 搜索
- parallel_mcp.py  # Parallel MCP 集成
- provider.py      # 统一 Web 提供者
```

### Google Drive 工具

```python
# 文件：libs/agno/agno/context/gdrive/tools.py
# 提供 Google Drive 文件操作工具
```

## 6. Culture 文化系统

```python
# 文件：libs/agno/agno/culture/manager.py
@dataclass
class CultureManager:
    """文化知识管理器（实验性功能）"""

    model: Optional[Model] = None
    db: Optional[Union[BaseDb, AsyncBaseDb]] = None
    system_message: Optional[str] = None
    culture_capture_instructions: Optional[str] = None
    additional_instructions: Optional[str] = None

    # 工具控制
    add_knowledge: bool = True
    update_knowledge: bool = True
    delete_knowledge: bool = False
    clear_knowledge: bool = True

    debug_mode: bool = False
```

### CulturalKnowledge 数据结构

```python
# 文件：libs/agno/agno/db/schemas/culture.py
class CulturalKnowledge:
    id: str
    name: str
    knowledge: str
    agent_id: Optional[str]
    team_id: Optional[str]
```

## 7. Registry 注册表模式

```python
# 文件：libs/agno/agno/registry/registry.py
@dataclass
class Registry:
    """管理非序列化对象：工具、模型、数据库、向量数据库、Agent、Team"""

    name: Optional[str] = None
    description: Optional[str] = None
    id: str = field(default_factory=lambda: str(uuid4()))

    tools: List[Any] = field(default_factory=list)
    models: List[Model] = field(default_factory=list)
    dbs: List[BaseDb] = field(default_factory=list)
    vector_dbs: List[VectorDb] = field(default_factory=list)
    schemas: List[Type[BaseModel]] = field(default_factory=list)
    functions: List[Callable] = field(default_factory=list)
    agents: List[Agent] = field(default_factory=list)
    teams: List[Team] = field(default_factory=list)
```

### 核心方法

| 方法 | 说明 |
|------|------|
| `rehydrate_function(func_dict)` | 从字典重建 Function |
| `get_schema(name)` | 获取 Schema |
| `get_db(db_id)` | 获取数据库 |
| `_entrypoint_lookup` | 缓存的入口点查找表 |

## 8. Factory 工厂模式

```python
# 文件：libs/agno/agno/factory/
# 包含各类工厂
```

### 工厂类

| 工厂 | 文件 | 说明 |
|------|------|------|
| AgentFactory | `agent/factory.py` | Agent 工厂 |
| TeamFactory | `team/factory.py` | Team 工厂 |
| WorkflowFactory | `workflow/factory.py` | Workflow 工厂 |
| ReaderFactory | `knowledge/reader/reader_factory.py` | Reader 工厂 |
| ChunkingStrategyFactory | `knowledge/chunking/strategy.py` | 分块策略工厂 |
| MemoryOptimizationStrategyFactory | `memory/strategies/types.py` | 记忆优化策略工厂 |

## 9. Filters DSL

```python
# 文件：libs/agno/agno/filters.py
```

### 过滤表达式

```python
# 基本操作
EQ("field", value)      # 等于
NEQ("field", value)     # 不等于
GT("field", value)      # 大于
GTE("field", value)     # 大于等于
LT("field", value)      # 小于
LTE("field", value)     # 小于等于
IN("field", [values])   # 包含于
CONTAINS("field", value) # 包含
STARTSWITH("field", value) # 前缀匹配

# 逻辑组合
AND(expr1, expr2)       # 逻辑与
OR(expr1, expr2)        # 逻辑或
NOT(expr)               # 逻辑非
```

### FilterExpr 转换

```python
# 文件：libs/agno/agno/db/filter_converter.py
# 将 FilterExpr 转换为各数据库的原生查询格式
```

## 10. Media 媒体类型

```python
# 文件：libs/agno/agno/media.py

class Image:
    url: Optional[str]
    content: Optional[bytes]
    mime_type: Optional[str]

class Video:
    url: Optional[str]
    content: Optional[bytes]
    mime_type: Optional[str]

class Audio:
    url: Optional[str]
    content: Optional[bytes]
    mime_type: Optional[str]

class File:
    url: Optional[str]
    content: Optional[bytes]
    mime_type: Optional[str]
    name: Optional[str]
```

## 11. Guardrails 护栏（3种）

### 基类

```python
# 文件：libs/agno/agno/guardrails/base.py
class BaseGuardrail(ABC):
    @abstractmethod
    def check(self, run_input: Union[RunInput, TeamRunInput]) -> None: ...
    @abstractmethod
    async def async_check(self, run_input: Union[RunInput, TeamRunInput]) -> None: ...
```

### 内置护栏

| 护栏 | 文件 | 说明 |
|------|------|------|
| OpenAIModeration | `guardrails/openai.py` | OpenAI 内容审核 |
| PIIDetection | `guardrails/pii.py` | PII（个人身份信息）检测 |
| PromptInjection | `guardrails/prompt_injection.py` | 提示词注入检测 |

## 12. Eval 评估类型（4种）

### 基类

```python
# 文件：libs/agno/agno/eval/base.py
class BaseEval(ABC):
    @abstractmethod
    def pre_check(self, run_input: Union[RunInput, TeamRunInput]) -> None: ...
    @abstractmethod
    async def async_pre_check(self, run_input: Union[RunInput, TeamRunInput]) -> None: ...
    @abstractmethod
    def post_check(self, run_output: Union[RunOutput, TeamRunOutput]) -> None: ...
    @abstractmethod
    async def async_post_check(self, run_output: Union[RunOutput, TeamRunOutput]) -> None: ...
```

### 内置评估

| 评估 | 文件 | 说明 |
|------|------|------|
| Accuracy | `eval/accuracy.py` | 准确性评估 |
| AgentAsJudge | `eval/agent_as_judge.py` | Agent 作为评判者 |
| Performance | `eval/performance.py` | 性能评估 |
| Reliability | `eval/reliability.py` | 可靠性评估 |

## 13. Reasoning 推理提供者（8种）

```python
# 文件：libs/agno/agno/reasoning/
```

支持 8 种推理提供者，用于增强 Agent 的推理能力。

## 14. Agent 适配器

### Claude 适配器

```python
# 适配 Anthropic Claude 模型
```

### DSPy 适配器

```python
# 适配 DSPy 框架
```

### LangGraph 适配器

```python
# 适配 LangGraph 框架
```

## 15. Compression 压缩管理

```python
# 文件：libs/agno/agno/compression/manager.py
class CompressionManager:
    """管理消息压缩"""
```

## 16. Tracing 追踪系统

```python
# 文件：libs/agno/agno/tracing/
# 提供分布式追踪支持
```

## 17. Remote 远程调用

```python
# 文件：libs/agno/agno/remote/
class RemoteAgent:
    """远程 Agent 调用"""

class RemoteTeam:
    """远程 Team 调用"""

class RemoteWorkflow:
    """远程 Workflow 调用"""

class RemoteDb:
    """远程数据库访问"""
```

## 18. Skills 技能系统

```python
# 文件：libs/agno/agno/skills/
class Skills:
    """技能管理"""
```

## 19. Hooks 钩子系统

```python
# 文件：libs/agno/agno/hooks/
# 提供运行时钩子机制
```

## 20. Run 运行时系统

```python
# 文件：libs/agno/agno/run/
class RunContext:
    """运行上下文"""
    user_id: Optional[str]
    session_id: Optional[str]
    metadata: Optional[Dict]
    dependencies: Optional[Dict]

class RunStatus(str, Enum):
    pending = "pending"
    running = "running"
    completed = "completed"
    error = "error"
    cancelled = "cancelled"
    paused = "paused"
```
