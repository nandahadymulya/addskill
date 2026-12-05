# Agent Harness Engineering

## 1. Model vs. Harness vs. Orchestrator

An agent failure can come from the model, runtime, orchestration, or input
data. Inspect traces and system state before assigning a cause.

- **Model:** Probabilistic reasoning engine (weights, attention, decoding, tool selection).
- **Agent Harness:** Deterministic runtime scaffolding wrapping the model—governing the single-agent loop, context lifecycle, sandbox/filesystem substrate, cross-session state continuity, verification backpressure, and eval execution.
- **Orchestrator:** Multi-actor control plane coordinating multiple harnessed agents, handoff protocols, and durable workflow transitions.

The model, runtime, and orchestration can each contribute to context loss,
premature completion, or unverified changes. Extra scaffolding can also add
maintenance and token costs; measure whether each component helps.

The labels **context rot**, **context anxiety**, **Agent-Computer Interface
(ACI)**, and **initializer/worker** below are practitioner terms or patterns,
not standardized subsystems. Treat them as hypotheses to test against the
system's traces and task evaluations.

## 2. Six Core Harness Subsystems

1. **Execution Loop & Doom-Loop Controller:**
   - Wraps the `observe -> reason -> act -> verify` cycle with hard limits (`max_turns`, `max_tokens`, `wall_clock_timeout`).
   - Detects **doom loops** (identical failing tool call repeated, oscillating edits on the same file, zero-diff retries) and breaks the cycle via strategy reset or escalation.
2. **Context & Compaction Manager:**
   - Guards against **context rot** (attention degradation as irrelevant tokens accumulate) and **context anxiety** (models rushing or falsely declaring "done" as they sense context limits approaching).
   - Applies progressive compaction: truncate/externalize bulky older tool outputs to files, preserve exact failing stack traces and file paths, and summarize completed milestones cleanly rather than keeping raw noisy logs.
3. **Environment & Sandbox Substrate:**
   - Provides isolated execution (containers, VMs, ephemeral sandboxes, or Git worktrees), deterministic bootstrap scripts (`init.sh` / healthchecks), and **filesystem-as-external-memory** so large artifacts live on disk and are inspected via targeted slices.
   - Enforces **Agent-Computer Interface (ACI)** ergonomics: consolidated high-value tools, unambiguous enum/parameter schemas, paginated/bounded tool responses, and corrective error messages explaining _why_ a call failed and valid alternatives.
4. **Multi-Session Shift-Work Continuity (Initializer + Worker):**
   - Complex tasks exceed one context window. Treat every fresh session like a new engineer starting a shift with zero memory:
   - _Initializer Pass (run once):_ Converts the high-level spec into an immutable-structure **feature/task ledger** (e.g., JSON list of atomic requirements with `passes: false`), sets up reproducible environment scripts, and writes initial repo/progress state.
   - _Worker Passes (iterated per fresh session):_ Each session runs a fixed cold-start ritual: inspect working directory + git log + progress notes + feature ledger -> pick **one** bounded task -> implement -> verify end-to-end -> leave repo clean -> commit with descriptive message -> update progress notes.
5. **Deterministic Verification & Backpressure:**
   - **Never trust self-reported prose ("everything works").**
   - Wire mechanical truth sources directly into the loop: compilers, static types, linters, unit/integration tests, schema validators, and real runtime/headless browser checks.
   - For subjective or UI-heavy work, pair mechanical checks with an **independent evaluator** (fresh context, read-only + verification tools) rather than letting the generator grade its own work.
6. **Eval & Regression Harness:**
   - Executes representative task suites in clean, reproducible sandboxes, capturing full trajectories, tool calls, token/latency cost, and pass verdicts (`pass@k` and `pass^k`).

## 3. The Bitter Lesson Design Discipline

Rich Sutton's essay argues that methods that scale with computation have
often outperformed hand-built domain rules in AI research. Applying this idea
to harness design is a useful hypothesis, not a guarantee that any particular
prompt or runtime component should be removed.

| Classify Every Harness Component    | Action                                                                                              | Examples                                                                                                                                             |
| ----------------------------------- | --------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Permanent Engineering Invariant** | **Keep & harden.** Stronger models do not remove the need for trust boundaries or mechanical truth. | Sandboxing, least-privilege tool gateways, deterministic tests/typecheckers, idempotency, budget caps, human approval gates, audit logs.             |
| **Model-Compensating Scaffolding**  | **Keep modular & test for deletion.** Strip away as soon as newer models outperform without it.     | Micro-managed chain-of-thought templates, rigid multi-step prompt hints, brittle regex output parsers, forced intermediate summaries on small tasks. |

Compare minimal and current scaffolding on the same evaluation suite after a
material model change. Remove a component only when measured results and
operational requirements support doing so.

## 4. Long-Horizon Debugging Playbook

| Symptom                                               | Likely Root Cause                                                                              | Concrete Fix                                                                                             |
| ----------------------------------------------------- | ---------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Agent declares victory with half-broken features      | Context anxiety; missing external ledger; generator self-grading                               | Add Initializer feature ledger (`passes` boolean only flip-able after tests) + independent verifier pass |
| Fresh session repeatedly spends too long re-orienting | Missing bootstrap steps, noisy repo layout, or no progress artifact                            | Try a reproducible bootstrap script and concise structured progress record                               |
| Quality collapses mid-run after big tool read         | Context rot from unpruned raw logs/dumps                                                       | Truncate tool returns at gateway, write large outputs to temp files, search with targeted line ranges    |
| Agent repeats same broken fix 5 times                 | Missing doom-loop detector or uninformative tool error                                         | Add edit/error fingerprinting circuit breaker + actionable ACI error hints                               |
| Errors can compound over many dependent steps         | Under the simplifying assumption of independent 95% success per step, $0.95^{40} \approx 0.13$ | Measure task-level reliability and use checkpoints plus deterministic verification where applicable      |

## References

- [The Bitter Lesson (Rich Sutton)](http://www.incompleteideas.net/IncIdeas/BitterLesson.html)
