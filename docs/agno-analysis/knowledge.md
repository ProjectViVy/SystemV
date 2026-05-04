# Agno 知识系统分析

## 概述

Agno 的知识系统是一个完整的 RAG（检索增强生成）管线，包含嵌入（Embedding）、分块（Chunking）、读取（Reading）、加载（Loading）、向量存储（VectorDB）和重排序（Reranking）等组件。

核心入口文件：`libs/agno/agno/knowledge/knowledge.py`

## 1. Knowledge 类

```python
# 文件：libs/agno/agno/knoledge/knowledge.py
@dataclass
class Knowledge(RemoteKnowledge):
    name: Optional[str] = None
    description: Optional[str] = None
    vector_db: Optional[Any] = None
    contents_db: Optional[Union[BaseDb, AsyncBaseDb]] = None
    max_results: int = 10
    readers: Optional[Dict[str, Reader]] = None
    content_sources: Optional[List[BaseStorageConfig]] = None
    isolate_vector_search: bool = False  # 向量搜索隔离
```

### 核心方法

| 方法 | 说明 |
|------|------|
| `insert(path, url, text_content, metadata, ...)` | 同步插入内容 |
| `ainsert(...)` | 异步插入内容 |
| `search(query, ...)` | 同步搜索 |
| `asearch(query, ...)` | 异步搜索 |
| `delete(...)` | 删除内容 |
| `construct_readers()` | 构建读取器映射 |

### 内容来源枚举

```python
class KnowledgeContentOrigin(Enum):
    PATH = "path"      # 文件路径
    URL = "url"        # URL地址
    TOPIC = "topic"    # 主题
    CONTENT = "content" # 直接内容
```

## 2. Embedder 系统（19个提供者）

### 基类

```python
# 文件：libs/agno/agno/knowledge/embedder/base.py
@dataclass
class Embedder:
    dimensions: Optional[int] = 1536
    enable_batch: bool = False
    batch_size: int = 100

    def get_embedding(self, text: str) -> List[float]: ...
    def get_embedding_and_usage(self, text: str) -> Tuple[List[float], Optional[Dict]]: ...
    async def async_get_embedding(self, text: str) -> List[float]: ...
    async def async_get_embedding_and_usage(self, text: str) -> Tuple[List[float], Optional[Dict]]: ...
```

### 所有 Embedder 提供者

| 提供者 | 文件路径 | 说明 |
|--------|----------|------|
| OpenAI | `embedder/openai.py` | OpenAI embedding API |
| Azure OpenAI | `embedder/azure_openai.py` | Azure OpenAI 服务 |
| Google | `embedder/google.py` | Google embedding API |
| Cohere | `embedder/cohere.py` | Cohere embedding |
| Ollama | `embedder/ollama.py` | 本地 Ollama 模型 |
| HuggingFace | `embedder/huggingface.py` | HuggingFace 模型 |
| Jina | `embedder/jina.py` | Jina AI embedding |
| Mistral | `embedder/mistral.py` | Mistral embedding |
| Together | `embedder/together.py` | Together AI |
| Fireworks | `embedder/fireworks.py` | Fireworks AI |
| Nebius | `embedder/nebius.py` | Nebius AI |
| vLLM | `embedder/vllm.py` | vLLM 本地推理 |
| FastEmbed | `embedder/fastembed.py` | 轻量级本地嵌入 |
| Sentence Transformer | `embedder/sentence_transformer.py` | sentence-transformers |
| VoyageAI | `embedder/voyageai.py` | VoyageAI embedding |
| AWS Bedrock | `embedder/aws_bedrock.py` | AWS Bedrock 服务 |
| LangDB | `embedder/langdb.py` | LangDB |
| OpenAI Like | `embedder/openai_like.py` | 兼容 OpenAI API 的服务 |
| Fireworks | `embedder/fireworks.py` | Fireworks AI |

## 3. Reranker 系统（5个提供者）

### 基类

```python
# 文件：libs/agno/agno/knowledge/reranker/base.py
class Reranker(BaseModel):
    model_config = ConfigDict(arbitrary_types_allowed=True, populate_by_name=True)

    def rerank(self, query: str, documents: List[Document]) -> List[Document]: ...
```

### 所有 Reranker 提供者

| 提供者 | 文件路径 | 说明 |
|--------|----------|------|
| Cohere | `reranker/cohere.py` | Cohere Rerank API |
| Infinity | `reranker/infinity.py` | Infinity Reranker |
| Sentence Transformer | `reranker/sentence_transformer.py` | Cross-encoder 重排序 |
| AWS Bedrock | `reranker/aws_bedrock.py` | AWS Bedrock Rerank |

## 4. Reader 系统（20+ 读取器）

### 基类

