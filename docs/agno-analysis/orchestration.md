# Agno 编排系统分析

## 概述

Agno 的编排系统包含三大核心组件：Team（团队协作）、Workflow（工作流编排）和 Task（任务系统）。支持多种协作模式、复杂工作流步骤类型、CEL 表达式和人机协作（HITL）。

## 1. Team 系统

### Team 类

```python
# 文件：libs/agno/agno/team/team.py
@dataclass(init=False)
class Team:
    members: Union[List[Union[Agent, "Team"]], Callable[..., List]]
    model: Optional[Model] = None
    fallback_models: Optional[List[Union[Model, str]]] = None
    mode: Optional[TeamMode] = None
    respond_directly: bool = False
    delegate_to_all_members: bool = False
    determine_input_for_members: bool = True
    max_iterations: int = 10
```

### Team 模式（4种）

```python
# 文件：libs/agno/agno/team/mode.py
class TeamMode(str, Enum):
    coordinate = "coordinate"  # 默认监督者模式
    route = "route"            # 路由模式
    broadcast = "broadcast"    # 广播模式
    tasks = "tasks"            # 自主任务模式
```

#### Coordinate 模式（默认）
- 领导者选择成员、制定任务、综合响应
- 适用于需要多步协作的复杂任务
- 领导者分析每个成员的输出并生成最终结果

#### Route 模式
- 领导者路由到一个专家，直接返回成员响应
- 适用于请求分类和专家路由场景
- 不需要领导者综合处理

#### Broadcast 模式
- 领导者将同一任务委派给所有成员
- 适用于需要多个视角的场景
- 成员并行执行，领导者汇总结果

#### Tasks 模式
- 自主任务执行，领导者将目标分解为共享任务列表
- 循环执行直到所有任务完成
- 支持最大迭代次数限制（`max_iterations=10`）

### Team 核心属性

| 属性 | 类型 | 说明 |
|------|------|------|
| `members` | `List[Agent/Team]` | 团队成员列表 |
| `model` | `Model` | 团队领导模型 |
| `mode` | `TeamMode` | 执行模式 |
| `respond_directly` | `bool` | 直接返回成员响应 |
| `delegate_to_all_members` | `bool` | 委派给所有成员 |
| `determine_input_for_members` | `bool` | 为成员确定输入 |
| `max_iterations` | `int` | 最大迭代次数（tasks模式） |
| `session_state` | `Dict` | 会话状态 |
| `enable_agentic_state` | `bool` | 启用 Agent 状态更新 |
| `search_past_sessions` | `bool` | 搜索历史会话 |
| `read_chat_history` | `bool` | 读取聊天历史 |
| `share_member_interactions` | `bool` | 共享成员交互 |

### Team 子模块

| 模块 | 文件 | 说明 |
|------|------|------|
| `_run.py` | `team/_run.py` | 运行逻辑 |
| `_messages.py` | `team/_messages.py` | 消息处理 |
| `_tools.py` | `team/_tools.py` | 工具管理 |
| `_session.py` | `team/_session.py` | 会话管理 |
| `_storage.py` | `team/_storage.py` | 存储管理 |
| `_response.py` | `team/_response.py` | 响应处理 |
| `_managers.py` | `team/_managers.py` | 管理器 |
| `_hooks.py` | `team/_hooks.py` | 钩子函数 |
| `_default_tools.py` | `team/_default_tools.py` | 默认工具 |
| `_task_tools.py` | `team/_task_tools.py` | 任务工具 |
| `task.py` | `team/task.py` | 任务定义 |
| `factory.py` | `team/factory.py` | 工厂模式 |
| `remote.py` | `team/remote.py` | 远程团队 |

## 2. Workflow 系统

### Workflow 类

```python
# 文件：libs/agno/agno/workflow/workflow.py
@dataclass
class Workflow:
    # 步骤类型映射
    STEP_TYPE_MAPPING = {
        Step: StepType.STEP,
        Steps: StepType.STEPS,
        Loop: StepType.LOOP,
        Parallel: StepType.PARALLEL,
        Condition: StepType.CONDITION,
        Router: StepType.ROUTER,
    }
```

### 步骤类型（6种）

