# Agno 持久化系统分析

## 概述

Agno 的持久化系统提供了统一的数据库抽象层，支持 13 种存储后端、16 张数据表、完整的会话管理和记忆系统。

## 1. 数据库后端（13种）

### 基类

```python
# 文件：libs/agno/agno/db/base.py
class BaseDb(ABC):
    default_schema_version = "2.0.0"

    def __init__(
        self,
        session_table: Optional[str] = None,
        culture_table: Optional[str] = None,
        memory_table: Optional[str] = None,
        metrics_table: Optional[str] = None,
        eval_table: Optional[str] = None,
        knowledge_table: Optional[str] = None,
        traces_table: Optional[str] = None,
        spans_table: Optional[str] = None,
        versions_table: Optional[str] = None,
        components_table: Optional[str] = None,
        component_configs_table: Optional[str] = None,
        component_links_table: Optional[str] = None,
        learnings_table: Optional[str] = None,
        schedules_table: Optional[str] = None,
        schedule_runs_table: Optional[str] = None,
        approvals_table: Optional[str] = None,
    ): ...

class AsyncBaseDb(ABC):
    # 异步版本，与 BaseDb 相同接口
```

### 所有数据库后端

| 后端 | 文件路径 | 同步 | 异步 | 说明 |
|------|----------|------|------|------|
| SQLite | `db/sqlite/sqlite.py` | 是 | 是 | `db/sqlite/async_sqlite.py` |
| PostgreSQL | `db/postgres/postgres.py` | 是 | 是 | `db/postgres/async_postgres.py` |
| MySQL | `db/mysql/mysql.py` | 是 | 是 | `db/mysql/async_mysql.py` |
| MongoDB | `db/mongo/mongo.py` | 是 | 是 | `db/mongo/async_mongo.py` |
| Redis | `db/redis/redis.py` | 是 | 否 | - |
| JSON | `db/json/json_db.py` | 是 | 否 | 文件存储 |
| In-Memory | `db/in_memory/in_memory_db.py` | 是 | 否 | 内存存储 |
| DynamoDB | `db/dynamo/dynamo.py` | 是 | 否 | AWS DynamoDB |
| Firestore | `db/firestore/firestore.py` | 是 | 否 | Google Firestore |
| GCS JSON | `db/gcs_json/gcs_json_db.py` | 是 | 否 | Google Cloud Storage |
| SingleStore | `db/singlestore/singlestore.py` | 是 | 否 | SingleStore |
| SurrealDB | `db/surrealdb/surrealdb.py` | 是 | 否 | SurrealDB |

## 2. 数据库表（16张）

### 表结构定义

| 表名 | 配置参数 | Schema 文件 | 说明 |
|------|----------|-------------|------|
| `agno_sessions` | `session_table` | `schemas/` | 会话存储 |
| `agno_memories` | `memory_table` | `schemas/memory.py` | 用户记忆 |
| `agno_culture` | `culture_table` | `schemas/culture.py` | 文化知识 |
| `agno_metrics` | `metrics_table` | `schemas/metrics.py` | 运行指标 |
| `agno_eval_runs` | `eval_table` | `schemas/evals.py` | 评估运行 |
| `agno_knowledge` | `knowledge_table` | `schemas/knowledge.py` | 知识内容 |
| `agno_traces` | `traces_table` | - | 追踪记录 |
| `agno_spans` | `spans_table` | - | 追踪跨度 |
| `agno_schema_versions` | `versions_table` | - | Schema 版本 |
| `agno_components` | `components_table` | - | 组件定义 |
| `agno_component_configs` | `component_configs_table` | - | 组件配置 |
| `agno_component_links` | `component_links_table` | - | 组件关联 |
| `agno_learnings` | `learnings_table` | - | 学习数据 |
| `agno_schedules` | `schedules_table` | `schemas/scheduler.py` | 调度任务 |
| `agno_schedule_runs` | `schedule_runs_table` | `schemas/scheduler.py` | 调度运行 |
| `agno_approvals` | `approvals_table` | `schemas/approval.py` | 审批记录 |

### Schema 文件

```
libs/agno/agno/db/schemas/
├── __init__.py
├── approval.py      # 审批 Schema
├── culture.py       # 文化知识 Schema
├── evals.py         # 评估 Schema
├── knowledge.py     # 知识 Schema
├── memory.py        # 记忆 Schema
├── metrics.py       # 指标 Schema
└── scheduler.py     # 调度 Schema
```

## 3. BaseDb 核心方法

### 会话管理

