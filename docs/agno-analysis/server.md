# Agno API/Server 分析

## 概述

Agno 的服务器系统基于 FastAPI 构建，提供了完整的 REST API、WebSocket 支持、JWT 认证、MCP 服务器集成以及多种通信接口（A2A、AG-UI、Slack、Telegram、WhatsApp）。

## 1. FastAPI 应用结构

### AgentOS 类

```python
# 文件：libs/agno/agno/os/app.py
class AgentOS:
    """AgentOS 是 Agno 的核心应用类"""

    def __init__(
        self,
        id: Optional[str] = None,
        name: Optional[str] = None,
        description: Optional[str] = None,
        agents: Optional[List[Agent]] = None,
        teams: Optional[List[Team]] = None,
        workflows: Optional[List[Workflow]] = None,
        interfaces: Optional[List[BaseInterface]] = None,
        db: Optional[BaseDb] = None,
        dbs: Optional[Dict[str, List[BaseDb]]] = None,
        config: Optional[AgentOSConfig] = None,
        authorization: bool = False,
        authorization_config: Optional[AuthorizationConfig] = None,
        # ...
    ): ...
```

### 应用创建流程

```python
def get_app(self) -> FastAPI:
    """
    1. 创建 FastAPI 应用
    2. 添加中间件（JWT、CORS、Trailing Slash）
    3. 注册路由
    4. 初始化数据库
    5. 设置生命周期事件
    """
```

### 配置类

```python
# 文件：libs/agno/agno/os/config.py
class AgentOSConfig:
    available_models: List[Model]
    chat: Optional[ChatConfig]
    session: Optional[SessionConfig]
    memory: Optional[MemoryConfig]
    knowledge: Optional[KnowledgeConfig]
    evals: Optional[EvalsConfig]
    metrics: Optional[MetricsConfig]
    traces: Optional[TracesConfig]
```

## 2. REST API 路由

### 路由模块结构

```
libs/agno/agno/os/routers/
├── agents/
│   ├── router.py      # Agent 路由
│   └── schema.py      # Agent Schema
├── teams/
│   ├── router.py      # Team 路由
│   └── schema.py
├── workflows/
│   ├── router.py      # Workflow 路由
│   └── schema.py
├── session/
│   └── session.py     # 会话路由
├── memory/
│   ├── memory.py      # 记忆路由
│   └── schemas.py
├── knowledge/
│   ├── knowledge.py   # 知识路由
│   └── schemas.py
├── evals/
│   ├── evals.py       # 评估路由
│   ├── schemas.py
│   └── utils.py
├── traces/
│   ├── traces.py      # 追踪路由
│   └── schemas.py
├── schedules/
│   ├── router.py      # 调度路由
│   └── schema.py
├── approvals/
│   ├── router.py      # 审批路由
│   └── schema.py
├── metrics/
│   ├── metrics.py     # 指标路由
│   └── schemas.py
├── components/
│   └── components.py  # 组件路由
├── registry/
│   └── registry.py    # 注册表路由
├── database.py        # 数据库路由
├── health.py          # 健康检查
└── home.py            # 首页
```

### 核心路由

#### 基础路由

```python
# 文件：libs/agno/agno/os/router.py
GET /config     # 获取 OS 配置
GET /models     # 获取可用模型
GET /info       # 获取 OS 信息（无需认证）
```

#### Agent 路由

```python
GET    /agents                    # 列出所有 Agent
GET    /agents/{agent_id}         # 获取 Agent 详情
POST   /agents/{agent_id}/runs    # 创建 Agent 运行
GET    /agents/{agent_id}/runs    # 获取 Agent 运行历史
GET    /agents/{agent_id}/runs/{run_id}  # 获取特定运行
```

#### Team 路由

```python
GET    /teams                     # 列出所有 Team
GET    /teams/{team_id}           # 获取 Team 详情
POST   /teams/{team_id}/runs      # 创建 Team 运行
GET    /teams/{team_id}/runs      # 获取 Team 运行历史
```

#### Workflow 路由

```python
GET    /workflows                 # 列出所有 Workflow
GET    /workflows/{workflow_id}   # 获取 Workflow 详情
POST   /workflows/{workflow_id}/runs  # 创建 Workflow 运行
GET    /workflows/{workflow_id}/runs  # 获取 Workflow 运行历史
```

#### Session 路由

