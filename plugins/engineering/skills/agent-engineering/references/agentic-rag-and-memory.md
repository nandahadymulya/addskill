# Agentic RAG and Memory Architecture

## 1. Three Distinct Memory Tiers

Never collapse all memory into a vector database or one giant system prompt:

1. **Working Context (Ephemeral Turn Window):** Active instructions, goal, recent tool observations, current reasoning. Protected via compaction and strict output truncation.
2. **Session / Run Artifact Store (Structured State):** Plans, feature ledgers, retrieved evidence packets, revision-tagged deliverables stored outside chat transcripts so fresh workers/subagents start cleanly.
3. **Durable Cross-Session Memory (Curated Long-Term Data):** User preferences, domain conventions, institutional knowledge. **Treat durable memory strictly as untrusted reference data**, never as an authoritative policy override—and reconcile staleness/deletions.

## 2. Retrieval Paradigm Decision Matrix

Do not default to Vector RAG or Agentic RAG blindly. Pick the simplest paradigm that solves the query geometry:

| Paradigm | How It Works | Best Fit | Latency / Cost | Primary Failure Mode |
| --- | --- | --- | --- | --- |
| **Static Hybrid RAG** | Single pass: query -> dense + sparse (BM25) + optional rerank -> generate | High-QPS FAQ, single-hop factual lookup, strict P95 SLA | Low, predictable | Fails on multi-hop dependencies, terminology mismatch, and global corpus questions |
| **Just-in-Time Agentic Search** | Agent uses deterministic search tools (`rg`, AST/symbol lookup, targeted `read_file`) directly on source files | Active codebases, fast-changing repos, structured local docs | Medium (multi-turn) | Fails on fuzzy semantic paraphrases across large unindexed binary/text archives |
| **Agentic Multi-Source RAG** | Planner decomposes query -> routes across vector/lexical/SQL/API/file tools -> grades & iterates within hop caps | Complex cross-system synthesis, multi-hop research, heterogeneous stores | High, variable | Hop loops, token explosion, cascading latency, multi-hop prompt injection |
| **GraphRAG** | Offline entity/relation extraction + community summaries -> local/global graph traversal | Corpus-wide thematic sensemaking ("what are all systemic risks across 5,000 docs?") | Very high index cost; medium-high query cost | Expensive graph builds, brittle incremental updates on fast-churning data |

## 3. Core Agentic RAG Mechanics

1. **Query Planning & Decomposition:** Break multi-hop questions into dependent or parallel sub-queries; apply step-back queries when specific terms miss broader context.
2. **Adaptive Routing (Including No-Retrieval):** Decide *whether* retrieval is needed at all, and route each sub-query to the best backend (hybrid vector+lexical vs. exact code/grep vs. SQL/API vs. GraphRAG).
3. **Self-Reflective & Corrective Loops:**
   - **Self-RAG Pattern:** Explicit critique gates checking (a) retrieval necessity, (b) passage relevance, (c) claim-to-citation support, and (d) overall usefulness—triggering targeted re-retrieval when support fails.
   - **Corrective RAG (CRAG) Pattern:** Grade retrieved set as *Correct*, *Ambiguous*, or *Incorrect*. Strip noisy sentences (knowledge refinement), rewrite query or trigger fallback search when *Ambiguous/Incorrect*, and trigger **calibrated abstention** ("insufficient evidence") instead of hallucinating when budget exhausts.
4. **Isolated Retriever Subagents:** Run multi-hop exploratory search inside a dedicated subagent window that returns only compact, deduplicated, provenance-tagged evidence packets (`document_id`, `source_path`, `revision/commit`, `heading_path`, `excerpt`, `confidence`) to the synthesizer.

## 4. Non-Negotiable Security & Operational Invariants

- **Auth-Before-Retrieval on Every Hop:** Authenticate the caller and derive authorized scope server-side *before* querying vector, lexical, graph, or SQL stores at every single hop. Metadata post-filtering after model inspection is a leakage bug.
- **No Unbounded Loops:** Enforce hard caps on `max_hops`, `max_tool_calls`, `max_retrieved_tokens`, and wall-clock deadline; tune limits to the task and latency budget, then fail closed to abstention or partial cited status.
- **Multi-Hop Prompt Injection (OWASP LLM01):** In Agentic RAG, retrieved text directly steers *next-hop queries and tool calls*—making poisoned documents far more dangerous than in single-pass RAG. Enforce read-only retriever toolsets, wrap retrieved spans as untrusted data, validate query/API parameters in the gateway, and block arbitrary URL/egress pivoting.
- **Freshness & Revocation Sync:** Track `content_hash`, `source_revision`, `chunker_version`, and `embedding_model_version`; make deletions and access revocations idempotent across primary stores, vector indexes, and caches.

## 5. Retrieval Evaluation Discipline

Never deploy Agentic RAG without benchmarking against a **tuned Static Hybrid RAG baseline** (and a no-retrieval baseline):

- **Test Set Taxonomy:** Single-hop exact lookups, conceptual paraphrases, multi-hop cross-document queries, contradictory/stale-version traps, cross-tenant unauthorized probes, and **unanswerable queries**.
- **Core Metrics:**
  - *Retrieval:* Recall@k, NDCG, provenance accuracy.
  - *Agentic Efficiency:* Mean hops per solved query, tool-error rate, P95 latency, total tokens per resolved query.
  - *Trustworthiness:* Citation faithfulness (claims supported by cited spans), **abstention precision/recall** (refusing to guess when evidence is missing), and zero cross-scope leakage.

## References

- [Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks](https://arxiv.org/abs/2005.11401)
- [Self-RAG](https://arxiv.org/abs/2310.11511)
- [Corrective Retrieval-Augmented Generation](https://arxiv.org/abs/2401.15884)
- [OWASP Top 10 for LLM Applications](https://genai.owasp.org/llm-top-10/)