#### Step（单步）
```python
# 文件：libs/agno/agno/workflow/step.py
class Step:
    name: str
    agent: Optional[Agent] = None
    team: Optional[Team] = None
    executor: Optional[Callable] = None
    requires_confirmation: bool = False
    requires_user_input: bool = False
    requires_output_review: bool = False
```

#### Steps（顺序步骤）
```python
# 文件：libs/agno/agno/workflow/steps.py
class Steps:
    name: str
    steps: List[WorkflowStep]
    # 按顺序执行多个步骤
```

#### Loop（循环）
```python
# 文件：libs/agno/agno/workflow/loop.py
class Loop:
    name: str
    steps: List[WorkflowStep]
    end_condition: Optional[Union[str, Callable]] = None  # CEL 表达式或函数
    max_iterations: int = 10
```

#### Parallel（并行）
```python
# 文件：libs/agno/agno/workflow/parallel.py
class Parallel:
    name: str
    steps: List[WorkflowStep]
    # 并行执行所有步骤
```

#### Condition（条件）
```python
# 文件：libs/agno/agno/workflow/condition.py
class Condition:
    name: str
    evaluator: Union[str, Callable]  # CEL 表达式或函数
    steps: List[WorkflowStep]        # 条件为真时执行
    else_steps: List[WorkflowStep]   # 条件为假时执行
```

#### Router（路由器）
```python
# 文件：libs/agno/agno/workflow/router.py
class Router:
    name: str
    selector: Union[str, Callable]  # CEL 表达式或函数
    choices: Dict[str, WorkflowStep]  # 路由映射
    requires_user_input: bool = False  # 用户选择路由
```

### 步骤类型枚举

```python
# 文件：libs/agno/agno/workflow/types.py
class StepType(str, Enum):
    STEP = "Step"
    STEPS = "Steps"
    LOOP = "Loop"
    PARALLEL = "Parallel"
    CONDITION = "Condition"
    ROUTER = "Router"
```

### 步骤数据类型

```python
@dataclass
class StepInput:
    input: Any
    previous_step_content: Any = None
    previous_step_outputs: Dict[str, StepOutput] = field(default_factory=dict)
    additional_data: Dict[str, Any] = field(default_factory=dict)

@dataclass
class StepOutput:
    content: Any
    step_name: str = ""
    success: bool = True
    images: List[Image] = field(default_factory=list)
    videos: List[Video] = field(default_factory=list)
    audio: List[Audio] = field(default_factory=list)
    files: List[File] = field(default_factory=list)
```

## 3. CEL 表达式支持

```python
# 文件：libs/agno/agno/workflow/cel.py
```

### 功能

