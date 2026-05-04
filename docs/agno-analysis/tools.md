# agno 工具系统分析

> 源码位置: `libs/agno/agno/tools/` (134 个文件, ~141 个工具)

## 概述

agno 的工具系统允许 Agent 调用外部功能。每个工具是一个 Python 类（通常继承 `Toolkit`），暴露一组函数供 LLM 通过 function calling 协议调用。

## 架构

```
tools/
├── toolkit.py          # Toolkit 基类
├── function.py         # Function 类 — 单个工具函数的封装
├── decorator.py        # @tool 装饰器
├── tool_registry.py    # 工具注册表
├── models/             # 工具相关数据模型
├── mcp/                # MCP (Model Context Protocol) 集成
├── google/             # Google 工具集 (搜索, 地图等)
├── streamlit/          # Streamlit UI 工具
└── [130+ 个工具文件]
```

### 核心抽象

```python
class Toolkit:
    name: str
    tools: List[Function]          # 暴露的工具函数
    instructions: Optional[str]    # 工具使用说明
    add_instructions: bool         # 是否注入系统消息

class Function:
    name: str
    description: str
    parameters: Dict               # JSON Schema 参数定义
    entrypoint: Callable           # 实际执行函数
    hook: Optional[Callable]       # 执行钩子
```

## 141 个工具分类

### 1. 搜索引擎 (Search) — 12 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Brave Search | `bravesearch.py` | Brave 搜索 API |
| DuckDuckGo | `duckduckgo.py` | DuckDuckGo 搜索 |
| Exa | `exa.py` | Exa 语义搜索 |
| Google Search | `google/` | Google 搜索 |
| Jina | `jina.py` | Jina Reader |
| Linkup | `linkup.py` | Linkup 搜索 |
| Perplexity | `perplexity.py` | Perplexity 搜索 |
| SearXNG | `searxng.py` | SearXNG 元搜索 |
| SerpAPI | `serpapi.py` | SerpAPI |
| Serper | `serper.py` | Serper.dev |
| Tavily | `tavily.py` | Tavily 搜索 |
| Baidu Search | `baidusearch.py` | 百度搜索 |

### 2. 网页抓取 (Web Scraping) — 10 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Apify | `apify.py` | Apify 爬虫 |
| Browserbase | `browserbase.py` | 浏览器自动化 |
| BrightData | `brightdata.py` | Bright Data |
| Crawl4AI | `crawl4ai.py` | AI 爬虫 |
| Firecrawl | `firecrawl.py` | Firecrawl |
| Newspaper | `newspaper.py` | 新闻文章解析 |
| Newspaper4k | `newspaper4k.py` | Newspaper4k |
| Oxylabs | `oxylabs.py` | Oxylabs |
| Spider | `spider.py` | Spider |
| Trafilatura | `trafilatura.py` | 网页正文提取 |

### 3. 代码执行 (Code Execution) — 6 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Python | `python.py` | Python 代码执行 |
| Shell | `shell.py` | Shell 命令执行 |
| Docker | `docker.py` | Docker 容器 |
| E2B | `e2b.py` | E2B 沙箱 |
| Daytona | `daytona.py` | Daytona 云开发环境 |
| Coding | `coding.py` | 代码辅助 |

### 4. 文件操作 (File) — 5 个

| 工具 | 文件 | 说明 |
|------|------|------|
| File | `file.py` | 文件读写 |
| File Generation | `file_generation.py` | 文件生成 |
| Local File System | `local_file_system.py` | 本地文件系统 |
| CSV Toolkit | `csv_toolkit.py` | CSV 操作 |
| Docling | `docling.py` | 文档解析 |

### 5. 数据库 (Database) — 5 个

| 工具 | 文件 | 说明 |
|------|------|------|
| SQL | `sql.py` | 通用 SQL |
| DuckDB | `duckdb.py` | DuckDB |
| Postgres | `postgres.py` | PostgreSQL |
| Redshift | `redshift.py` | AWS Redshift |
| Neo4j | `neo4j.py` | Neo4j 图数据库 |

### 6. AI/ML (AI/ML) — 8 个

| 工具 | 文件 | 说明 |
|------|------|------|
| OpenAI | `openai.py` | OpenAI 工具 (DALL-E 等) |
| Replicate | `replicate.py` | Replicate 模型 |
| Fal | `fal.py` | Fal AI |
| Lumalab | `lumalab.py` | Luma AI |
| Eleven Labs | `eleven_labs.py` | 语音合成 |
| Cartesia | `cartesia.py` | Cartesia TTS |
| Desi Vocal | `desi_vocal.py` | Desi 语音 |
| MLX Transcribe | `mlx_transcribe.py` | MLX 语音识别 |

### 7. 图像/视频/音频 (Media) — 6 个

| 工具 | 文件 | 说明 |
|------|------|------|
| DALL-E | `dalle.py` | DALL-E 图像生成 |
| OpenCV | `opencv.py` | 图像处理 |
| MoviePy Video | `moviepy_video.py` | 视频处理 |
| Nano Banana | `nano_banana.py` | 图像生成 |
| Models Labs | `models_labs.py` | 模型实验室 |
| Visualization | `visualization.py` | 数据可视化 |

