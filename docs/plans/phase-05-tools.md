# Phase 5: 工具系统

> 本阶段实现 system-v 的 141 个工具，分为 14 个子阶段。
> 工具是 Agent 与外部世界交互的桥梁，每个工具实现 Tool trait。

---

## 状态: 待开始

---

## agno 范围

- `agno/tools/` — 全部 141 个工具

---

## system-v 当前状态

- Phase 1 已完成基础 Tool trait 和 ToolSet
- 无具体工具实现

---

## 详细任务列表

### 5.1 搜索/Web（15 个）

- [ ] `crates/system-v-tools/src/web/websearch.rs` — WebSearch（通用）
- [ ] `crates/system-v-tools/src/web/bravesearch.rs` — BraveSearch
- [ ] `crates/system-v-tools/src/web/duckduckgo.rs` — DuckDuckGo
- [ ] `crates/system-v-tools/src/web/tavily.rs` — Tavily
- [ ] `crates/system-v-tools/src/web/exa.rs` — Exa
- [ ] `crates/system-v-tools/src/web/serper.rs` — Serper
- [ ] `crates/system-v-tools/src/web/serpapi.rs` — SerpAPI
- [ ] `crates/system-v-tools/src/web/searxng.rs` — SearXNG
- [ ] `crates/system-v-tools/src/web/perplexity.rs` — Perplexity
- [ ] `crates/system-v-tools/src/web/baidusearch.rs` — BaiduSearch
- [ ] `crates/system-v-tools/src/web/linkup.rs` — Linkup
- [ ] `crates/system-v-tools/src/web/valyu.rs` — Valyu
- [ ] `crates/system-v-tools/src/web/jina.rs` — Jina
- [ ] `crates/system-v-tools/src/web/llms_txt.rs` — LLMs.txt
- [ ] `crates/system-v-tools/src/web/website.rs` — Website
- [ ] `crates/system-v-tools/src/web/webtools.rs` — WebTools
- [ ] `crates/system-v-tools/src/web/openweather.rs` — OpenWeather

### 5.2 爬虫（12 个）

- [ ] `crates/system-v-tools/src/crawl/firecrawl.rs` — Firecrawl
- [ ] `crates/system-v-tools/src/crawl/crawl4ai.rs` — Crawl4AI
- [ ] `crates/system-v-tools/src/crawl/spider.rs` — Spider
- [ ] `crates/system-v-tools/src/crawl/brightdata.rs` — BrightData
- [ ] `crates/system-v-tools/src/crawl/oxylabs.rs` — Oxylabs
- [ ] `crates/system-v-tools/src/crawl/newspaper.rs` — Newspaper
- [ ] `crates/system-v-tools/src/crawl/newspaper4k.rs` — Newspaper4k
- [ ] `crates/system-v-tools/src/crawl/trafilatura.rs` — Trafilatura
- [ ] `crates/system-v-tools/src/browser/webbrowser.rs` — 浏览器
- [ ] `crates/system-v-tools/src/browser/browserbase.rs` — Browserbase
- [ ] `crates/system-v-tools/src/browser/scrapegraph.rs` — ScrapeGraph
- [ ] `crates/system-v-tools/src/browser/agentql.rs` — AgentQL

### 5.3 文件/代码（10 个）

- [ ] `crates/system-v-tools/src/code/python.rs` — Python 执行
- [ ] `crates/system-v-tools/src/code/shell.rs` — Shell 执行
- [ ] `crates/system-v-tools/src/code/coding.rs` — 代码生成
- [ ] `crates/system-v-tools/src/code/docker.rs` — Docker 执行
- [ ] `crates/system-v-tools/src/code/daytona.rs` — Daytona 沙箱
- [ ] `crates/system-v-tools/src/code/e2b.rs` — E2B 沙箱
- [ ] `crates/system-v-tools/src/code/workspace.rs` — Workspace
- [ ] `crates/system-v-tools/src/file/file.rs` — 文件操作
- [ ] `crates/system-v-tools/src/file/local_file_system.rs` — 本地文件系统
- [ ] `crates/system-v-tools/src/file/csv_toolkit.rs` — CSV 工具
- [ ] `crates/system-v-tools/src/file/file_generation.rs` — 文件生成
- [ ] `crates/system-v-tools/src/file/pandas.rs` — Pandas
- [ ] `crates/system-v-tools/src/file/duckdb.rs` — DuckDB

### 5.4 数据库（4 个）

- [ ] `crates/system-v-tools/src/db/sql.rs` — SQL 查询
- [ ] `crates/system-v-tools/src/db/postgres.rs` — PostgreSQL
- [ ] `crates/system-v-tools/src/db/redshift.rs` — Redshift
- [ ] `crates/system-v-tools/src/db/neo4j.rs` — Neo4j
- [ ] `crates/system-v-tools/src/db/bigquery.rs` — BigQuery
- [ ] `crates/system-v-tools/src/db/duckdb.rs` — DuckDB

