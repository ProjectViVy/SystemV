# Agno 调度系统分析

## 概述

Agno 的调度系统提供了基于 Cron 的定时任务调度能力，支持通过 REST API 和 CLI 管理调度任务，包含调度管理器、执行器和轮询器三个核心组件。

## 1. 系统架构

```
+-------------------+     +-------------------+     +-------------------+
| ScheduleManager   | --> | Database          | <-- | SchedulePoller    |
| (管理API)          |     | (agno_schedules)  |     | (轮询执行)         |
+-------------------+     +-------------------+     +-------------------+
                                    |                        |
                                    v                        v
                          +-------------------+     +-------------------+
                          | ScheduleRun       | --> | ScheduleExecutor  |
                          | (运行记录)         |     | (HTTP请求执行)     |
                          +-------------------+     +-------------------+
```

## 2. ScheduleManager

```python
# 文件：libs/agno/agno/scheduler/manager.py
class ScheduleManager:
    """直接数据库访问的调度管理 API"""

    def __init__(self, db: Any) -> None: ...
    def close(self) -> None: ...
```

### 同步 API

| 方法 | 签名 | 说明 |
|------|------|------|
| `create` | `(name, cron, endpoint, method, description, payload, timezone, timeout_seconds, max_retries, retry_delay_seconds, if_exists) -> Schedule` | 创建调度 |
| `list` | `(enabled, limit, page) -> List[Schedule]` | 列出调度 |
| `get` | `(schedule_id) -> Optional[Schedule]` | 获取调度 |
| `update` | `(schedule_id, **kwargs) -> Optional[Schedule]` | 更新调度 |
| `delete` | `(schedule_id) -> bool` | 删除调度 |
| `enable` | `(schedule_id) -> Optional[Schedule]` | 启用调度 |
| `disable` | `(schedule_id) -> Optional[Schedule]` | 禁用调度 |
| `trigger` | `(schedule_id) -> None` | 手动触发 |
| `get_runs` | `(schedule_id, limit, page) -> List[ScheduleRun]` | 获取运行历史 |

### 异步 API

| 方法 | 说明 |
|------|------|
| `acreate` | 异步创建 |
| `alist` | 异步列出 |
| `aget` | 异步获取 |
| `aupdate` | 异步更新 |
| `adelete` | 异步删除 |
| `aenable` | 异步启用 |
| `adisable` | 异步禁用 |
| `aget_runs` | 异步获取运行历史 |

### 创建调度参数

```python
def create(
    self,
    name: str,                    # 调度名称（唯一）
    cron: str,                    # Cron 表达式
    endpoint: str,                # API 端点（如 /agents/{id}/runs）
    method: str = "POST",         # HTTP 方法
    description: Optional[str] = None,
    payload: Optional[Dict[str, Any]] = None,  # 请求体
    timezone: str = "UTC",        # 时区
    timeout_seconds: int = 3600,  # 超时时间
    max_retries: int = 0,         # 最大重试次数
    retry_delay_seconds: int = 60, # 重试延迟
    if_exists: str = "raise",     # 存在时行为："raise"/"skip"/"update"
) -> Schedule
```

### Schedule 数据结构

```python
# 文件：libs/agno/agno/db/schemas/scheduler.py
@dataclass
class Schedule:
    id: str
    name: str
    description: Optional[str]
    method: str                   # HTTP 方法
    endpoint: str                 # API 端点
    payload: Optional[Dict]       # 请求体
    cron_expr: str               # Cron 表达式
    timezone: str                # 时区
    timeout_seconds: int         # 超时
    max_retries: int             # 最大重试
    retry_delay_seconds: int     # 重试延迟
    enabled: bool                # 是否启用
    next_run_at: Optional[int]   # 下次运行时间
    locked_by: Optional[str]     # 锁定工作者
    locked_at: Optional[int]     # 锁定时间
    created_at: int              # 创建时间
    updated_at: Optional[int]    # 更新时间
```

### ScheduleRun 数据结构