```python
# 会话类型枚举
class SessionType(str, Enum):
    AGENT = "agent"
    TEAM = "team"
    WORKFLOW = "workflow"

# 核心方法
def upsert_session(self, session: Session, deserialize: bool = True) -> Optional[Session]: ...
def get_session(self, session_id: str, session_type: SessionType, user_id=None, deserialize=True) -> Optional[Session]: ...
def get_sessions(self, session_type, component_id=None, user_id=None, limit=20, page=1, ...) -> Tuple[List, int]: ...
def rename_session(self, session_id, session_type, session_name, user_id=None) -> Optional[Session]: ...
def delete_session(self, session_id, user_id=None) -> None: ...
def delete_sessions(self, session_ids: List[str], user_id=None) -> None: ...
```

### 记忆管理

```python
def upsert_user_memory(self, memory: UserMemory, deserialize=True) -> Optional[UserMemory]: ...
def get_user_memory(self, memory_id: str, user_id=None, deserialize=True) -> Optional[UserMemory]: ...
def get_user_memories(self, user_id=None, agent_id=None, team_id=None, ...) -> Tuple[List, int]: ...
def delete_user_memory(self, memory_id: str, user_id=None) -> None: ...
def delete_user_memories(self, memory_ids: List[str], user_id=None) -> None: ...
```

### 知识管理

```python
def get_knowledge_content(self, id: str) -> Optional[KnowledgeRow]: ...
def get_knowledge_contents(self, limit=None, page=None, linked_to=None) -> Tuple[List, int]: ...
def upsert_knowledge_content(self, knowledge_row: KnowledgeRow) -> None: ...
```

### 评估管理

```python
def create_eval_run(self, eval_run: EvalRunRecord) -> Optional[EvalRunRecord]: ...
def get_eval_run(self, eval_run_id: str) -> Optional[EvalRunRecord]: ...
def get_eval_runs(self, limit=None, page=None, agent_id=None, ...) -> Tuple[List, int]: ...
def delete_eval_runs(self, eval_run_ids: List[str]) -> None: ...
def rename_eval_run(self, eval_run_id: str, name: str) -> Optional[EvalRunRecord]: ...
```

### 追踪管理

```python
def upsert_trace(self, trace: Trace) -> None: ...
def get_trace(self, trace_id=None, run_id=None, session_id=None, ...) -> Optional[Trace]: ...
def get_traces(self, run_id=None, session_id=None, limit=20, page=1, ...) -> Tuple[List, int]: ...
def get_trace_stats(self, user_id=None, agent_id=None, ...) -> Tuple[List, int]: ...
def create_span(self, span: Span) -> None: ...
def create_spans(self, spans: List) -> None: ...
def get_span(self, span_id: str) -> Optional[Span]: ...
def get_spans(self, trace_id=None, parent_span_id=None, limit=1000) -> List: ...
```

### 文化知识管理

```python
def upsert_cultural_knowledge(self, cultural_knowledge: CulturalKnowledge) -> Optional[CulturalKnowledge]: ...
def get_cultural_knowledge(self, id: str) -> Optional[CulturalKnowledge]: ...
def get_all_cultural_knowledge(self, name=None, agent_id=None, ...) -> Optional[List]: ...
def delete_cultural_knowledge(self, id: str) -> None: ...
def clear_cultural_knowledge(self) -> None: ...
```

### 组件管理（可选）

```python
def get_component(self, component_id: str, component_type=None) -> Optional[Dict]: ...
def upsert_component(self, component_id: str, ...) -> None: ...
def delete_component(self, component_id: str) -> None: ...
```

### 调度管理

```python
def get_schedule(self, schedule_id: str) -> Optional[Schedule]: ...
def get_schedule_by_name(self, name: str) -> Optional[Schedule]: ...
def get_schedules(self, enabled=None, limit=100, page=1) -> Tuple[List, int]: ...
def create_schedule(self, schedule_data: Dict) -> Optional[Schedule]: ...
def update_schedule(self, schedule_id: str, **kwargs) -> Optional[Schedule]: ...
def delete_schedule(self, schedule_id: str) -> bool: ...
def claim_due_schedule(self, worker_id: str) -> Optional[Schedule]: ...
def release_schedule(self, schedule_id: str, next_run_at=None) -> None: ...
def create_schedule_run(self, run_data: Dict) -> None: ...
def update_schedule_run(self, run_id: str, **kwargs) -> None: ...
def get_schedule_runs(self, schedule_id, limit=20, page=1) -> Tuple[List, int]: ...
```

### 审批管理

```python
def get_approvals(self, run_id=None, status=None, approval_type=None) -> Tuple[List, int]: ...
def create_approval(self, approval_data: Dict) -> Optional[Dict]: ...
def update_approval(self, approval_id: str, **kwargs) -> Optional[Dict]: ...
```

## 4. 会话系统

### 会话类型

