# Architecture

## Goals
NEXORA is a Windows/Linux desktop application factory supporting independent projects and generated management applications while keeping core data and execution local.

## Boundaries
```text
Tauri Desktop Shell
  React + TypeScript UI
    Workspace / Visual Designers / Module Configuration / Generated App Preview
  Rust Command Boundary
    Project Service / Schema & Migration / Workflow / Permissions
    File Service / Plugin Host / SQLite Repository
      Local App Data Directory
```

## Technology
- Tauri 2: desktop shell and OS integration.
- React + TypeScript: visual builder and generated-app renderer.
- Rust: privileged operations, local storage, validation, filesystem, runtime.
- SQLite: embedded default store with explicit schema versioning.
- Playwright and Rust tests: UI and native behavior validation.

## Offline contract
The installed core app must launch, open a local workspace, edit project configuration, run generated local apps, search local data, and create backups without a remote service. Network-dependent connectors, remote AI, cloud sync, and publishing are optional adapters, disabled by default, and never block core operation.

Development dependency installation may need internet unless package registries and Rust crates are pre-cached. This is distinct from runtime offline capability.

## Project isolation
Every project has a stable ID, schema version, configuration, assets, module settings, and workflow definitions. Services receive project context explicitly; queries must validate access and never rely on an unchecked global current-project value.

## Mutation flow
1. UI sends a typed Tauri command.
2. Rust validates input and workspace context.
3. Domain service enforces permissions and invariants.
4. Repository writes in a SQLite transaction.
5. Auditable mutations append an audit event in the same transaction.
6. Local events trigger notifications/workflows.
7. UI refreshes from persisted state.

## Plugin boundary
Plugins are capability-based and receive only declared APIs, scoped data, and explicit filesystem/network permissions. Untrusted extensions must not execute unrestricted native code. Start with a restricted declarative/WASM boundary.

## Failure handling
- Corruption: stop writes, preserve original DB, offer verified restore.
- Migration failure: transactional migration and pre-migration backup.
- Workflow failure: record run state, error, retry policy, idempotency key.
- Plugin failure: isolate plugin and preserve host availability.
- Offline connector: queue only safe-to-retry operations; otherwise report unavailable.

The React renderer is untrusted. Filesystem, process, database, and plugin operations stay behind validated Rust commands. Never accept arbitrary SQL or shell commands from the renderer.
