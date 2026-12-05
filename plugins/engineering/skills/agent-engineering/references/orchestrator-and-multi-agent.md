# Orchestrator and Multi-Agent Architecture

## 1. Primitive Taxonomy & Three Architectural Planes

Conflating primitives produces context bloat, brittle prompts, and missing security boundaries. Assign every component to exactly one primitive and plane:

| Primitive | Core Question | Plane | Invocation / Lifecycle | Must NOT Own |
| --- | --- | --- | --- | --- |
| **Rules** (`AGENTS.md`) | What constraints always apply? | Execution (constraint) | Always loaded per scope | Task playbooks, bulky docs, hard security enforcement |
| **Skill** (`SKILL.md`) | How should a repeatable task run? | Execution (procedure) | Progressive disclosure on trigger | Durable workflow state, OS permissions, approval gates |
| **Tool / MCP** | What external action or data exists? | Capability | Schema-validated model/runtime call | Multi-step workflow logic or authorization decisions |
| **Agent / Subagent** | Who reasons and acts in a scoped window? | Execution (actor) | Prompt or parent delegation | Global workflow authority or cross-actor state |
| **Workflow** | In what fixed order do steps run? | Control / Execution | Deterministic code or graph | Unbounded open-ended loops without caps |
| **Orchestrator** | How are actors, state, and gates coordinated? | Control | Top-level runtime +/or coordinator | Unvalidated tool execution or raw context dumping |

### The Three Planes

1. **Control Plane:** Owns intent classification, routing topology, durable workflow state machine, budgets/timeouts, concurrency limits, and human approval gates.
2. **Execution Plane:** Active agents/subagents operating in isolated context windows, constrained by always-on rules and guided on-demand by triggered skills.
3. **Capability Plane:** Tools and MCP servers exposing read-only, reversible, and irreversible operations behind a deterministic **Tool Gateway** that enforces schemas, allowlists, containment, and redaction.

## 2. Internal Anatomy of the Orchestration Layer

Production orchestrators implement six distinct control-plane subsystems:

1. **Router & Scheduler:** Classifies intent, selects execution topology (single-agent, sequential, parallel, loop, coordinator, or handoff), and schedules stages.
2. **State & Checkpoint Engine:** Owns durable IDs (`workspace_id`, `workflow_id`, `execution_id`, `attempt_id`), explicit state progression (`created -> planned -> executing -> evaluating -> approved/rejected/failed`), artifact revision IDs, and checkpoints for deterministic resume. **Never infer state transitions from natural-language prose alone.**
3. **Context & Memory Broker:** Assembles least-necessary scoped context per actor, separates raw transcript history from structured run artifacts, and enforces compaction boundaries.
4. **Handoff & Protocol Bus:** Enforces typed inter-step contracts across three distinct boundaries:
   - *Local Subagent (In-process):* Typed objective, scoped artifact pointers, narrow tool allowlist, schema-validated output.
   - *Remote Peer Agent (A2A):* Agent cards, asynchronous task lifecycle, opaque artifacts across trust boundaries—authenticate callers and treat remote payloads as untrusted data.
   - *External Capability (MCP / Tool Gateway):* Structured tool arguments and bounded results—MCP is an interoperability protocol, **never** a security boundary.
5. **Policy, Guardrail & Approval Interceptor:** Enforces input/output guardrails, pre-tool allowlists, sandboxing, and revision-bound human-in-the-loop gates before irreversible actions.
6. **Observability & Replay:** Emits correlated traces (`run_id`, `attempt_id`, `step_id`), token/latency accounting, failure tags, and deterministic event logs for offline replay.

## 3. Multi-Agent Topologies & Cross-Lab Terminology

| Topology / Pattern | Mechanism | OpenAI (Agents SDK) | Anthropic | Google (Cloud / ADK) | Use When | Avoid When |
| --- | --- | --- | --- | --- | --- | --- |
| **Centralized** | Single manager invokes specialists & synthesizes | Manager (`Agent.as_tool`) | Orchestrator-workers | Coordinator / `AgentTool` | Unified UX, central guardrails, fan-out + synthesis | Latency-sensitive linear flows; manager window becomes bottleneck |
| **Decentralized** | Peers transfer active control directly | Decentralized (`handoffs`) | Routing / scoped delegation | Collaborative `transfer_to_agent` / A2A | Distinct operational phases or triage branches | Need global state audit or unified cross-turn accountability |
| **Deterministic Pipeline** | Fixed code/graph sequence | Code-driven workflow | Prompt chaining | `SequentialAgent` | Known steps, strict ordering, repeatable transforms | Open-ended tasks requiring dynamic path discovery |
| **Concurrent Fan-Out** | Independent parallel branches + aggregate | Async parallel calls | Parallelization (sectioning / voting) | `ParallelAgent` | Independent search/review slices or majority voting | Tight sequential data dependencies |
| **Bounded Critique Loop** | Generator produces; critic verifies until criteria/cap | Guardrail / critic retry | Evaluator-optimizer | `LoopAgent` | Clear acceptance criteria + objective critic | Subjective tasks with no crisp exit condition |
| **Combined / Hybrid** | Deterministic runtime + coordinator + sub-patterns | Triage handoffs + Manager sub-teams | Lead orchestrator + parallel workers + evaluator | Coordinator + Sequential/Parallel/Loop | Production scale with mixed predictability & ambiguity | Trivial single-domain tasks |

## 4. Reliability, Concurrency & Failure Contracts

- **Retry Safety & Idempotency:** Separate pure reads/computation from side-effectful mutations. Attach idempotency keys to external writes and reconcile partial execution before retrying unknown outcomes.
- **Optimistic Concurrency:** Guard shared workflow/blackboard state with version checks (compare-and-swap) so parallel branches cannot silently clobber each other.
- **Revision-Bound Approvals:** Approval of artifact revision `R1` must be invalidated automatically if the agent mutates it to `R2`.
- **Circuit Breakers & Budgets:** Enforce hard limits on `max_turns`, `max_parallel_workers`, `max_handoffs` (prevents peer ping-pong loops), wall-clock timeouts, and consecutive non-progressing failures.
- **Provider Fallback Invariant:** Switch fallback models only when tool-calling fidelity, structured output schema compliance, and policy guarantees remain equivalent.

## 5. Multi-Agent Anti-Patterns (Red-Team Checklist)

- **Premature Multi-Agent Sprawl:** Spawning multiple specialists with duplicated contexts for a task one well-tooled agent can handle adds coordination paths and may raise token cost. Measure the overhead on the target workload; do not assume a universal multiplier.
- **Free-Form Prose Handoffs:** Passing unvalidated chat transcripts between agents causes telephone-game drift. Mandate typed JSON/artifact handoff schemas.
- **Recursive Subagent Anarchy:** Allowing worker subagents to spawn unbounded nested subagents breaks budget control and trace observability. Restrict orchestration authority to the control plane.
- **Shared Mutable Context Dumping:** Letting every worker append raw tool logs to a single shared conversation triggers context rot across all downstream steps.

## References

- [Agent2Agent protocol announcement](https://developers.googleblog.com/a2a-a-new-era-of-agent-interoperability/)
- [Model Context Protocol specification](https://modelcontextprotocol.io/specification/2025-11-25)
