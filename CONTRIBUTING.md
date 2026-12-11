# Contributing

- Keep the core runtime offline-capable.
- Do not add mandatory hosted services, paid APIs, Docker, or telemetry.
- Keep native privileges in Rust commands; validate all inputs.
- Add migrations for persistent schema changes.
- Add tests for every domain behavior and critical user journey.
- Never fabricate integration availability or business metrics.
- Preserve user data during upgrades and failures.
- Update `PROJECT_STATUS.md` and architecture docs when scope changes.

Before submitting:

```bash
npm run build
npm run test:e2e
cd src-tauri && cargo fmt --check && cargo test && cargo check
```

Document tests that cannot run locally and why.
