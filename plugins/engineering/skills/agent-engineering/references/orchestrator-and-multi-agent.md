# Orchestrator and Multi-Agent Architecture

## 1. Primitive Taxonomy & Three Architectural Planes

This taxonomy is a design aid, not a required standard. A system may combine
these responsibilities or omit components it does not need. Map each component
to its primary responsibility to make ownership and boundaries reviewable.

| Primitive               | Core Question                                 | Plane                  | Invocation / Lifecycle              | Must NOT Own                                           |
| ----------------------- | --------------------------------------------- | ---------------------- | ----------------------------------- | ------------------------------------------------------ |
| **Rules** (`AGENTS.md`) | What constraints always apply?                | Execution (constraint) | Always loaded per scope             | Task playbooks, bulky docs, hard security enforcement  |
| **Skill** (`SKILL.md`)  | How should a repeatable task run?             | Execution (procedure)  | Progressive disclosure on trigger   | Durable workflow state, OS permissions, approval gates |
| **Tool / MCP**          | What external action or data exists?          | Capability             | Schema-validated model/runtime call | Multi-step workflow logic or authorization decisions   |
| **Agent / Subagent**    | Who reasons and acts in a scoped window?      | Execution (actor)      | Prompt or parent delegation         | Global workflow authority or cross-actor state         |
| **Workflow**            | In what fixed order do steps run?             | Control / Execution    | Deterministic code or graph         | Unbounded open-ended loops without caps                |
| **Orchestrator**        | How are actors, state, and gates coordinated? | Control                | Top-level runtime +/or coordinator  | Unvalidated tool execution or raw context dumping      |

### The Three Planes

1. **Control Plane:** Owns intent classification, routing topology, durable workflow state machine, budgets/timeouts, concurrency limits, and human approval gates.
2. **Execution Plane:** Agents operating in scoped contexts, constrained by rules and guided by task procedures.
3. **Capability Plane:** Tools and MCP servers exposing operations. Enforce schemas, authorization, containment, and redaction in the host runtime or gateway; MCP standardizes protocol exchange and does not replace those controls.

## 2. Internal Anatomy of the Orchestration Layer

One useful control-plane decomposition has six responsibilities. They may be
implemented together or separately, depending on the system:

1. **Router & Scheduler:** Classifies intent, selects an execution topology, and schedules stages. Use deterministic routing for fixed policy; use model classification only where ambiguity requires it, with a validated fallback.
2. **State & Checkpoint Engine:** Owns durable IDs (`workspace_id`, `workflow_id`, `execution_id`, `attempt_id`), explicit state progression (`created -> planned -> executing -> evaluating -> approved/rejected/failed`), artifact revision IDs, and checkpoints for deterministic resume. **Never infer state transitions from natural-language prose alone.**
3. **Context & Memory Broker:** Assembles least-necessary scoped context per actor, separates raw transcript history from structured run artifacts, and enforces compaction boundaries.
4. **Handoff & Protocol Bus:** Defines typed inter-step contracts for the relevant boundaries:
   - _Local Subagent (In-process):_ Typed objective, scoped artifact pointers, narrow tool allowlist, schema-validated output.
   - _Remote Peer Agent (A2A):_ Agent cards, asynchronous task lifecycle, opaque artifacts across trust boundaries—authenticate callers and treat remote payloads as untrusted data.
   - _External Capability (MCP / Tool Gateway):_ Structured tool arguments and bounded results. The host still owns authorization and enforcement.
5. **Policy, Guardrail & Approval Interceptor:** Enforces input/output guardrails, pre-tool allowlists, sandboxing, and revision-bound human-in-the-loop gates before irreversible actions.
6. **Observability & Replay:** Emits correlated traces (`run_id`, `attempt_id`, `step_id`), token/latency accounting, failure tags, and deterministic event logs for offline replay.

## 3. Multi-Agent Topologies and Framework Examples

The framework entries are examples, not one-to-one equivalents. Anthropic's
guide notes that its tooling examples have changed; use it here for workflow
concepts, not current API instructions. Check each framework's current docs
before applying an API or product label.

