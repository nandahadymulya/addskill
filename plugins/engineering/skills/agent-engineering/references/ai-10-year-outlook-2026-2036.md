# AI Trajectory and 10-Year Strategic Outlook (2026-2036)

This is a scenario-planning aid, not a sourced forecast. Treat all forward-
looking statements, thresholds, and causal claims below as assumptions to
validate against current evidence before relying on them. The baseline section
is a set of claims to check, not a verified survey of the field. Replace or
qualify claims when current primary sources disagree.

## 1. Epistemic Forecasting Rules

Long-term AI analysis is routinely distorted by naive exponential extrapolation (ignoring physical/institutional ceilings) or naive skepticism (ignoring compounding algorithmic/cost curves). Enforce four epistemic rules:

1. **Separate Evidence from Conditional Forecasts:** Distinguish measured baselines through 2026 from scenario projections.
2. **Model Bottlenecks Explicitly:** Capability scales only as fast as the tightest physical, algorithmic, or verification constraint.
3. **Account for Capability-vs.-Diffusion Lag:** Adoption may lag capability because of liability, workflow redesign, legacy integration, and trust gaps. Any duration estimate is an assumption that requires domain-specific evidence.
4. **Attach Falsification Signals:** Every long-horizon claim must state what observable evidence would confirm or refute it.

## 2. Baseline Claims to Verify (Through 2026)

1. **Dual Scaling Engine:** Progress shifted from pre-training scale alone to **pre-training + verifiable outcome RL + inference-time compute** (trading extra test-time reasoning tokens for higher reliability on hard problems).
2. **Expanding Autonomous Task Horizons:** Benchmarks measuring human-equivalent task length completed autonomously (e.g., METR time-horizon evaluations) show steady expansion when models are paired with execution harnesses and tools.
3. **Unit Inference Cost Compression:** Cost per fixed capability tier drops sharply via sparse MoE, quantization, distillation, and custom silicon—making multi-agent verification, parallel sampling, and continuous background monitoring economically viable.
4. **Control-Plane & Protocol Convergence:** Industry converged on interoperable boundaries—**MCP** (tools/data), **A2A** (cross-runtime agent delegation), open `SKILL.md` procedures, and explicit **agent harnesses**—shifting engineering leverage from prompt tricks to runtime reliability.

## 3. Structural Bottlenecks Governing 2026-2036

| Bottleneck Category | Core Constraint | Strategic Impact |
| --- | --- | --- |
| **Physical & Economic** | Power generation/grid buildout, HBM memory bandwidth, fab/packaging capacity, AI capex-to-cashflow payback | Forces ruthless efficiency (smaller specialized models, caching, local/edge inference) and slows pure brute-force cluster scaling |
| **Algorithmic** | Continual/online learning without catastrophic forgetting; causal physical world models; $p^n$ long-horizon reliability decay | Limits drop-in autonomy on novel long-lived organizational roles without external memory & deterministic harnesses |
| **Verification Asymmetry** | Cheap, exact verifiers exist in code/math/simulations; verification in strategy, medicine, law, and unstructured physical work is slow, noisy, or expensive | Progress accelerates dramatically in verifiable domains while non-verifiable domains hit trust and evaluation ceilings |
| **Data & Socio-Technical** | Public high-quality human text saturation; synthetic self-consumption risk; liability/insurance ambiguity; autonomous cyber offense vs. defense | Shifts competitive moat from public training data to proprietary operational feedback loops, simulators, and verified governance |

## 4. Three-Horizon Outlook (2026-2036)

### Horizon 1 (2026-2029): Industrialized Agentic Workflows & Harness Commoditization

**Forecast, conditional on continued capability gains, reliable verification, and viable operating costs.**