```python
GET    /sessions                  # 列出会话
GET    /sessions/{session_id}     # 获取会话详情
POST   /sessions                  # 创建会话
PUT    /sessions/{session_id}     # 更新会话
DELETE /sessions/{session_id}     # 删除会话
```

#### Memory 路由

```python
GET    /memories                  # 列出记忆
GET    /memories/{memory_id}      # 获取记忆详情
POST   /memories                  # 创建记忆
PUT    /memories/{memory_id}      # 更新记忆
DELETE /memories/{memory_id}      # 删除记忆
```

#### Knowledge 路由

```python
GET    /knowledge                 # 列出知识内容
POST   /knowledge                 # 添加知识内容
DELETE /knowledge/{id}            # 删除知识内容
```

#### Evals 路由

```python
GET    /evals                     # 列出评估运行
GET    /evals/{eval_id}           # 获取评估详情
DELETE /evals/{eval_id}           # 删除评估
```

#### Traces 路由

```python
GET    /traces                    # 列出追踪
GET    /traces/{trace_id}         # 获取追踪详情
GET    /traces/stats              # 追踪统计
```

#### Schedules 路由

```python
GET    /schedules                 # 列出调度
POST   /schedules                 # 创建调度
GET    /schedules/{id}            # 获取调度详情
PUT    /schedules/{id}            # 更新调度
DELETE /schedules/{id}            # 删除调度
POST   /schedules/{id}/trigger    # 手动触发
GET    /schedules/{id}/runs       # 运行历史
```

#### Approvals 路由

```python
GET    /approvals                 # 列出审批
POST   /approvals                 # 创建审批
PUT    /approvals/{id}            # 更新审批
```

## 3. WebSocket 支持

```python
# 文件：libs/agno/agno/os/router.py
@ws_router.websocket("/workflows/ws")
async def workflow_websocket_endpoint(websocket: WebSocket):
    """
    WebSocket 端点用于接收实时工作流事件

    支持的动作：
    - authenticate: 认证
    - ping: 心跳
    - start-workflow: 启动工作流
    - reconnect: 重新连接/订阅
    """
```

### WebSocket 消息格式

```json
// 认证
{"action": "authenticate", "token": "..."}

// 启动工作流
{"action": "start-workflow", "workflow_id": "...", "message": "..."}

// 重新连接
{"action": "reconnect", "run_id": "...", "session_id": "..."}

// 心跳
{"action": "ping"}
```

### WebSocket 管理器

```python
# 文件：libs/agno/agno/os/managers.py
class WebSocketHandler:
    """管理 WebSocket 连接和事件广播"""
```

## 4. JWT 认证

### 认证中间件

```python
# 文件：libs/agno/agno/os/middleware/jwt.py
class JWTMiddleware:
    """JWT 认证中间件"""

    def __init__(
        self,
        app,
        verification_keys: Optional[List[str]] = None,
        jwks_file: Optional[str] = None,
        algorithm: str = "RS256",
        authorization: bool = False,
        verify_audience: bool = False,
    ): ...
```

### 认证依赖

```python
# 文件：libs/agno/agno/os/auth.py
def get_authentication_dependency(settings: AgnoAPISettings):
    """创建 FastAPI 认证依赖"""

def validate_websocket_token(token: str, settings: AgnoAPISettings) -> bool:
    """验证 WebSocket 令牌"""

def get_accessible_resources(request: Request, resource_type: str) -> Set[str]:
    """获取用户可访问的资源 ID"""

def filter_resources_by_access(request: Request, resources: List, resource_type: str) -> List:
    """按访问权限过滤资源"""

def check_resource_access(request: Request, resource_id: str, resource_type: str, action: str) -> bool:
    """检查资源访问权限"""

def require_resource_access(resource_type: str, action: str, resource_id_param: str):
    """创建资源访问检查依赖"""

def require_approval_resolved(db: Any) -> Any:
    """创建审批解决检查依赖"""
```

### 权限范围（Scopes）

```python
# 内部服务令牌范围
INTERNAL_SERVICE_SCOPES = [
    "agents:read", "agents:run",
    "teams:read", "teams:run",
    "workflows:read", "workflows:run",
    "schedules:read", "schedules:write", "schedules:delete",
]

# JWT 范围格式
# "agent-os:{os_id}:agents:{agent_id}:read"
# "agent-os:{os_id}:agents:{agent_id}:run"
# "admin" - 通配符访问
```

## 5. MCP 服务器集成

