# Phase 6: 知识系统

> 本阶段实现 system-v 的知识系统，包括 Embedder（19 个提供商）、Reranker（5 个）、
> Reader（20+ 类型）、Chunking（8 种策略）、Loader（6 种）、VectorDB（18 个后端）。
> 知识系统是 RAG（检索增强生成）的核心。

---

## 状态: 待开始

---

## agno 范围

- `agno/knowledge/` — 知识系统
- `agno/vectordb/` — 向量数据库

---

## system-v 当前状态

- Phase 1 已完成基础 Knowledge（Document, Chunker, Loader）和 InMemoryVectorDB
- 无 Embedder 实现
- 无 Reranker 实现
- 无 Reader 实现
- 无 Chunking 策略实现
- 无 Loader 实现
- 仅 InMemoryVectorDB

---

## 详细任务列表

### 6.1 Embedder（19 个提供商）

#### 6.1.1 Embedder 基类

- [ ] `crates/system-v-knowledge/src/embedder/mod.rs` — Embedder trait
- [ ] `crates/system-v-knowledge/src/embedder/base.rs` — 基类实现

#### 6.1.2 OpenAI 系列

- [ ] `crates/system-v-knowledge/src/embedder/openai.rs` — OpenAI Embedder
- [ ] `crates/system-v-knowledge/src/embedder/azure_openai.rs` — Azure OpenAI
- [ ] `crates/system-v-knowledge/src/embedder/openai_like.rs` — OpenAI Like

#### 6.1.3 云平台 Embedder

- [ ] `crates/system-v-knowledge/src/embedder/google.rs` — Google Embedder
- [ ] `crates/system-v-knowledge/src/embedder/aws_bedrock.rs` — AWS Bedrock

#### 6.1.4 专业 Embedder

- [ ] `crates/system-v-knowledge/src/embedder/cohere.rs` — Cohere Embedder
- [ ] `crates/system-v-knowledge/src/embedder/mistral.rs` — Mistral Embedder
- [ ] `crates/system-v-knowledge/src/embedder/jina.rs` — Jina Embedder
- [ ] `crates/system-v-knowledge/src/embedder/voyageai.rs` — VoyageAI

#### 6.1.5 本地 Embedder

- [ ] `crates/system-v-knowledge/src/embedder/ollama.rs` — Ollama Embedder
- [ ] `crates/system-v-knowledge/src/embedder/huggingface.rs` — HuggingFace
- [ ] `crates/system-v-knowledge/src/embedder/sentence_transformer.rs` — SentenceTransformer
- [ ] `crates/system-v-knowledge/src/embedder/fastembed.rs` — FastEmbed

#### 6.1.6 其他 Embedder

- [ ] `crates/system-v-knowledge/src/embedder/fireworks.rs` — Fireworks
- [ ] `crates/system-v-knowledge/src/embedder/together.rs` — Together
- [ ] `crates/system-v-knowledge/src/embedder/nebius.rs` — Nebius
- [ ] `crates/system-v-knowledge/src/embedder/vllm.rs` — vLLM
- [ ] `crates/system-v-knowledge/src/embedder/langdb.rs` — LangDB

---

### 6.2 Reranker（5 个提供商）

#### 6.2.1 Reranker 基类

- [ ] `crates/system-v-knowledge/src/reranker/mod.rs` — Reranker trait
- [ ] `crates/system-v-knowledge/src/reranker/base.rs` — 基类实现

#### 6.2.2 Reranker 实现

- [ ] `crates/system-v-knowledge/src/reranker/cohere.rs` — Cohere Reranker
- [ ] `crates/system-v-knowledge/src/reranker/sentence_transformer.rs` — SentenceTransformer
- [ ] `crates/system-v-knowledge/src/reranker/aws_bedrock.rs` — AWS Bedrock
- [ ] `crates/system-v-knowledge/src/reranker/infinity.rs` — Infinity

---

### 6.3 Reader（20+ 类型）

#### 6.3.1 Reader 基类

- [ ] `crates/system-v-knowledge/src/reader/mod.rs` — Reader trait + ReaderFactory

#### 6.3.2 文档 Reader

