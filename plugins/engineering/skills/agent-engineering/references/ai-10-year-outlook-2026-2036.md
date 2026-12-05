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

1. **Possible change in model development:** One hypothesis is that pretraining, outcome-based training, and additional inference-time computation will continue to contribute to capability. Verify current evidence and task-specific effects before treating this as a trend.
2. **Task-completion horizons:** METR publishes estimates of task durations at which tested agents meet a specified reliability level. Results depend on its task set, evaluation setup, and date; do not treat them as universal autonomy measures.
3. **Inference costs:** Costs may fall for some capability levels as hardware and inference methods improve, but economics vary by model, workload, utilization, and quality target.
4. **Protocols and runtime design:** MCP and A2A provide protocol specifications for different interaction needs. Their adoption and effect on engineering practice remain questions to verify, not evidence that one architecture is converging.

## 3. Structural Bottlenecks Governing 2026-2036

| Bottleneck Category        | Core Constraint                                                                                                                                             | Strategic Impact                                                                                                                                                                                                                                |
| -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Physical & Economic**    | Power generation/grid buildout, HBM memory bandwidth, fab/packaging capacity, AI capex-to-cashflow payback                                                  | Could favor efficiency-oriented methods or slow some scaling paths; pace depends on supply and economics                                                                                                                                        |
| **Algorithmic**            | Continual/online learning without catastrophic forgetting; causal physical world models; long-horizon reliability                                           | Could constrain autonomy in unfamiliar, long-running tasks; evaluate with task-specific evidence                                                                                                                                                |
| **Verification Asymmetry** | Cheap, exact verifiers exist in code/math/simulations; verification in strategy, medicine, law, and unstructured physical work is slow, noisy, or expensive | Forecast: progress may be faster in verifiable domains, while non-verifiable domains may face trust and evaluation ceilings. This forecast would be weakened if progress rates converge across these domains despite the verification-cost gap. |
| **Data & Socio-Technical** | Public data availability, synthetic-data quality, liability, insurance, and security risks                                                                  | Could increase the value of operational feedback, simulators, and governance; assess for the domain and market                                                                                                                                  |

## 4. Three-Horizon Outlook (2026-2036)

### Horizon 1 (2026-2029): Agentic Workflows and Runtime Components

**Forecast, conditional on continued capability gains, reliable verification, and viable operating costs.**

- **Possible shift:** Some verifiable digital tasks may move from synchronous assistance to asynchronous workflows with tests, sandboxes, and approval gates if reliability and cost meet their requirements.
- **Possible trade-off:** Managed runtimes may absorb some custom orchestration code; teams may retain custom components where control, latency, or audit needs justify the maintenance.
- **Human responsibilities:** Task framing, verification criteria, trust boundaries, and accountability may remain central in higher-impact workflows.

### Horizon 2 (2030-2032): Memory, Multimodal Systems, and Cross-Organization Agents

**Forecast, conditional on technical progress, safe deployment, and workable governance.**

- **Forecast assumption:** Continued progress in episodic memory and multimodal systems could expand their use in complex operations, research, and structured robotics. Adoption depends on reliability, cost, and safety.
- **Forecast assumption:** Cross-organization delegation could grow if identity, authorization, interoperability, and audit requirements are met.
- **Possible business effect:** Verification environments, simulators, provenance, and governance may differentiate deployments. Validate this against each market rather than assuming it will.

### Horizon 3 (2033-2036): Three Divergent Structural Scenarios

**Forecast scenarios, not probability estimates.** Treat years 7–10 as a scenario cone, not a single point forecast:

| Scenario                                   | Driving Conditions                                                                                                                                                   | Winner & Architectural Mandate                                                                                                                                |
| ------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **A. Broad Autonomous Infrastructure**     | Breakthroughs in continual learning + sample-efficient world models + energy/compute expansion + cheap automated verifiers across messy domains                      | Organizations run as human-governed fleets of specialized autonomous systems; formal specification, capital allocation, and alignment governance dominate     |
| **B. Asymmetric Verifiable Plateau**       | Superhuman autonomy in code/math/digital workflows, while open-ended social, legal, and unstructured physical environments hit persistent reliability and cost walls | Human-in-the-loop hybrid systems endure permanently; deterministic harnesses, verification tooling, and domain-specific UX capture the bulk of economic value |
| **C. Sovereign & Regulated Fragmentation** | Geopolitical compute/export controls, strict AI liability laws, energy caps, or major autonomous security incidents trigger walled enclaves                          | Model portability, local/on-prem inference, air-gapped harnesses, cryptographic provenance, and fail-closed compliance become non-negotiable                  |

## 5. Candidate Strategies and Falsification Signals

### Candidate strategies (hypotheses to assess against local requirements)

1. **Invest in Verification & Evaluation:** Deterministic test suites, domain simulators, and behavioral regression suites may remain useful across model generations; measure their value against maintenance cost.
2. **Keep Control Planes Model-Agnostic:** Decouple orchestrator state, tool gateways (MCP), skills (`SKILL.md`), and security policies from any single model vendor.
3. **Track knowledge provenance:** Structured, access-controlled, provenance-tracked sources may improve freshness and auditability; compare them with simpler retrieval approaches on the target corpus.
4. **Enforce Least Privilege & Revision-Bound Approvals:** These controls address authorization and audit risks; validate their design against the actual runtime and threat model.

### Falsification Signals to Track

- **Leading Indicators for Scenario A (Faster Broad Autonomy):** Repeatable continual learning post-deployment without forgetting; substantially higher reliability on multi-day unscripted cross-application benchmarks; lower verification cost in domains that lack formal graders.
- **Leading Indicators for Scenario B (Asymmetric Plateau):** Persistent benchmark-vs.-production reliability gaps outside code/math despite increased inference-time compute; enterprise ROI concentrating narrowly in verifiable digital pipelines.
- **Leading Indicators for Scenario C (Fragmentation):** Statutory per-action audit mandates, strict regional model/data residency enforcement, or insurance exclusion of unverified autonomous agents.

## References

- [METR task-completion time horizons](https://metr.org/time-horizons/)
- [Model Context Protocol specification, 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28)
- [A2A protocol specification](https://a2a-protocol.org/latest/specification/)