```python
@dataclass
class ScheduleRun:
    id: str
    schedule_id: str
    attempt: int                  # 尝试次数
    triggered_at: int             # 触发时间
    completed_at: Optional[int]   # 完成时间
    status: str                   # running/success/failed/paused/cancelled
    status_code: Optional[int]    # HTTP 状态码
    run_id: Optional[str]         # 运行 ID
    session_id: Optional[str]     # 会话 ID
    error: Optional[str]          # 错误信息
    input: Optional[Dict]         # 输入
    output: Optional[Dict]        # 输出
    requirements: Optional[List]  # HITL 需求
    created_at: int
```

## 3. ScheduleExecutor

```python
# 文件：libs/agno/agno/scheduler/executor.py
class ScheduleExecutor:
    """执行调度任务的 HTTP 请求执行器"""

    def __init__(
        self,
        base_url: str,                    # AgentOS 服务地址
        internal_service_token: str,      # 内部服务令牌
        timeout: int = 3600,              # 默认超时
        poll_interval: int = 30,          # 轮询间隔
    ) -> None: ...
```

### 执行流程

```python
async def execute(
    self,
    schedule: Union[Schedule, Dict[str, Any]],
    db: Any,
    release_schedule: bool = True,
) -> Dict[str, Any]:
    """
    1. 创建 ScheduleRun 记录
    2. 调用 _call_endpoint 发送 HTTP 请求
    3. 对于运行端点（/agents/*/runs 等），使用后台运行模式
    4. 支持重试逻辑
    5. 更新 ScheduleRun 状态
    6. 释放调度锁并计算下次运行时间
    """
```

### 端点类型检测

```python
# 正则匹配运行端点
_RUN_ENDPOINT_RE = re.compile(r"^/(agents|teams|workflows)/([^/]+)/runs/?$")

# 终态状态
_TERMINAL_STATUSES = {"COMPLETED", "CANCELLED", "ERROR", "PAUSED"}
```

### 两种执行模式

#### 1. 简单请求模式
```python
async def _simple_request(self, client, method, url, headers, payload):
    # 直接发送 HTTP 请求并返回结果
```

#### 2. 后台运行模式
```python
async def _background_run(self, client, url, headers, payload, resource_type, resource_id, timeout_seconds):
    """
    1. 发送 background=true 的请求
    2. 获取 run_id 和 session_id
    3. 轮询运行状态直到终态
    """
```

### 轮询机制

```python
async def _poll_run(self, client, headers, resource_type, resource_id, run_id, session_id, timeout_seconds):
    """
    轮询 /{resource_type}/{resource_id}/runs/{run_id} 端点
    直到状态为 COMPLETED/CANCELLED/ERROR/PAUSED
    支持超时检测
    """
```

## 4. SchedulePoller

```python
# 文件：libs/agno/agno/scheduler/poller.py
class SchedulePoller:
    """定期轮询数据库获取到期调度并执行"""

    def __init__(
        self,
        db: Any,                          # 数据库适配器
        executor: Any,                    # ScheduleExecutor
        poll_interval: int = 15,          # 轮询间隔（秒）
        worker_id: Optional[str] = None,  # 工作者 ID
        max_concurrent: int = 10,         # 最大并发数
        stop_timeout: int = 30,           # 停止超时
    ) -> None: ...
```

### 核心方法

| 方法 | 说明 |
|------|------|
| `start()` | 启动轮询循环（后台任务） |
| `stop()` | 优雅停止并取消执行中任务 |
| `trigger(schedule_id)` | 手动触发调度 |

### 轮询循环

```python
async def _poll_loop(self) -> None:
    """主循环：先轮询，再睡眠"""
    while self._running:
        await self._poll_once()
        await asyncio.sleep(self.poll_interval)

async def _poll_once(self) -> None:
    """紧密循环获取到期调度"""
    while self._running:
        # 并发限制检查
        if len(self._in_flight) >= self.max_concurrent:
            break
        # 获取并认领到期调度
        schedule = await self.db.claim_due_schedule(self.worker_id)
        if schedule is None:
            break
        # 创建异步任务执行
        task = asyncio.create_task(self._execute_safe(sched))
        self._in_flight.add(task)
```

