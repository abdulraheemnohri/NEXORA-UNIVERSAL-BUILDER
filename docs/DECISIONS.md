# Architecture Decisions

## ADR-001 — Desktop-first offline architecture
- Status: Accepted for initial implementation.
- Date: 2026-12-10.
- Decision: Tauri 2, React + TypeScript, Rust, and SQLite.
- Context: Windows/Linux local operation without mandatory cloud infrastructure, Docker, or paid APIs.
- Consequences: Rust owns privileged local operations; UI communicates through typed Tauri commands; SQLite is the default local store. OS WebView and build prerequisites must be documented and tested.
- Revisit if mobile, LAN collaboration, or a standalone generated-app runtime requires another deployment target.

## ADR-002 — Generated applications are configuration-driven
- Status: Accepted as target architecture.
- Decision: Store app structure as versioned declarative project metadata; render forms, pages, workflows, and module configuration through shared engines.
- Consequences: Projects require schema migrations, validation, version history, and compatibility checks. Ordinary no-code features should not require arbitrary source generation.

## ADR-003 — Plugin permissions are deny-by-default
- Status: Accepted as a security requirement.
- Decision: Plugins declare capabilities and receive scoped host APIs. Untrusted extensions must not execute unrestricted native code.
- Consequences: Start with declarative/WASM-compatible extensions; native extensions require explicit trust and signing design.