- [ ] `crates/system-v-knowledge/src/reader/pdf.rs` — PDF Reader
- [ ] `crates/system-v-knowledge/src/reader/docx.rs` — DOCX Reader
- [ ] `crates/system-v-knowledge/src/reader/pptx.rs` — PPTX Reader
- [ ] `crates/system-v-knowledge/src/reader/excel.rs` — Excel Reader

#### 6.3.3 数据 Reader

- [ ] `crates/system-v-knowledge/src/reader/csv.rs` — CSV Reader
- [ ] `crates/system-v-knowledge/src/reader/field_labeled_csv.rs` — Field-Labeled CSV
- [ ] `crates/system-v-knowledge/src/reader/json.rs` — JSON Reader

#### 6.3.4 文本 Reader

- [ ] `crates/system-v-knowledge/src/reader/markdown.rs` — Markdown Reader
- [ ] `crates/system-v-knowledge/src/reader/text.rs` — Text Reader

#### 6.3.5 Web Reader

- [ ] `crates/system-v-knowledge/src/reader/website.rs` — Website Reader
- [ ] `crates/system-v-knowledge/src/reader/youtube.rs` — YouTube Reader
- [ ] `crates/system-v-knowledge/src/reader/web_search.rs` — Web Search Reader

#### 6.3.6 学术 Reader

- [ ] `crates/system-v-knowledge/src/reader/arxiv.rs` — Arxiv Reader
- [ ] `crates/system-v-knowledge/src/reader/wikipedia.rs` — Wikipedia Reader

#### 6.3.7 第三方 Reader

- [ ] `crates/system-v-knowledge/src/reader/docling.rs` — Docling Reader
- [ ] `crates/system-v-knowledge/src/reader/firecrawl.rs` — Firecrawl Reader
- [ ] `crates/system-v-knowledge/src/reader/tavily.rs` — Tavily Reader
- [ ] `crates/system-v-knowledge/src/reader/s3.rs` — S3 Reader
- [ ] `crates/system-v-knowledge/src/reader/llms_txt.rs` — LLMs.txt Reader

---

### 6.4 Chunking（8 种策略）

#### 6.4.1 Chunking 基类

- [ ] `crates/system-v-knowledge/src/chunking/mod.rs` — ChunkingStrategy trait

#### 6.4.2 Chunking 策略

- [ ] `crates/system-v-knowledge/src/chunking/fixed.rs` — 固定分块
- [ ] `crates/system-v-knowledge/src/chunking/recursive.rs` — 递归分块
- [ ] `crates/system-v-knowledge/src/chunking/semantic.rs` — 语义分块
- [ ] `crates/system-v-knowledge/src/chunking/markdown.rs` — Markdown 分块
- [ ] `crates/system-v-knowledge/src/chunking/code.rs` — 代码分块
- [ ] `crates/system-v-knowledge/src/chunking/agentic.rs` — Agentic 分块
- [ ] `crates/system-v-knowledge/src/chunking/document.rs` — 文档分块
- [ ] `crates/system-v-knowledge/src/chunking/row.rs` — 行分块

---

### 6.5 Loader（6 种类型）

#### 6.5.1 Loader

- [ ] `crates/system-v-knowledge/src/loaders/s3.rs` — S3 Loader
- [ ] `crates/system-v-knowledge/src/loaders/gcs.rs` — GCS Loader
- [ ] `crates/system-v-knowledge/src/loaders/azure_blob.rs` — Azure Blob
- [ ] `crates/system-v-knowledge/src/loaders/github.rs` — GitHub Loader
- [ ] `crates/system-v-knowledge/src/loaders/sharepoint.rs` — SharePoint

#### 6.5.2 Remote Content

