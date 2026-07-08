# ADR 001: Runtime Foundation Subsystem

## Status
Accepted (v1.0)

## Context
AIYRA requires a generic orchestration scaffolding that allows decoupled runtimes (AI, memory, tools, execution) to run concurrently, safely, and deterministically. In early iterations, runtime definitions were scattered across `src/kernel/`, `src/runtime/`, and `src/security/`, leading to duplicate concepts (e.g., three separate `manifest.rs` implementations) and fragile lifecycle management.

To fix this, we need a unified **Runtime Platform** owned exclusively by the Kernel, entirely devoid of domain business logic. This platform must be structured into 5 core systems: Foundation, Management, Execution, Observation, and Governance. 

This ADR specifically addresses the **Runtime Foundation**.

## Decision
We will establish the `kernel::runtime::foundation` module as the absolute baseline for all execution in AIYRA.

The Runtime Foundation will contain:
1. **Contract (`contract.rs`)**: The fundamental traits that every runtime must implement (Ownership, Isolation, Resource Limits, Health, Observability, Security, Upgrade, Persistence, Shutdown).
2. **Descriptor (`descriptor.rs`)**: The canonical structures for `RuntimeManifest`, Metadata, and Configuration Schemas.
3. **API (`api.rs`)**: The standardized interface for interacting with a runtime (Start, Stop, Pause, Resume, Restart, Reload, Describe, Health, Metrics, Events).
4. **Lifecycle (`lifecycle.rs`)**: A strict Finite State Machine defining where a runtime is in its existence (Created -> Discovered -> Validated -> Registered -> Initialized -> Ready -> Running -> Suspended -> Recovering -> Stopping -> Stopped -> Destroyed).
5. **State (`state.rs`)**: A State Manager tracking the execution state and handling checkpoint/restore semantics.

## Consequences
- **Positive:** No future runtime can be created without strictly adhering to these baseline contracts. Duplicate manifests and scattered APIs are eliminated. Backward compatibility is mathematically guaranteed because this module sits at the very bottom of the dependency DAG.
- **Negative/Risk:** High barrier to entry for creating simple prototype runtimes. Any new runtime must implement the rigorous API and Lifecycle state machines. We accept this friction in exchange for platform stability.