```python
# 文件：libs/agno/agno/knowledge/reader/base.py
@dataclass
class Reader:
    chunk: bool = True
    chunk_size: int = 5000
    separators: List[str] = field(default_factory=lambda: ["\n", "\n\n", "\r", "\r\n", "\n\r", "\t", " ", "  "])
    chunking_strategy: Optional[ChunkingStrategy] = None
    name: Optional[str] = None
    description: Optional[str] = None
    max_results: int = 5
    encoding: Optional[str] = None

    def read(self, obj: Any, name: Optional[str] = None, password: Optional[str] = None) -> List[Document]: ...
    async def async_read(self, obj: Any, name: Optional[str] = None, password: Optional[str] = None) -> List[Document]: ...
    def chunk_document(self, document: Document) -> List[Document]: ...
    async def achunk_document(self, document: Document) -> List[Document]: ...
```

### 所有 Reader

| Reader | 文件路径 | 说明 |
|--------|----------|------|
| PDF Reader | `reader/pdf_reader.py` | PDF 文档读取 |
| DOCX Reader | `reader/docx_reader.py` | Word 文档读取 |
| PPTX Reader | `reader/pptx_reader.py` | PowerPoint 读取 |
| CSV Reader | `reader/csv_reader.py` | CSV 文件读取 |
| Excel Reader | `reader/excel_reader.py` | Excel 文件读取 |
| JSON Reader | `reader/json_reader.py` | JSON 文件读取 |
| Markdown Reader | `reader/markdown_reader.py` | Markdown 读取 |
| Text Reader | `reader/text_reader.py` | 纯文本读取 |
| Arxiv Reader | `reader/arxiv_reader.py` | ArXiv 论文读取 |
| Website Reader | `reader/website_reader.py` | 网页内容抓取 |
| YouTube Reader | `reader/youtube_reader.py` | YouTube 字幕读取 |
| Wikipedia Reader | `reader/wikipedia_reader.py` | Wikipedia 页面读取 |
| LLMs.txt Reader | `reader/llms_txt_reader.py` | LLMs.txt 格式读取 |
| S3 Reader | `reader/s3_reader.py` | S3 对象读取 |
| Firecrawl Reader | `reader/firecrawl_reader.py` | Firecrawl 网页抓取 |
| Tavily Reader | `reader/tavily_reader.py` | Tavily 搜索读取 |
| Docling Reader | `reader/docling_reader.py` | Docling 文档解析 |
| Web Search Reader | `reader/web_search_reader.py` | Web 搜索读取 |
| Field Labeled CSV | `reader/field_labeled_csv_reader.py` | 带字段标签的 CSV |
| Reader Factory | `reader/reader_factory.py` | 读取器工厂 |

## 5. Chunking 策略（8种）

### 基类

```python
# 文件：libs/agno/agno/knowledge/chunking/strategy.py
class ChunkingStrategy(ABC):
    @abstractmethod
    def chunk(self, document: Document) -> List[Document]: ...
    async def achunk(self, document: Document) -> List[Document]: ...
    def clean_text(self, text: str) -> str: ...
```

### 策略枚举

```python
class ChunkingStrategyType(str, Enum):
    AGENTIC_CHUNKER = "AgenticChunker"
    CODE_CHUNKER = "CodeChunker"
    DOCUMENT_CHUNKER = "DocumentChunker"
    RECURSIVE_CHUNKER = "RecursiveChunker"
    SEMANTIC_CHUNKER = "SemanticChunker"
    FIXED_SIZE_CHUNKER = "FixedSizeChunker"
    ROW_CHUNKER = "RowChunker"
    MARKDOWN_CHUNKER = "MarkdownChunker"
```

### 策略详情

| 策略 | 文件 | 参数 | 说明 |
|------|------|------|------|
| FixedSizeChunking | `chunking/fixed.py` | chunk_size, overlap | 固定大小分块 |
| RecursiveChunking | `chunking/recursive.py` | chunk_size, overlap | 递归分块 |
| SemanticChunking | `chunking/semantic.py` | chunk_size | 语义分块 |
| MarkdownChunking | `chunking/markdown.py` | chunk_size, overlap | Markdown 标题分块 |
| DocumentChunking | `chunking/document.py` | chunk_size, overlap | 文档结构分块 |
| CodeChunking | `chunking/code.py` | chunk_size | 代码分块 |
| AgenticChunking | `chunking/agentic.py` | max_chunk_size | Agent 驱动智能分块 |
| RowChunking | `chunking/row.py` | skip_header, clean_rows | 行级分块 |

### 工厂模式

```python
class ChunkingStrategyFactory:
    @classmethod
    def create_strategy(cls, strategy_type: ChunkingStrategyType, chunk_size=None, overlap=None, **kwargs) -> ChunkingStrategy: ...
```

## 6. Loader 系统（6个加载器）