### 8. 通信 (Communication) — 9 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Email | `email.py` | 邮件发送 |
| Gmail | `gmail.py` | Gmail API |
| AWS SES | `aws_ses.py` | AWS SES |
| Resend | `resend.py` | Resend 邮件 |
| Slack | `slack.py` | Slack API |
| Discord | `discord.py` | Discord API |
| Telegram | `telegram.py` | Telegram Bot |
| WhatsApp | `whatsapp.py` | WhatsApp Business |
| Twilio | `twilio.py` | Twilio SMS/语音 |

### 9. 项目管理 (Project Management) — 9 个

| 工具 | 文件 | 说明 |
|------|------|------|
| GitHub | `github.py` | GitHub API |
| GitLab | `gitlab.py` | GitLab API |
| Bitbucket | `bitbucket.py` | Bitbucket API |
| Jira | `jira.py` | Jira API |
| Linear | `linear.py` | Linear API |
| Trello | `trello.py` | Trello API |
| ClickUp | `clickup.py` | ClickUp API |
| Notion | `notion.py` | Notion API |
| Todoist | `todoist.py` | Todoist API |

### 10. Google 生态 (Google Ecosystem) — 6 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Google Calendar | `googlecalendar.py` | Google 日历 |
| Google Drive | `google_drive.py` | Google Drive |
| Google Maps | `google_maps.py` | Google 地图 |
| Google Sheets | `googlesheets.py` | Google Sheets |
| Google BigQuery | `google_bigquery.py` | BigQuery |
| Google Search | `google/` | Google 搜索 |

### 11. 数据分析 (Data & Analytics) — 7 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Pandas | `pandas.py` | Pandas 数据分析 |
| YFinance | `yfinance.py` | 金融数据 |
| Financial Datasets | `financial_datasets.py` | 金融数据集 |
| OpenBB | `openbb.py` | OpenBB 投资研究 |
| DuckDB | `duckdb.py` | 分析查询 |
| Arxiv | `arxiv.py` | 学术论文 |
| PubMed | `pubmed.py` | 医学文献 |

### 12. 云服务 (Cloud) — 4 个

| 工具 | 文件 | 说明 |
|------|------|------|
| AWS Lambda | `aws_lambda.py` | Lambda 函数 |
| Confluence | `confluence.py` | Confluence |
| Salesforce | `salesforce.py` | Salesforce |
| Shopify | `shopify.py` | Shopify |

### 13. 知识/记忆 (Knowledge & Memory) — 6 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Knowledge | `knowledge.py` | 知识库操作 |
| Memory | `memory.py` | 记忆操作 |
| Mem0 | `mem0.py` | Mem0 记忆 |
| Zep | `zep.py` | Zep 记忆 |
| Wikipedia | `wikipedia.py` | Wikipedia |
| LLMS TXT | `llms_txt.py` | LLMs.txt |

### 14. 其他 (Misc) — 18 个

| 工具 | 文件 | 说明 |
|------|------|------|
| Calculator | `calculator.py` | 计算器 |
| Web Browser | `webbrowser.py` | 浏览器 |
| Web Search | `websearch.py` | 通用搜索 |
| Website | `website.py` | 网站操作 |
| Web Tools | `webtools.py` | 网页工具 |
| HackerNews | `hackernews.py` | Hacker News |
| Reddit | `reddit.py` | Reddit |
| Spotify | `spotify.py` | Spotify |
| Giphy | `giphy.py` | Giphy GIF |
| Unsplash | `unsplash.py` | Unsplash 图片 |
| Zoom | `zoom.py` | Zoom |
| Webex | `webex.py` | Webex |
| Cal.com | `calcom.py` | Cal.com |
| Brandfetch | `brandfetch.py` | 品牌数据 |
| Seltz | `seltz.py` | Seltz |
| EVM | `evm.py` | 以太坊 |
| MCP Toolbox | `mcp_toolbox.py` | MCP 工具箱 |
| Scheduler | `scheduler.py` | 调度工具 |

## MCP 集成

`tools/mcp/` 目录实现了 Model Context Protocol 集成，允许通过 MCP 标准协议连接外部工具服务器。这使得 Agent 可以使用任何 MCP 兼容的工具。

## system-v 实现策略

### Rust 工具 trait

```rust
#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> serde_json::Value;  // JSON Schema
    async fn execute(&self, params: serde_json::Value) -> Result<ToolResult>;
}
```

### 优先级

| 优先级 | 工具类别 | 数量 | 预估工作量 |
|--------|---------|------|-----------|
| P0 | 搜索、网页抓取、代码执行、文件 | ~33 | 2-3 周 |
| P1 | 数据库、AI/ML、知识/记忆 | ~25 | 1-2 周 |
| P2 | 通信、项目管理、Google | ~24 | 2-3 周 |
| P3 | 数据分析、云服务、其他 | ~35 | 2-3 周 |
| P4 | MCP 集成 | 1 | 1 周 |

### 实现策略

1. **通用 HTTP 工具**: 大多数工具本质是 HTTP API 调用，可以用统一的 `HttpTool` 基类
2. **配置驱动**: 通过配置文件定义 API 端点、认证方式、参数 schema
3. **MCP 优先**: 优先实现 MCP 协议，可以复用社区工具
4. **宏生成**: 使用 Rust 宏减少样板代码