- [ ] `crates/system-v-knowledge/src/remote_content/mod.rs` — RemoteContent 基类
- [ ] `crates/system-v-knowledge/src/remote_content/remote_content.rs` — RemoteContent 实现
- [ ] `crates/system-v-knowledge/src/remote_content/s3.rs` — S3 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/gcs.rs` — GCS 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/azure_blob.rs` — Azure Blob 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/github.rs` — GitHub 远程内容
- [ ] `crates/system-v-knowledge/src/remote_content/sharepoint.rs` — SharePoint 远程内容

---

### 6.6 VectorDB（18 个后端）

#### 6.6.1 VectorDB 基类

- [ ] `crates/system-v-knowledge/src/vectordb/base.rs` — VectorDB 基类
- [ ] `crates/system-v-knowledge/src/vectordb/distance.rs` — 距离计算
- [ ] `crates/system-v-knowledge/src/vectordb/score.rs` — 评分
- [ ] `crates/system-v-knowledge/src/vectordb/search.rs` — 搜索类型

#### 6.6.2 第一批（核心）

- [ ] `crates/system-v-knowledge/src/vectordb/pgvector.rs` — PostgreSQL 向量扩展
- [ ] `crates/system-v-knowledge/src/vectordb/qdrant.rs` — Qdrant（gRPC/REST API）
- [ ] `crates/system-v-knowledge/src/vectordb/pinecone.rs` — Pinecone（REST API）
- [ ] `crates/system-v-knowledge/src/vectordb/redis.rs` — Redis 向量搜索
- [ ] `crates/system-v-knowledge/src/vectordb/chroma.rs` — ChromaDB 客户端
- [ ] `crates/system-v-knowledge/src/vectordb/milvus.rs` — Milvus 客户端

#### 6.6.3 第二批

- [ ] `crates/system-v-knowledge/src/vectordb/lancedb.rs` — LanceDB
- [ ] `crates/system-v-knowledge/src/vectordb/weaviate.rs` — Weaviate
- [ ] `crates/system-v-knowledge/src/vectordb/mongodb.rs` — MongoDB
- [ ] `crates/system-v-knowledge/src/vectordb/cassandra.rs` — Cassandra
- [ ] `crates/system-v-knowledge/src/vectordb/clickhouse.rs` — ClickHouse
- [ ] `crates/system-v-knowledge/src/vectordb/couchbase.rs` — Couchbase
- [ ] `crates/system-v-knowledge/src/vectordb/singlestore.rs` — SingleStore
- [ ] `crates/system-v-knowledge/src/vectordb/surrealdb.rs` — SurrealDB
- [ ] `crates/system-v-knowledge/src/vectordb/upstash.rs` — Upstash
- [ ] `crates/system-v-knowledge/src/vectordb/langchaindb.rs` — LangChain DB
- [ ] `crates/system-v-knowledge/src/vectordb/llamaindex.rs` — LlamaIndex
- [ ] `crates/system-v-knowledge/src/vectordb/lightrag.rs` — LightRAG

---

### 6.7 Knowledge 类重构

- [ ] `crates/system-v-knowledge/src/knowledge/mod.rs` — Knowledge 类重构
- [ ] insert() 单个/批量
- [ ] search() 搜索
- [ ] delete() / update() 删除/更新
- [ ] ContentSource 支持（path, url, text_content, topic, remote_content）
- [ ] isolate_vector_search 多租户支持
- [ ] ContentStatus / ContentAuth / FileData

### 6.8 Knowledge 远程知识

- [ ] `crates/system-v-knowledge/src/knowledge/remote_knowledge.rs` — RemoteKnowledge
- [ ] `crates/system-v-knowledge/src/knowledge/protocol.rs` — Knowledge 协议
- [ ] `crates/system-v-knowledge/src/knowledge/types.rs` — Knowledge 类型
- [ ] `crates/system-v-knowledge/src/knowledge/utils.rs` — Knowledge 工具

### 6.9 Document 基类

- [ ] `crates/system-v-knowledge/src/document/base.rs` — Document 基类

---

## 验收标准

- [ ] Embedder 可生成文本向量（至少 OpenAI 和 Ollama）
- [ ] Reranker 可对搜索结果重排序
- [ ] Reader 可读取 PDF、DOCX、CSV、JSON、Markdown 等格式
- [ ] Chunking 策略可正确分块文档
- [ ] Loader 可从 S3、GCS、GitHub 等加载文档
- [ ] VectorDB 支持 create、insert、search、delete 操作
- [ ] Knowledge 类支持完整的 CRUD 和搜索
- [ ] 端到端 RAG 管道可用

---

## 依赖

- Phase 1: 基础设施（基础 Knowledge 和 VectorDB trait）
- Phase 2: 通用类型（过滤器 DSL）
- Phase 5: 工具系统（部分 Reader 使用爬虫工具）

---

## 下一步

进入 Phase 7: 编排系统，实现 Team 和 Workflow。