### 并发控制

- 使用 `asyncio.Task` 并发执行
- `max_concurrent` 限制最大并发数
- `_in_flight` 集合跟踪执行中任务
- 优雅停止时取消所有执行中任务

## 5. Cron 支持

```python
# 文件：libs/agno/agno/scheduler/cron.py

def validate_cron_expr(cron: str) -> bool:
    """验证 Cron 表达式有效性"""

def validate_timezone(timezone: str) -> bool:
    """验证时区有效性"""

def compute_next_run(cron: str, timezone: str) -> int:
    """计算下次运行时间（Unix 时间戳）"""
```

## 6. CLI 管理

```python
# 文件：libs/agno/agno/scheduler/cli.py
class SchedulerConsole:
    """Rich 终端输出的调度管理控制台"""

    def __init__(self, manager: ScheduleManager) -> None: ...

    @classmethod
    def from_db(cls, db: Any) -> "SchedulerConsole": ...

    def show_schedules(self, enabled=None) -> List[Schedule]:
        """显示所有调度（Rich 表格）"""

    def show_schedule(self, schedule_id: str) -> Optional[Schedule]:
        """显示单个调度详情（Rich 面板）"""

    def show_runs(self, schedule_id: str, limit=20) -> List[ScheduleRun]:
        """显示运行历史（Rich 表格）"""

    def create_and_show(self, name, cron, endpoint, ...) -> Schedule:
        """创建并显示调度"""
```

### CLI 命令示例

```python
# 创建调度控制台
console = SchedulerConsole.from_db(db)

# 显示所有调度
console.show_schedules()

# 显示单个调度
console.show_schedule(schedule_id="...")

# 显示运行历史
console.show_runs(schedule_id="...")

# 创建调度
console.create_and_show(
    name="daily-report",
    cron="0 9 * * *",
    endpoint="/agents/report-agent/runs",
    payload={"message": "生成日报"}
)
```

## 7. REST API 集成

```python
# 文件：libs/agno/agno/os/routers/schedules/router.py
# 调度相关的 REST API 端点

GET    /schedules              # 列出调度
POST   /schedules              # 创建调度
GET    /schedules/{id}         # 获取调度
PUT    /schedules/{id}         # 更新调度
DELETE /schedules/{id}         # 删除调度
POST   /schedules/{id}/trigger # 手动触发
GET    /schedules/{id}/runs    # 获取运行历史
```

## 8. 内部服务令牌

调度执行器使用内部服务令牌进行认证：

```python
# 文件：libs/agno/agno/os/auth.py
INTERNAL_SERVICE_SCOPES: List[str] = [
    "agents:read",
    "agents:run",
    "teams:read",
    "teams:run",
    "workflows:read",
    "workflows:run",
    "schedules:read",
    "schedules:write",
    "schedules:delete",
]
```

## 9. 调度锁机制

```
1. claim_due_schedule(worker_id) - 原子认领到期调度
   - 设置 locked_by 和 locked_at
   - 返回锁定的调度

2. release_schedule(schedule_id, next_run_at) - 释放锁
   - 清除 locked_by 和 locked_at
   - 更新 next_run_at
```

## 10. 完整执行流程

```
[SchedulePoller._poll_loop]
        |
        v
[db.claim_due_schedule(worker_id)]  -- 认领到期调度
        |
        v
[asyncio.create_task(_execute_safe)]  -- 创建异步任务
        |
        v
[ScheduleExecutor.execute]
        |
        +---> [_call_endpoint]
        |         |
        |         +---> 简单请求 (_simple_request)
        |         |
        |         +---> 后台运行 (_background_run)
        |                    |
        |                    +---> [_poll_run] -- 轮询直到终态
        |
        +---> 更新 ScheduleRun 状态
        |
        +---> 释放调度锁 (release_schedule)
        |
        +---> 计算下次运行时间 (compute_next_run)
```
