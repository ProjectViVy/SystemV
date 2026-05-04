# agno 框架整体架构分析

## 1. 项目概览

agno 是一个 Python AI Agent 框架，核心代码位于 `libs/agno/agno/` 目录下。框架采用 dataclass-first 设计，支持同步/异步双模式，提供完整的 Agent、Team、Workflow 三层抽象。

## 2. 目录结构

```
libs/agno/agno/
├── agent/          # 核心 Agent 系统（1731行主文件 + 15个辅助模块）
├── agents/         # 预构建 Agent 实现
├── api/            # REST API 层
├── approval/       # 审批流程（HITL 人机交互）
├── client/         # 客户端 SDK
├── cloud/          # 云服务集成
├── compression/    # 上下文压缩管理
├── context/        # 上下文管理
├── culture/        # 文化知识管理（实验性）
├── db/             # 数据库抽象层（BaseDb, AsyncBaseDb）
├── debug.py        # 调试工具
├── eval/           # 评估框架（BaseEval）
├── exceptions.py   # 异常定义
├── factory/        # 工厂模式基础设施（BaseFactory）
├── filters.py      # 过滤器表达式
├── guardrails/     # 护栏系统（BaseGuardrail）
├── hooks/          # 钩子系统
├── integrations/   # 第三方集成
├── knowledge/      # 知识库/RAG 系统（KnowledgeProtocol）
├── learn/          # 学习机器（LearningMachine）
├── media.py        # 媒体类型定义（Audio, File, Image, Video）
├── memory/         # 记忆管理（MemoryManager）
├── metrics.py      # 指标系统（SessionMetrics, MessageMetrics）
├── models/         # 模型提供商（42个提供商）
├── os/             # AgentOS 运行时
├── py.typed        # 类型标记
├── reasoning/      # 推理引擎（ReasoningStep）
├── registry/       # 注册表（Registry）
├── remote/         # 远程 Agent 通信
├── run/            # 运行时数据结构（RunOutput, RunContext, RunEvent）
├── scheduler/      # 任务调度器
├── session/        # 会话管理（AgentSession, TeamSession, WorkflowSession）
├── skills/         # 技能系统（Skills）
├── table.py        # 表格工具
├── team/           # 团队系统
├── tools/          # 工具系统（130+ 工具）
├── tracing/        # 追踪系统
├── utils/          # 工具函数集
├── vectordb/       # 向量数据库抽象
└── workflow/       # 工作流引擎
```

## 3. 核心设计模式

### 3.1 Dataclass-First 模式

框架的核心类（Agent、Model、RunOutput 等）全部使用 Python `@dataclass` 装饰器定义，而非 Pydantic BaseModel。这提供了：
- 更低的运行时开销
- 更灵活的字段默认值控制
- 通过手动 `__init__` 实现自定义初始化逻辑

```python
@dataclass(init=False)
class Agent:
    model: Optional[Model] = None
    name: Optional[str] = None
    # ... 约95个配置字段
```

### 3.2 Protocol-Based 接口

框架使用 Python `Protocol` 定义运行时可检查的接口契约：

- **AgentProtocol** (`agent/protocol.py`): Agent 的最小接口，包含 `id`, `name`, `arun()` 属性和方法
- **KnowledgeProtocol** (`knowledge/protocol.py`): 知识库接口
- 其他 Protocol 用于 DB、VectorDb 等组件

```python
@runtime_checkable
class AgentProtocol(Protocol):
    @property
    def id(self) -> str: ...
    def arun(self, input, *, stream=None, ...) -> Union[RunOutput, AsyncIterator[RunOutputEvent]]: ...
```

### 3.3 ABC 抽象基类

Model 系统使用 ABC 定义严格的接口：

```python
@dataclass
class Model(ABC):
    id: str
    # ... 配置字段

    @abstractmethod
    def invoke(self, *args, **kwargs) -> ModelResponse: ...
    @abstractmethod
    async def ainvoke(self, *args, **kwargs) -> ModelResponse: ...
    @abstractmethod
    def invoke_stream(self, *args, **kwargs) -> Iterator[ModelResponse]: ...
    @abstractmethod
    def ainvoke_stream(self, *args, **kwargs) -> AsyncIterator[ModelResponse]: ...
    @abstractmethod
    def _parse_provider_response(self, response: Any, **kwargs) -> ModelResponse: ...
    @abstractmethod
    def _parse_provider_response_delta(self, response: Any) -> ModelResponse: ...
```

### 3.4 Manager/Factory/Registry 模式

- **Manager 模式**: `MemoryManager`, `CompressionManager`, `CultureManager`, `SessionSummaryManager` — 管理特定子系统的生命周期
- **Factory 模式**: `AgentFactory`, `BaseFactory` — 按请求动态创建 Agent 实例
- **Registry 模式**: `Registry` — 管理不可序列化对象（tools, models, dbs, vector_dbs, agents, teams），支持工作流重水化

```python
@dataclass
class Registry:
    tools: List[Any]
    models: List[Model]
    dbs: List[BaseDb]
    vector_dbs: List[VectorDb]
    agents: List[Agent]
    teams: List[Team]
```

### 3.5 模块拆分模式

Agent 和 Team 的实现被拆分为多个以 `_` 前缀命名的内部模块，避免单文件过大：