### 5.5 通信（10 个）

- [ ] `crates/system-v-tools/src/comms/slack.rs` — Slack
- [ ] `crates/system-v-tools/src/comms/discord.rs` — Discord
- [ ] `crates/system-v-tools/src/comms/telegram.rs` — Telegram
- [ ] `crates/system-v-tools/src/comms/whatsapp.rs` — WhatsApp
- [ ] `crates/system-v-tools/src/comms/webex.rs` — Webex
- [ ] `crates/system-v-tools/src/comms/x.rs` — X (Twitter)
- [ ] `crates/system-v-tools/src/comms/email.rs` — Email
- [ ] `crates/system-v-tools/src/comms/gmail.rs` — Gmail
- [ ] `crates/system-v-tools/src/comms/aws_ses.rs` — AWS SES
- [ ] `crates/system-v-tools/src/comms/resend.rs` — Resend
- [ ] `crates/system-v-tools/src/comms/twilio.rs` — Twilio

### 5.6 项目管理（8 个）

- [ ] `crates/system-v-tools/src/project/notion.rs` — Notion
- [ ] `crates/system-v-tools/src/project/linear.rs` — Linear
- [ ] `crates/system-v-tools/src/project/jira.rs` — Jira
- [ ] `crates/system-v-tools/src/project/clickup.rs` — ClickUp
- [ ] `crates/system-v-tools/src/project/trello.rs` — Trello
- [ ] `crates/system-v-tools/src/project/todoist.rs` — Todoist
- [ ] `crates/system-v-tools/src/project/confluence.rs` — Confluence
- [ ] `crates/system-v-tools/src/project/calcom.rs` — Cal.com
- [ ] `crates/system-v-tools/src/project/zendesk.rs` — Zendesk

### 5.7 Google Suite（7 个）

- [ ] `crates/system-v-tools/src/google/auth.rs` — Google 认证
- [ ] `crates/system-v-tools/src/google/calendar.rs` — Google Calendar
- [ ] `crates/system-v-tools/src/google/drive.rs` — Google Drive
- [ ] `crates/system-v-tools/src/google/sheets.rs` — Google Sheets
- [ ] `crates/system-v-tools/src/google/slides.rs` — Google Slides
- [ ] `crates/system-v-tools/src/google/maps.rs` — Google Maps
- [ ] `crates/system-v-tools/src/google/bigquery.rs` — Google BigQuery
- [ ] `crates/system-v-tools/src/google/gmail.rs` — Gmail

### 5.8 Cloud/DevOps（6 个）

- [ ] `crates/system-v-tools/src/git/github.rs` — GitHub
- [ ] `crates/system-v-tools/src/git/gitlab.rs` — GitLab
- [ ] `crates/system-v-tools/src/git/bitbucket.rs` — Bitbucket
- [ ] `crates/system-v-tools/src/devops/docker.rs` — Docker
- [ ] `crates/system-v-tools/src/devops/aws_lambda.rs` — AWS Lambda
- [ ] `crates/system-v-tools/src/devops/daytona.rs` — Daytona
- [ ] `crates/system-v-tools/src/devops/e2b.rs` — E2B
- [ ] `crates/system-v-tools/src/devops/airflow.rs` — Airflow

### 5.9 媒体/创意（12 个）

- [ ] `crates/system-v-tools/src/media/dalle.rs` — DALL-E
- [ ] `crates/system-v-tools/src/media/fal.rs` — Fal
- [ ] `crates/system-v-tools/src/media/replicate.rs` — Replicate
- [ ] `crates/system-v-tools/src/media/unsplash.rs` — Unsplash
- [ ] `crates/system-v-tools/src/media/giphy.rs` — Giphy
- [ ] `crates/system-v-tools/src/media/lumalab.rs` — LumaLab
- [ ] `crates/system-v-tools/src/media/models_labs.rs` — ModelsLabs
- [ ] `crates/system-v-tools/src/media/eleven_labs.rs` — ElevenLabs
- [ ] `crates/system-v-tools/src/media/cartesia.rs` — Cartesia
- [ ] `crates/system-v-tools/src/media/desi_vocal.rs` — DesiVocal
- [ ] `crates/system-v-tools/src/media/mlx_transcribe.rs` — MLX Transcribe
- [ ] `crates/system-v-tools/src/media/moviepy_video.rs` — MoviePy Video
- [ ] `crates/system-v-tools/src/media/opencv.rs` — OpenCV
- [ ] `crates/system-v-tools/src/media/yolov8.rs` — YOLOv8
- [ ] `crates/system-v-tools/src/media/visualization.rs` — 可视化
- [ ] `crates/system-v-tools/src/media/nano_banana.rs` — NanoBanana

### 5.10 金融（4 个）

- [ ] `crates/system-v-tools/src/finance/yfinance.rs` — Yahoo Finance
- [ ] `crates/system-v-tools/src/finance/financial_datasets.rs` — Financial Datasets
- [ ] `crates/system-v-tools/src/finance/openbb.rs` — OpenBB
- [ ] `crates/system-v-tools/src/finance/evm.rs` — EVM