```python
# 文件：libs/agno/agno/os/mcp.py
def get_mcp_server(os: "AgentOS") -> StarletteWithLifespan:
    """创建 MCP 服务器"""
```

### MCP 工具

#### 核心工具

| 工具名 | 说明 |
|--------|------|
| `get_agentos_config` | 获取 AgentOS 配置 |
| `run_agent` | 运行 Agent |
| `run_team` | 运行 Team |
| `run_workflow` | 运行 Workflow |

#### 会话管理工具

| 工具名 | 说明 |
|--------|------|
| `get_sessions` | 获取会话列表 |
| `get_session` | 获取会话详情 |
| `create_session` | 创建会话 |
| `get_session_runs` | 获取会话运行 |
| `get_session_run` | 获取特定运行 |
| `rename_session` | 重命名会话 |
| `update_session` | 更新会话 |
| `delete_session` | 删除会话 |
| `delete_sessions` | 批量删除会话 |

#### 记忆管理工具

| 工具名 | 说明 |
|--------|------|
| `create_memory` | 创建记忆 |
| `get_memory` | 获取记忆 |
| `get_memories` | 获取记忆列表 |
| `update_memory` | 更新记忆 |
| `delete_memory` | 删除记忆 |
| `delete_memories` | 批量删除记忆 |

### MCP 传输

```python
# 使用 Streamable HTTP 传输（现代 MCP 标准）
mcp_app = mcp.http_app(path="/mcp")
```

## 6. 接口系统

### 接口基类

```python
# 文件：libs/agno/agno/os/interfaces/base.py
class BaseInterface:
    type: str
    version: str
    prefix: str
```

### A2A（Agent-to-Agent）

```python
# 文件：libs/agno/agno/os/interfaces/a2a/
class A2A(BaseInterface):
    """Agent 间通信协议"""
    type = "a2a"
```

### AG-UI

```python
# 文件：libs/agno/agno/os/interfaces/agui/
class AGUI(BaseInterface):
    """Agent-UI 通信协议"""
    type = "agui"
```

### Slack

```python
# 文件：libs/agno/agno/os/interfaces/slack/
class Slack(BaseInterface):
    """Slack 集成"""
    type = "slack"
```

### Telegram

```python
# 文件：libs/agno/agno/os/interfaces/telegram/
class Telegram(BaseInterface):
    """Telegram 集成"""
    type = "telegram"
```

### WhatsApp

```python
# 文件：libs/agno/agno/os/interfaces/whatsapp/
class WhatsApp(BaseInterface):
    """WhatsApp 集成"""
    type = "whatsapp"
```

## 7. Schema 定义

```python
# 文件：libs/agno/agno/os/schema.py

class ConfigResponse(BaseModel):
    os_id: str
    description: Optional[str]
    available_models: List[Model]
    databases: List[str]
    session: Optional[SessionConfig]
    memory: Optional[MemoryConfig]
    knowledge: Optional[KnowledgeConfig]
    evals: Optional[EvalsConfig]
    metrics: Optional[MetricsConfig]
    traces: Optional[TracesConfig]
    agents: List[AgentSummaryResponse]
    teams: List[TeamSummaryResponse]
    workflows: List[WorkflowSummaryResponse]
    interfaces: List[InterfaceResponse]

class AgentSummaryResponse(BaseModel):
    id: str
    name: str
    db_id: Optional[str]

class TeamSummaryResponse(BaseModel):
    id: str
    name: str
    db_id: Optional[str]

class WorkflowSummaryResponse(BaseModel):
    id: str
    name: str
    db_id: Optional[str]
```

## 8. 设置管理

```python
# 文件：libs/agno/agno/os/settings.py
class AgnoAPISettings:
    os_security_key: Optional[str]  # 安全密钥
    authorization_enabled: bool     # 是否启用 JWT 授权
```

## 9. 错误处理

```python
# 文件：libs/agno/agno/os/app.py

# 自定义异常处理
@app.exception_handler(RequestValidationError)
async def validation_exception_handler(request, exc): ...

@app.exception_handler(HTTPStatusError)
async def http_status_error_handler(request, exc): ...
```

## 10. 完整请求流程

```
[客户端请求]
      |
      v
[JWT 中间件] -- 验证令牌
      |
      v
[认证依赖] -- 检查权限范围
      |
      v
[资源访问检查] -- 验证资源权限
      |
      v
[审批检查] -- 检查待处理审批
      |
      v
[路由处理器] -- 执行业务逻辑
      |
      v
[响应返回]
```