```python
# 文件：libs/agno/agno/session/
class AgentSession:
    session_id: str
    agent_id: str
    user_id: Optional[str]
    session_data: Optional[Dict]
    runs: List[RunOutput]
    metadata: Optional[Dict]
    created_at: int
    updated_at: int
    summary: Optional[SessionSummary]

class TeamSession:
    session_id: str
    team_id: str
    user_id: Optional[str]
    session_data: Optional[Dict]
    runs: List[TeamRunOutput]
    # ...

class WorkflowSession:
    session_id: str
    workflow_id: str
    user_id: Optional[str]
    session_data: Optional[Dict]
    runs: List[WorkflowRunOutput]
    # ...
```

### SessionSummary

```python
# 文件：libs/agno/agno/session/summary.py
class SessionSummary:
    summary: str
    topics: List[str]
    # 会话摘要管理器
```

### SessionSummaryManager

```python
# 文件：libs/agno/agno/session/summary.py
class SessionSummaryManager:
    model: Optional[Model]
    # 生成会话摘要
```

## 5. 记忆系统

### MemoryManager

```python
# 文件：libs/agno/agno/memory/manager.py
@dataclass
class MemoryManager:
    model: Optional[Model] = None
    system_message: Optional[str] = None
    memory_capture_instructions: Optional[str] = None
    additional_instructions: Optional[str] = None
    db: Optional[Union[BaseDb, AsyncBaseDb]] = None

    # 工具控制
    add_memory: bool = True
    update_memory: bool = True
    delete_memory: bool = True
    clear_memories: bool = True

    # 记忆优化策略
    enable_memory_search: bool = False
    optimize: bool = False
    optimization_interval: int = 10
```

### 记忆优化策略

```python
# 文件：libs/agno/agno/memory/strategies/
class MemoryOptimizationStrategy(ABC):
    @abstractmethod
    def optimize(self, memories: List[UserMemory], model: Model) -> List[UserMemory]: ...

# 策略类型
class MemoryOptimizationStrategyType(str, Enum):
    SUMMARIZE = "Summarize"

# 具体策略
class SummarizeStrategy(MemoryOptimizationStrategy):
    # 合并和总结相似记忆
```

### UserMemory 数据结构

```python
# 文件：libs/agno/agno/db/schemas/memory.py
class UserMemory:
    memory_id: str
    memory: str
    topics: List[str]
    user_id: str
    agent_id: Optional[str] = None
    team_id: Optional[str] = None
    last_updated: Optional[int] = None
```

## 6. 学习系统

### LearningMachine

```python
# 文件：libs/agno/agno/learn/machine.py
@dataclass
class LearningMachine:
    db: Optional[Union[BaseDb, AsyncBaseDb]] = None
    model: Optional[Model] = None
    knowledge: Optional[Any] = None

    # 6种学习存储
    user_profile: UserProfileInput = False
    user_memory: UserMemoryInput = False
    session_context: SessionContextInput = False
    entity_memory: EntityMemoryInput = False
    learned_knowledge: LearnedKnowledgeInput = False
    decision_log: DecisionLogInput = False

    namespace: str = "global"
    custom_stores: Optional[Dict[str, LearningStore]] = None
    debug_mode: bool = False
```

### 6种学习存储类型

| 存储类型 | 配置类 | 说明 |
|----------|--------|------|
| UserProfile | `UserProfileConfig` | 用户画像 |
| UserMemory | `UserMemoryConfig` | 用户记忆 |
| SessionContext | `SessionContextConfig` | 会话上下文 |
| EntityMemory | `EntityMemoryConfig` | 实体记忆 |
| LearnedKnowledge | `LearnedKnowledgeConfig` | 学习到的知识 |
| DecisionLog | `DecisionLogConfig` | 决策日志 |

### LearningStore 协议

```python
# 文件：libs/agno/agno/learn/stores/protocol.py
class LearningStore(ABC):
    @abstractmethod
    def recall(self, query: str, **kwargs) -> List[str]: ...
    @abstractmethod
    def process(self, run_output: RunOutput, **kwargs) -> None: ...
    @abstractmethod
    def get_tools(self) -> List[Function]: ...
```

### Curator（策展器）

```python
# 文件：libs/agno/agno/learn/curate.py
class Curator:
    # 维护记忆健康
    # 定期清理、合并、优化学习数据
```

## 7. 迁移系统

```python
# 文件：libs/agno/agno/db/migrations/
class MigrationManager:
    # 管理数据库 schema 迁移

# 迁移版本
# libs/agno/agno/db/migrations/versions/
#   v2_3_0.py
#   v2_5_0.py
#   v2_5_6.py
```

## 8. 过滤系统

```python
# 文件：libs/agno/agno/db/filter_converter.py
# 支持 FilterExpr DSL 进行复杂查询过滤
```

### FilterExpr 支持的操作

- `EQ` / `NEQ`：等于/不等于
- `GT` / `GTE`：大于/大于等于
- `LT` / `LTE`：小于/小于等于
- `IN`：包含于列表
- `CONTAINS`：包含子串
- `STARTSWITH`：前缀匹配
- `AND` / `OR` / `NOT`：逻辑组合