### 5.11 社交（5 个）

- [ ] `crates/system-v-tools/src/social/reddit.rs` — Reddit
- [ ] `crates/system-v-tools/src/social/youtube.rs` — YouTube
- [ ] `crates/system-v-tools/src/social/spotify.rs` — Spotify
- [ ] `crates/system-v-tools/src/social/hackernews.rs` — HackerNews
- [ ] `crates/system-v-tools/src/social/brandfetch.rs` — Brandfetch
- [ ] `crates/system-v-tools/src/social/shopify.rs` — Shopify

### 5.12 AI/ML（5 个）

- [ ] `crates/system-v-tools/src/models/azure_openai.rs` — Azure OpenAI 工具
- [ ] `crates/system-v-tools/src/models/gemini.rs` — Gemini 工具
- [ ] `crates/system-v-tools/src/models/groq.rs` — Groq 工具
- [ ] `crates/system-v-tools/src/models/morph.rs` — Morph 工具
- [ ] `crates/system-v-tools/src/models/nebius.rs` — Nebius 工具

### 5.13 MCP（21 个）

- [ ] `crates/system-v-tools/src/mcp/mcp.rs` — MCP 单服务器
- [ ] `crates/system-v-tools/src/mcp/multi_mcp.rs` — MCP 多服务器
- [ ] `crates/system-v-tools/src/mcp/mcp_toolbox.rs` — MCP 工具箱
- [ ] `crates/system-v-tools/src/mcp/params.rs` — MCP 参数

### 5.14 其他（15+ 个）

- [ ] `crates/system-v-tools/src/other/scheduler.rs` — Cron 调度
- [ ] `crates/system-v-tools/src/other/sleep.rs` — Sleep
- [ ] `crates/system-v-tools/src/other/wikipedia.rs` — Wikipedia
- [ ] `crates/system-v-tools/src/other/arxiv.rs` — Arxiv
- [ ] `crates/system-v-tools/src/other/pubmed.rs` — PubMed
- [ ] `crates/system-v-tools/src/other/calculator.rs` — 计算器
- [ ] `crates/system-v-tools/src/other/api.rs` — API 调用
- [ ] `crates/system-v-tools/src/other/reasoning.rs` — 推理工具
- [ ] `crates/system-v-tools/src/other/workflow.rs` — Workflow 工具
- [ ] `crates/system-v-tools/src/other/user_control_flow.rs` — 用户控制流
- [ ] `crates/system-v-tools/src/other/user_feedback.rs` — 用户反馈
- [ ] `crates/system-v-tools/src/other/salesforce.rs` — Salesforce
- [ ] `crates/system-v-tools/src/streamlit/components.rs` — Streamlit 组件
- [ ] `crates/system-v-tools/src/knowledge/knowledge.rs` — RAG 搜索
- [ ] `crates/system-v-tools/src/knowledge/memory.rs` — 记忆管理
- [ ] `crates/system-v-tools/src/knowledge/mem0.rs` — Mem0
- [ ] `crates/system-v-tools/src/knowledge/zep.rs` — Zep

---

## 工具系统基础设施

### Function 重构

- [ ] `crates/system-v-tools/src/lib.rs` — 新 crate
- [ ] `crates/system-v-tools/src/function.rs` — Function 重构
- [ ] FunctionCall 数据类
- [ ] UserInputField / UserFeedbackOption / UserFeedbackQuestion
- [ ] FunctionExecutionResult

### Toolkit 重构

- [ ] `crates/system-v-tools/src/toolkit.rs` — Toolkit 重构
- [ ] include/exclude 过滤
- [ ] requires_confirmation_tools
- [ ] external_execution_required_tools
- [ ] stop_after_tool_call_tools
- [ ] cache_results / cache_ttl
- [ ] async_tools 支持

### @tool 装饰器宏

- [ ] `crates/system-v-tools/src/decorator.rs` — @tool 宏
- [ ] name, description, strict, instructions
- [ ] requires_confirmation, requires_user_input, external_execution
- [ ] pre_hook, post_hook, tool_hooks
- [ ] cache_results

### Tool Registry

- [ ] `crates/system-v-tools/src/tool_registry.rs` — 工具注册表
- [ ] 工具发现
- [ ] 工具版本管理

---

## 验收标准

- [ ] 每个工具实现 Tool trait（name, description, parameters, execute）
- [ ] 工具可通过 ToolSet 注册和发现
- [ ] 工具支持异步执行
- [ ] 工具支持 HITL 确认
- [ ] 工具支持结果缓存
- [ ] 工具支持 include/exclude 过滤

---

## 依赖

- Phase 1: 基础设施（Tool trait）
- Phase 3: Agent 核心（工具调用循环）
- Phase 4: 模型提供商（部分工具需要模型）

---

## 下一步

进入 Phase 6: 知识系统，实现 RAG 管道。