```
agent/
├── agent.py          # 主类定义（@dataclass Agent）
├── _cli.py           # CLI 支持（print_response, REPL）
├── _default_tools.py # 默认工具工厂
├── _hooks.py         # 钩子处理
├── _init.py          # 初始化逻辑
├── _managers.py      # 管理器初始化
├── _messages.py      # 消息构建（系统消息、用户消息）
├── _response.py      # 响应处理
├── _run.py           # 核心运行循环
├── _run_options.py   # 运行选项解析
├── _session.py       # 会话管理
├── _storage.py       # 存储操作
├── _telemetry.py     # 遥测
├── _tools.py         # 工具处理
├── _utils.py         # 内部工具函数
├── factory.py        # AgentFactory
├── protocol.py       # AgentProtocol
└── remote.py         # 远程 Agent
```

## 4. Agent、Team、Workflow 的关系

### 4.1 Agent（基础单元）

- 最小执行单元，封装一个 LLM + 工具 + 配置
- 通过 `agent.run()` / `agent.arun()` 执行任务
- 返回 `RunOutput` 对象
- 支持流式输出（`RunOutputEvent` 迭代器）

### 4.2 Team（协作层）

- 管理多个 Agent 或子 Team 的协作
- 4 种执行模式（`TeamMode`）：
  - `coordinate`: 默认监督模式，leader 选择成员、分配任务、综合响应
  - `route`: 路由模式，leader 路由到专家并直接返回
  - `broadcast`: 广播模式，同时委派给所有成员
  - `tasks`: 自主任务循环，leader 分解目标为共享任务列表
- 与 Agent 共享大量配置字段（session、memory、knowledge 等）
- Team 本身也是一个 dataclass，`members` 可以是 Agent/Team 列表或 callable 工厂

### 4.3 Workflow（编排层）

- 最高层编排，组合 Step、Steps、Loop、Parallel、Condition、Router 等原语
- 每个 Step 可包含 Agent 或 Team 作为执行器
- 支持嵌套 Workflow
- 类型定义：

```python
WorkflowStep = Union[
    Step, Steps, Loop, Parallel, Condition, Router,
    "Workflow",
    Callable[[StepInput], Union[StepOutput, Awaitable[StepOutput], ...]],
]
```

### 4.4 层级关系

```
Workflow
├── Step → Agent / Team
├── Steps → [Step, Step, ...]
├── Loop → [Step, ...] (循环执行)
├── Parallel → [Step, ...] (并行执行)
├── Condition → if/else 分支
└── Router → 动态路由选择
```

## 5. 配置系统

Agent 类拥有约 95 个配置字段，按功能分为：

| 类别 | 字段数 | 主要字段 |
|------|--------|----------|
| Agent 基础 | ~6 | model, name, id, fallback_models |
| 用户/会话 | ~12 | user_id, session_id, session_state, enable_agentic_state |
| 依赖/记忆 | ~8 | dependencies, memory_manager, enable_agentic_memory |
| 历史 | ~4 | add_history_to_context, num_history_runs |
| 知识库 | ~6 | knowledge, knowledge_filters, add_knowledge_to_context |
| 工具 | ~5 | tools, tool_call_limit, tool_choice, tool_hooks |
| 钩子 | ~3 | pre_hooks, post_hooks |
| 推理 | ~5 | reasoning, reasoning_model, reasoning_min_steps |
| 系统消息 | ~10 | system_message, description, instructions, expected_output |
| 用户消息 | ~2 | user_message_role, build_user_context |
| 响应模型 | ~8 | output_schema, parser_model, output_model, structured_outputs |
| 流式 | ~3 | stream, stream_events, store_events |
| 文化/学习 | ~6 | culture_manager, learning, add_learnings_to_context |
| 压缩 | ~2 | compress_tool_results, compression_manager |
| 调试/遥测 | ~3 | debug_mode, telemetry |
| 其他 | ~10 | markdown, followups, save_response_to_file |

配置支持：
- 字符串模板变量替换（`{session_state[key]}`, `{dependencies[key]}`）
- Callable 工厂（tools、knowledge 可以是函数，在运行时动态生成）
- 可调用缓存（`cache_callables`）

## 6. 关键数据流

```
用户输入
  ↓
Agent.run(input)
  ↓
解析 RunOptions → 构建 RunContext
  ↓
加载/创建 Session → 解析依赖
  ↓
构建系统消息（description + instructions + context）
  ↓
构建用户消息（input + dependencies + knowledge）
  ↓
调用 Model（invoke/invoke_stream）
  ↓
处理工具调用（Function → 执行 → 注入结果）
  ↓
解析响应（output_schema / parser_model / output_model）
  ↓
后处理（memory update, culture update, session summary）
  ↓
存储 → 返回 RunOutput
```

## 7. 同步/异步双模式

所有公开方法都提供同步和异步两个版本：
- `run()` / `arun()`
- `print_response()` / `aprint_response()`
- Model: `invoke()` / `ainvoke()`, `invoke_stream()` / `ainvoke_stream()`
- Tool: `Function` 同时维护 `entrypoint` 和 `entrypoint` 的异步版本

## 8. 与 Rust 重写相关的设计要点

1. **dataclass → Rust struct**: Agent 的 ~95 个字段需要映射为 Rust struct + builder pattern
2. **Protocol → trait**: AgentProtocol、KnowledgeProtocol 等映射为 Rust trait
3. **ABC → trait + dyn dispatch**: Model 的 6 个抽象方法映射为 trait 方法
4. **Optional/Union → enum/Option**: Python 的 Union 类型需要 Rust enum 处理
5. **Callable 工厂 → Fn trait**: tools/knowledge 的 callable factory 需要 `Box<dyn Fn>`
6. **同步/异步 → tokio**: 使用 async/await 统一，不再需要双版本
7. **模块拆分保持**: Agent 的 15 个内部模块结构可直接映射为 Rust 的子模块