| 加载器 | 文件路径 | 说明 |
|--------|----------|------|
| S3 Loader | `loaders/s3.py` | AWS S3 存储加载 |
| Azure Blob | `loaders/azure_blob.py` | Azure Blob 存储 |
| GCS | `loaders/gcs.py` | Google Cloud Storage |
| GitHub | `loaders/github.py` | GitHub 仓库加载 |
| SharePoint | `loaders/sharepoint.py` | Microsoft SharePoint |

## 7. VectorDB 后端（18个）

### 基类

```python
# 文件：libs/agno/agno/vectordb/base.py
class VectorDb(ABC):
    def __init__(self, *, id=None, name=None, description=None, similarity_threshold=None): ...

    # 核心抽象方法
    def create(self) -> None: ...
    def insert(self, content_hash: str, documents: List[Document], filters=None) -> None: ...
    def upsert(self, content_hash: str, documents: List[Document], filters=None) -> None: ...
    def search(self, query: str, limit: int = 5, filters=None) -> List[Document]: ...
    def drop(self) -> None: ...
    def exists(self) -> bool: ...
    def delete(self) -> bool: ...
    def delete_by_id(self, id: str) -> bool: ...
    def delete_by_name(self, name: str) -> bool: ...
    def delete_by_metadata(self, metadata: Dict[str, Any]) -> bool: ...
    def delete_by_content_id(self, content_id: str) -> bool: ...
    def get_supported_search_types(self) -> List[str]: ...

    # 异步变体
    async def async_create(self) -> None: ...
    async def async_insert(...) -> None: ...
    async def async_search(...) -> List[Document]: ...
```

### 所有 VectorDB 后端

| 后端 | 文件路径 | 说明 |
|------|----------|------|
| PgVector | `vectordb/pgvector/pgvector.py` | PostgreSQL pgvector 扩展 |
| Chroma | `vectordb/chroma/chromadb.py` | ChromaDB |
| Qdrant | `vectordb/qdrant/qdrant.py` | Qdrant 向量数据库 |
| Pinecone | `vectordb/pineconedb/pineconedb.py` | Pinecone |
| Weaviate | `vectordb/weaviate/weaviate.py` | Weaviate |
| Milvus | `vectordb/milvus/milvus.py` | Milvus |
| LanceDB | `vectordb/lancedb/lance_db.py` | LanceDB |
| Redis | `vectordb/redis/redisdb.py` | Redis 向量搜索 |
| MongoDB | `vectordb/mongodb/mongodb.py` | MongoDB Atlas 向量搜索 |
| Cassandra | `vectordb/cassandra/cassandra.py` | Apache Cassandra |
| ClickHouse | `vectordb/clickhouse/clickhousedb.py` | ClickHouse |
| Couchbase | `vectordb/couchbase/couchbase.py` | Couchbase |
| SingleStore | `vectordb/singlestore/singlestore.py` | SingleStore |
| SurrealDB | `vectordb/surrealdb/surrealdb.py` | SurrealDB |
| Upstash | `vectordb/upstashdb/upstashdb.py` | Upstash Vector |
| LangChainDB | `vectordb/langchaindb/langchaindb.py` | LangChain 向量存储适配 |
| LlamaIndex | `vectordb/llamaindex/llamaindexdb.py` | LlamaIndex 向量存储适配 |
| LightRAG | `vectordb/lightrag/lightrag.py` | LightRAG 图增强检索 |

## 8. RAG 管线端到端流程

### 流程图

```
[数据源] --> [Reader] --> [Chunking] --> [Embedder] --> [VectorDB]
                                                              |
[用户查询] --> [Embedder] --> [VectorDB.search] --> [Reranker] --> [LLM上下文]
```

### 详细步骤

1. **数据加载**：通过 `Loader`（S3/Azure/GCS/GitHub/SharePoint）或直接路径/URL 获取原始数据
2. **内容读取**：`Reader` 根据文件类型解析为 `Document` 对象
3. **文本分块**：`ChunkingStrategy` 将大文档拆分为适合嵌入的小块
4. **向量嵌入**：`Embedder` 将文本块转换为向量表示
5. **向量存储**：`VectorDb` 存储向量和元数据
6. **查询检索**：用户查询通过 `Embedder` 转为向量，在 `VectorDb` 中搜索相似文档
7. **重排序**：`Reranker` 对检索结果进行精排
8. **上下文注入**：将排序后的文档作为上下文传递给 LLM

### 关键数据结构

```python
# Document 数据类
@dataclass
class Document:
    id: Optional[str] = None
    name: Optional[str] = None
    content: str = ""
    meta_data: Dict[str, Any] = field(default_factory=dict)
    embedder: Optional[Embedder] = None
    embedding: Optional[List[float]] = None
    content_hash: Optional[str] = None
    reranking_score: Optional[float] = None
```

### 搜索隔离机制

当 `isolate_vector_search=True` 时，Knowledge 实例会在插入时添加 `linked_to` 元数据，搜索时按此过滤，实现多个 Knowledge 实例共享同一 VectorDB 时的数据隔离。