| Topology / Pattern          | Mechanism                                                       | OpenAI (Agents SDK)                 | Anthropic                                         | Google (Cloud / ADK)                                      | Use When                                             | Avoid When                                                        |
| --------------------------- | --------------------------------------------------------------- | ----------------------------------- | ------------------------------------------------- | --------------------------------------------------------- | ---------------------------------------------------- | ----------------------------------------------------------------- |
| **Centralized**             | Single manager invokes specialists and synthesizes              | Manager (`Agent.as_tool`)           | Orchestrator-workers                              | `AgentTool` or a graph workflow                           | One agent owns the user-facing answer                | Latency-sensitive linear flows; manager window becomes bottleneck |
| **Decentralized / handoff** | A specialist takes over the active interaction                  | Handoffs                            | Specialist routing (not necessarily peer-to-peer) | Agent routing or A2A for cross-runtime peers              | Routing should change who owns the next stage        | Need one manager to synthesize all results                        |
| **Deterministic Pipeline**  | Fixed code/graph sequence                                       | Code-driven workflow                | Prompt chaining                                   | Graph workflow                                            | Known steps, strict ordering, repeatable transforms  | Open-ended tasks requiring dynamic path discovery                 |
| **Concurrent Fan-Out**      | Independent parallel branches + aggregate                       | Async parallel calls                | Parallelization (sectioning / voting)             | Graph workflow with parallel branches                     | Independent search/review slices                     | Tight sequential data dependencies                                |
| **Bounded Critique Loop**   | Generator produces; evaluator checks criteria until pass or cap | Custom code loop                    | Evaluator-optimizer                               | Graph or dynamic workflow with an explicit exit condition | Clear acceptance criteria and a bounded retry budget | Subjective work with no usable exit condition                     |
| **Combined / Hybrid**       | Deterministic runtime combined with model-driven stages         | Custom code plus agents or handoffs | Combined patterns                                 | Combined agents or graph workflows                        | Known steps plus bounded ambiguous decisions         | Small tasks where coordination adds no measured value             |

## 4. Reliability, Concurrency & Failure Contracts

- **Retry Safety & Idempotency:** Separate pure reads/computation from side-effectful mutations. Attach idempotency keys to external writes and reconcile partial execution before retrying unknown outcomes.
- **Optimistic Concurrency:** Guard shared workflow/blackboard state with version checks (compare-and-swap) so parallel branches cannot silently clobber each other.
- **Revision-Bound Approvals:** Approval of artifact revision `R1` must be invalidated automatically if the agent mutates it to `R2`.
- **Circuit Breakers & Budgets:** Enforce hard limits on `max_turns`, `max_parallel_workers`, `max_handoffs` (prevents peer ping-pong loops), wall-clock timeouts, and consecutive non-progressing failures.
- **Provider Fallback Invariant:** Switch fallback models only when tool-calling fidelity, structured output schema compliance, and policy guarantees remain equivalent.

## 5. Multi-Agent Anti-Patterns (Red-Team Checklist)

- **Premature Multi-Agent Sprawl:** Spawning multiple specialists with duplicated contexts for a task one well-tooled agent can handle adds coordination paths and may raise token cost. Measure the overhead on the target workload; do not assume a universal multiplier.
- **Free-Form Prose Handoffs:** Passing unvalidated chat transcripts between agents causes telephone-game drift. Mandate typed JSON/artifact handoff schemas.
- **Unbounded Nested Delegation:** Allowing workers to spawn unlimited nested workers makes budgets and traces harder to control. Set explicit delegation limits in the runtime.
- **Shared Mutable Context Dumping:** Letting every worker append raw tool logs to a single shared conversation triggers context rot across all downstream steps.

## References

- [OpenAI Agents SDK: Agents](https://openai.github.io/openai-agents-python/agents/)
- [Anthropic: Building effective agents](https://www.anthropic.com/research/building-effective-agents)
- [Google ADK: Custom agent workflows](https://adk.dev/agents/custom-agents/)
- [A2A protocol specification](https://a2a-protocol.org/latest/specification/)
- [MCP specification, 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28)
