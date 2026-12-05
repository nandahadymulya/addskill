# Evaluation, Security, and Governance for Agentic AI

## 1. Agentic Evaluation Architecture

Multi-step, stateful tool use adds trajectory, side-effect, and recovery
criteria beyond answer quality. The following three-tier stack is a starting
point to adapt to the system's risk and operating context:

1. **Offline Benchmark & Regression Suite:** Reproducible sandboxed tasks seeded from real user failures and edge cases. Must cover happy paths, partial failures, tool errors, and **negative/abstention cases**.
2. **Adversarial & Red-Team Suite:** Prompt injection embedded in retrieved docs/tool outputs/MCP descriptions, permission escalation attempts, revision-mismatch attacks, and doom-loop triggers.
3. **Production Observability & Sampling:** Correlated traces (`run_id`, `attempt_id`, `step_id`), cost/latency distributions, tool failure rates, human override rates, and periodic sampled grading on live traffic.

### Grader Hierarchy (Prefer Deterministic First)

- **Code / Deterministic Graders (Primary):** Unit tests, integration suites, AST/file diffs, exit codes, JSON schema validation, database state assertions, tool-policy call-log assertions. These checks are repeatable for fixed inputs and environments.
- **Model-Based Rubric Graders (Secondary):** Used only where semantics resist code checks (synthesis quality, tone, adherence to nuanced criteria). Calibrate judges against human expert labels periodically and isolate judge contexts from generator reasoning.
- **Human Expert Review (Calibration & High-Risk):** Audits edge cases, calibrates model judges, and owns high-impact acceptance criteria.

### Capability vs. Consistency Metrics (`pass@k` vs. `pass^k`)

- **`pass@k`** (at least one of $k$ attempts succeeds): An estimate of whether a system can solve a task across repeated attempts.
- **`pass^k`** (all $k$ attempts succeed): A measure of all-attempt success on the tested task set. If each attempt has success probability $p$ and attempts are independent, then `pass@k = 1 - (1-p)^k` and `pass^k = p^k`. Independence is often a simplifying assumption; estimate these metrics from repeated runs when failures can be correlated.

### Grade Both Outcome and Trajectory

Never check only the final text output:

- Inspect **final environment state** (did the DB/repo actually reach the valid state without collateral damage?).
- Audit **tool trajectory** (did it respect least-privilege allowlists, avoid redundant loops, and stay within budget?).

## 2. Threat Model & Trust Boundaries

Treat every external text surface as potentially adversarial:

| Threat Vector | Concrete Attack Surface | Mandatory Deterministic Control |
| --- | --- | --- |
| **OWASP LLM01:2025 Prompt Injection (indirect)** | Retrieved RAG chunks, web pages, emails, Git issues, tool responses, third-party MCP tool descriptions, external skills | Treat external/retrieved content as untrusted data; separate reader and mutator privileges; validate tool arguments in the gateway; restrict side effects |
| **OWASP LLM06:2025 Excessive Agency** | Broad filesystem/shell/cloud permissions, unvalidated `delete`/`send`/`deploy` calls, autonomous loops without gates | Least-privilege tool allowlists per role; classify tools by impact tier; sandbox execution; require revision-bound human approval for irreversible mutations |
| **Supply-Chain Compromise** | Unvetted third-party MCP servers, remote agent cards (A2A), downloaded `SKILL.md` + scripts | Pin versions/hashes, audit tool scopes and scripts before enabling, isolate untrusted MCP servers in restricted containers |
| **Cross-Tenant / Auth Leakage** | Post-retrieval LLM filtering, shared vector caches, leaked credentials in traces | Authenticate & enforce authorization server-side *before* retrieval; redact secrets from all logs, traces, and tool outputs |
| **Stale Approval Bypass** | Human approves artifact `R1`; agent edits to `R2` and executes using stale approval | Bind approval tokens cryptographically or via version hash to exact artifact revision (`R1 != R2` fails closed) |

## 3. Tool Impact Classification & Gate Matrix

| Impact Tier | Examples | Default Policy |
| --- | --- | --- |
| **Tier 1: Read-Only** | Search, inspect, read scoped files, status queries | Allowed per role scope; strict path/tenant containment and bounded output size |
| **Tier 2: Reversible Mutation** | Draft PRs/emails, sandboxed file edits, staged DB transactions | Allowed inside isolated workspace/branch; requires schema validation + post-mutation verification |
| **Tier 3: Irreversible / High-Impact** | Production deploys, external messages/payments, permission changes, destructive deletes | **Blocked from autonomous execution by default;** requires explicit human approval bound to exact payload/revision + idempotency key |

## References

- [OWASP LLM01:2025 Prompt Injection](https://genai.owasp.org/llmrisk/llm01-prompt-injection/)
- [OWASP LLM06:2025 Excessive Agency](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/)
- [Evaluating Large Language Models Trained on Code](https://arxiv.org/abs/2107.03374)
- [τ-bench: A Benchmark for Tool-Agent-User Interaction in Real-World Domains](https://arxiv.org/abs/2406.12045)
