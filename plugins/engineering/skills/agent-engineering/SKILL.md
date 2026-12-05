---
name: agent-engineering
description: >-
  Designs, audits, debugs, evaluates, and forecasts agentic systems, including
  orchestrators, agent harnesses, multi-agent workflows, retrieval, memory,
  security, and evaluation. Use for architecture or reliability work on systems
  where models use tools or coordinate across steps. Do not use for ordinary
  scoped code changes (code-engineering), infrastructure-as-code (cloud-engineering),
  routine documentation, or general knowledge-base curation.
metadata:
  author: nandahadymulya
---

# Agent Engineering

## Overview

Design and assess systems where models use tools, retain state, retrieve evidence, or coordinate work across agents. Prefer the simplest design that meets measured requirements, and separate behavioral guidance from controls enforced by software.

## When to Use

- Design or review an agent harness, orchestrator, multi-agent workflow, agentic retrieval or memory system, or agent security and evaluation plan.
- Diagnose long-running tool use, context loss, handoff failures, ungrounded retrieval, or agent reliability problems.
- Analyze agent-system strategy or future trajectories when explicitly requested; load the forecast reference only for that mode and label projections as assumptions or forecasts.
- Do not use for a bounded implementation or bug fix in an existing codebase; use code-engineering.
- Do not use for Terraform or environment configuration; use cloud-engineering.
- Do not use for general repository documentation, knowledge-base maintenance, or personal corpus curation.

## Core Process

1. **Classify the request.** Choose the primary mode: architecture, critique/audit, debugging, evaluation, or forecast. Combine modes only when the request needs both. Identify the required outcome, hard constraints, affected actors and systems, and the nearest task that should not trigger this skill.
2. **Load only relevant material.** Use the reference table below. For forecasts, read `ai-10-year-outlook-2026-2036.md` only when the user asks for strategic or future-looking analysis. Treat its outlook as conditional scenarios, not established fact.

   | Question | Reference |
   | --- | --- |
   | Orchestrator boundaries, state, topologies, handoffs, and coordination | [orchestrator-and-multi-agent.md](references/orchestrator-and-multi-agent.md) |
   | Agent runtime, context, sandbox, continuity, and verification | [agent-harness-engineering.md](references/agent-harness-engineering.md) |
   | Retrieval, memory, provenance, and multi-hop search | [agentic-rag-and-memory.md](references/agentic-rag-and-memory.md) |
   | Evals, threat boundaries, tool impact, and approvals | [evaluation-security-and-governance.md](references/evaluation-security-and-governance.md) |
   | Requested 2026–2036 strategic outlook | [ai-10-year-outlook-2026-2036.md](references/ai-10-year-outlook-2026-2036.md) |

3. **Establish a baseline and boundaries.** Compare the proposal with the simplest viable option, including a single agent, deterministic workflow, or static hybrid retrieval where relevant. Name the specific measured failure or requirement that justifies more complexity. Map model, harness, orchestration, policy, skill, and tool responsibilities. Put authorization, budgets, state transitions, and irreversible-action gates in deterministic runtime controls, not prompts.
4. **Trace failure and cost.** Identify trust boundaries, untrusted inputs, state ownership, retries, concurrency, compounding failure, recovery, and observability. Estimate token, latency, and operating costs when inputs exist; label assumptions and avoid invented metrics. Bound loops, tool calls, parallelism, and deadlines.
5. **Set evidence and decision criteria.** Separate observed evidence from assumptions and recommendations. Define measurable acceptance criteria, baseline comparisons, and signals that would falsify the design. Prefer deterministic checks; use calibrated rubric graders or human review only for criteria that mechanical checks cannot establish.
6. **Deliver for the selected mode.** Architecture: baseline, target boundaries, trade-offs, failure/recovery contract, and evaluation plan. Audit: ranked findings with concrete failure paths and remediations. Debug: ranked hypotheses, evidence needed, and targeted experiments. Evaluation: task set, graders, metrics, and baseline. Forecast: evidence, structural constraints, conditional scenarios, no-regret choices, and falsification signals.
7. **Verify the handoff.** Tie each material claim to observed evidence or label it as an assumption/forecast. Report unresolved constraints, checks not run, operational risks, and what evidence would change the recommendation. Do not claim a design is secure or reliable based only on its prompt or final answer.

## Common Rationalizations

| Rationalization | Reality |
| --- | --- |
| A capable model makes a multi-agent design automatically worthwhile. | Add actors only when a measured need for isolation, parallelism, or distinct permissions outweighs coordination, cost, and failure overhead. |
| Prompt instructions are enough to enforce a boundary. | Prompts guide behavior; code and gateways enforce permissions, budgets, state transitions, and approval gates. |
| A successful final answer proves the workflow is reliable. | Inspect the trajectory and final system state against repeatable acceptance checks. |
| A long-range forecast is a likely outcome. | Scenarios depend on explicit assumptions and need observable falsification signals. |

## Red Flags

- More agents, retrieval loops, or persistent memory are proposed without a baseline comparison or bounded benefit.
- Retrieved text, tool responses, or remote-agent outputs can silently change instructions or expand permissions.
- Workflow state, approval, or completion is inferred from free-form prose rather than validated artifacts or events.
- Forecasts, benchmarks, cost figures, or citations are presented without traceable evidence and uncertainty labels.
- A final answer is treated as proof while tool calls, side effects, or resulting state remain unchecked.

## Verification

- [ ] The selected mode, simplest viable baseline, and justification for added complexity are explicit.
- [ ] Responsibilities, trust boundaries, state ownership, and deterministic enforcement points are identified.
- [ ] The recommendation has measurable checks, bounded failure/recovery behavior, and relevant cost or risk assumptions.
- [ ] Observed evidence is distinguished from assumptions and forecasts; gaps and falsification signals are named.
- [ ] Only the references needed for the request were loaded, and the final recommendation matches the evidence.