- **What Changes:** Verifiable digital work (software delivery, QA, data engineering, security triage, structured operations) transitions from synchronous copilot chat to asynchronous harnessed agent teams running against test suites, sandboxes, and approval gates.
- **What Dies:** Fragile, model-specific prompt engineering and bloated "agent framework wrappers" that reinvent basic tool loops. Managed runtimes and stronger native tool/reasoning models absorb temporary scaffolding.
- **Human Role:** Shifts from typing boilerplate to problem framing, specification rigor, architecture, trust-boundary design, and final accountability.

### Horizon 2 (2030-2032): Continual Memory, Multimodal World Models & Cross-Org Agent Networks

**Forecast, conditional on technical progress, safe deployment, and workable governance.**

- **What Changes:** Improved episodic memory architectures, safer post-deployment adaptation, and multimodal world models push reliability into complex operations, automated scientific/R&D loops, and structured physical/industrial robotics.
- **Economic & Protocol Shift:** Cross-enterprise agent-to-agent commerce and delegation (authenticated A2A-class protocols with scoped capability tokens and audit trails) mature.
- **Where Value Accrues:** Raw foundation model inference commoditizes further; durable moats sit in **proprietary verification environments, domain simulators, canonical provenance-tracked knowledge, and liability-backed trust infrastructure**.

### Horizon 3 (2033-2036): Three Divergent Structural Scenarios

**Forecast scenarios, not probability estimates.** Treat years 7–10 as a scenario cone, not a single point forecast:

| Scenario | Driving Conditions | Winner & Architectural Mandate |
| --- | --- | --- |
| **A. Broad Autonomous Infrastructure** | Breakthroughs in continual learning + sample-efficient world models + energy/compute expansion + cheap automated verifiers across messy domains | Organizations run as human-governed fleets of specialized autonomous systems; formal specification, capital allocation, and alignment governance dominate |
| **B. Asymmetric Verifiable Plateau** | Superhuman autonomy in code/math/digital workflows, while open-ended social, legal, and unstructured physical environments hit persistent reliability and cost walls | Human-in-the-loop hybrid systems endure permanently; deterministic harnesses, verification tooling, and domain-specific UX capture the bulk of economic value |
| **C. Sovereign & Regulated Fragmentation** | Geopolitical compute/export controls, strict AI liability laws, energy caps, or major autonomous security incidents trigger walled enclaves | Model portability, local/on-prem inference, air-gapped harnesses, cryptographic provenance, and fail-closed compliance become non-negotiable |

## 5. No-Regret Architectural Bets & Falsification Signals

### Candidate Robust Bets (assumption: useful across the listed scenarios)

1. **Invest in Verification & Evaluation:** Deterministic test suites, domain simulators, and behavioral regression suites may remain useful across model generations; measure their value against maintenance cost.
2. **Keep Control Planes Model-Agnostic:** Decouple orchestrator state, tool gateways (MCP), skills (`SKILL.md`), and security policies from any single model vendor.
3. **Build Canonical Provenance-Tracked Knowledge:** Clean, structured, access-controlled institutional data outperforms uncurated vector dumps under every retrieval architecture.
4. **Enforce Least Privilege & Revision-Bound Approvals:** These controls address authorization and audit risks; validate their design against the actual runtime and threat model.

### Falsification Signals to Track

- **Leading Indicators for Scenario A (Faster Broad Autonomy):** Repeatable continual learning post-deployment without forgetting; substantially higher reliability on multi-day unscripted cross-application benchmarks; lower verification cost in domains that lack formal graders.
- **Leading Indicators for Scenario B (Asymmetric Plateau):** Persistent benchmark-vs.-production reliability gaps outside code/math despite increased inference-time compute; enterprise ROI concentrating narrowly in verifiable digital pipelines.
- **Leading Indicators for Scenario C (Fragmentation):** Statutory per-action audit mandates, strict regional model/data residency enforcement, or insurance exclusion of unverified autonomous agents.

## References

- [METR task-completion time horizons](https://metr.org/time-horizons/)
- [Model Context Protocol specification](https://modelcontextprotocol.io/specification/2025-11-25)
- [Agent2Agent protocol announcement](https://developers.googleblog.com/a2a-a-new-era-of-agent-interoperability/)