- 基于 [CEL 规范](https://github.com/google/cel-spec)
- 使用 `cel-python` 库实现
- 支持在 Condition、Loop、Router 中使用表达式

### 公共函数

| 函数 | 说明 |
|------|------|
| `validate_cel_expression(expr)` | 验证 CEL 表达式 |
| `is_cel_expression(value)` | 判断字符串是否为 CEL 表达式 |
| `evaluate_cel_condition_evaluator(expr, step_input, session_state)` | 评估条件表达式 |
| `evaluate_cel_loop_end_condition(expr, iteration_results, ...)` | 评估循环终止条件 |
| `evaluate_cel_router_selector(expr, step_input, ...)` | 评估路由选择器 |

### 上下文变量

#### Condition/Router 上下文
```python
{
    "input": str,                    # 工作流输入
    "previous_step_content": str,    # 上一步内容
    "previous_step_outputs": Dict,   # 所有上一步输出
    "additional_data": Dict,         # 附加数据
    "session_state": Dict,           # 会话状态
    "step_choices": List[str],       # Router 可选项
}
```

#### Loop 上下文
```python
{
    "current_iteration": int,        # 当前迭代次数
    "max_iterations": int,           # 最大迭代次数
    "all_success": bool,             # 是否全部成功
    "last_step_content": str,        # 最后一步内容
    "step_outputs": Dict,            # 步骤输出映射
}
```

### CEL vs 函数名判断

```python
def is_cel_expression(value: str) -> bool:
    # 简单标识符（如 my_evaluator）返回 False
    # 包含操作符、点、括号等返回 True
    if _IDENTIFIER_RE.match(value):
        return False
    return any(indicator in value for indicator in _CEL_INDICATORS)
```

## 4. HITL（人机协作）

```python
# 文件：libs/agno/agno/workflow/utils/hitl.py
```

### 暂停类型

#### 1. 步骤确认暂停（Step Confirmation）
```python
class Step:
    requires_confirmation: bool = False
    confirmation_message: Optional[str] = None
```

#### 2. 用户输入暂停（User Input）
```python
class Step:
    requires_user_input: bool = False
    user_input_message: Optional[str] = None
    user_input_schema: Optional[List[InputField]] = None
```

#### 3. 输出审查暂停（Output Review）
```python
class Step:
    requires_output_review: bool = False  # 也支持 Callable[[StepOutput], bool]
```

#### 4. 路由选择暂停（Router Selection）
```python
class Router:
    requires_user_input: bool = False  # 用户手动选择路由
```

#### 5. 执行器暂停（Executor Pause）
Agent/Team 工具级别的 HITL 暂停。

### 暂停状态管理

```python
@dataclass
class StepPauseResult:
    should_pause: bool = False
    step_requirement: Optional[StepRequirement] = None

class PauseKind(str, Enum):
    STEP = "step"          # 步骤级暂停
    EXECUTOR = "executor"  # 执行器级暂停
```

### HITL 核心函数

| 函数 | 说明 |
|------|------|
| `step_pause_status(step, step_index, step_input, step_type)` | 检查是否需要暂停 |
| `create_step_paused_event(...)` | 创建步骤暂停事件 |
| `create_router_paused_event(...)` | 创建路由暂停事件 |
| `apply_pause_state(...)` | 应用暂停状态 |
| `save_paused_session(...)` | 保存暂停会话 |
| `check_output_review_status(...)` | 检查输出审查状态 |
| `check_timeout(step_requirement)` | 检查超时 |
| `apply_post_execution_pause_state(...)` | 执行后暂停状态 |
| `is_executor_pause(step_output)` | 判断是否为执行器暂停 |
| `resolve_executor_pause(step, workflow_run_response)` | 解析执行器暂停 |
| `apply_executor_pause(...)` | 应用执行器暂停 |
| `create_executor_paused_event(...)` | 创建执行器暂停事件 |

### 超时处理

```python
def check_timeout(step_requirement: StepRequirement) -> Optional[str]:
    # 返回 on_timeout 动作："cancel"、"skip"、"approve"
    if step_requirement.timeout_at is None:
        return None
    if datetime.now(timezone.utc) >= step_requirement.timeout_at:
        return step_requirement.on_timeout
    return None
```

## 5. Task 系统

```python
# 文件：libs/agno/agno/team/task.py
```

### 任务工具

```python
# 文件：libs/agno/agno/team/_task_tools.py
```

任务系统主要用于 `TeamMode.tasks` 模式，支持：
- 任务分解与创建
- 任务分配给成员
- 任务状态跟踪
- 共享任务列表
- 循环执行直到完成

## 6. 工作流执行流程

```
[用户输入] --> [Workflow.execute/execute_stream]
                    |
                    v
            [Session 管理]
                    |
                    v
            [遍历 Steps]
                    |
        +-----------+-----------+
        |           |           |
    [Step]      [Condition]   [Router]
        |           |           |
    [执行Agent]  [CEL评估]    [路由选择]
        |           |           |
    [检查HITL]  [分支执行]    [执行目标Step]
        |           |           |
        +-----------+-----------+
                    |
                    v
            [收集 StepOutput]
                    |
                    v
            [生成 WorkflowRunOutput]
                    |
                    v
            [保存 Session]
```

## 7. 关键设计模式

### 工厂模式
- `TeamFactory`：`libs/agno/agno/team/factory.py`
- `WorkflowFactory`：`libs/agno/agno/workflow/factory.py`

### 协议模式
- 步骤类型通过 `WorkflowStep` 联合类型统一
- 支持 Step、Steps、Loop、Parallel、Condition、Router、嵌套 Workflow、Callable

### 异步支持
- 所有公共方法都有同步和异步变体
- `execute` / `aexecute`
- `execute_stream` / `aexecute_stream`
- `continue_run` / `acontinue_run`
