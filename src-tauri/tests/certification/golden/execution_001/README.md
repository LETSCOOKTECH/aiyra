# Execution Trace 001 - "Boot & Workspace Initialization"

This dataset contains the golden state for a fresh OS boot and workspace creation.
It is used by the `golden_replay_test` to verify that the journal, reducers, and projections remain deterministic across versions.

## Manifest
- `commands.json`: The sequence of commands issued to the `Dispatcher`.
- `events.json`: The expected journal events resulting from the commands.
- `checkpoint.json`: The expected OS checkpoint after processing all events.
- `projections.json`: The expected Read Model state after all events.
- `expected_hash.json`: The cryptographic `StateHash` that the OS must produce at the end of the trace.
