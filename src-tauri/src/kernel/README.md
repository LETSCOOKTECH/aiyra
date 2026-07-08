# The AIYRA Kernel

## Purpose
The Kernel is the absolute bedrock of the AIYRA Desktop-First Autonomous Work Platform. Its singular purpose is to provide deterministic orchestration, capability-based security, and lifecycle management for all executing code. It provides the generic execution scaffolding that allows independent Runtimes (AI, Browser, Tools, Memory) to operate safely, concurrently, and deterministically without knowing about each other.

## Responsibilities
- **Boot Orchestration:** Safely transitioning the platform from cold start to a running state via a DAG of capabilities.
- **Runtime Infrastructure:** Providing the Canonical Platform (Lifecycle, API, Descriptors, Capability Negotiation, Dependency Resolution) for all Runtimes.
- **Resource Limits:** Enforcing CPU, RAM, Network, and Disk quotas to prevent starvation.
- **Security Boundaries:** Enforcing trust levels, isolation, and sandbox policies.
- **Observability:** Aggregating metrics, traces, and journals for deterministic playback and recovery.
- **Fault Tolerance:** Supervising execution and providing crash isolation and recovery.

## Non-Responsibilities (FORBIDDEN)
- **Domain Behavior:** The Kernel shall **never** implement business logic related to LLMs, Planning, Reasoning, NLP, Browser automation, or specific Tools.
- **External Network Calls:** The Kernel shall not reach out to external web services for its core operations.
- **User Interface:** The Kernel is headless. UI elements exist in the frontend and are coordinated via IPC.

## Dependency Rules (The Law of Downward Dependency)
1. **Kernel components may only depend downward.** 
   `Boot` -> `Runtime Foundation` -> `Core Platform Services`.
2. **Never Upward:** The Kernel must never import or depend on anything in `src/runtime/` or `src/intelligence/` or `src/missions/`.
3. **No Circular Dependencies:** Any circular dependency is an architecture violation and will break the build.

## Public APIs
- The Kernel exposes its surface area primarily through the `Runtime API` (`Start`, `Stop`, `Describe`, `Metrics`) and the Event Bus (typed `UniversalEnvelope` messages).

## Ownership
- Owned by: The Chief Kernel Architect / Core Platform Team.
- Modification to this module requires passing all 5 tiers of the Certification Suite and zero `aiyra-audit` violations.
