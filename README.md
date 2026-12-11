# NEXORA UNIVERSAL BUILDER

Offline-first, no-code desktop application factory for Windows and Linux.

NEXORA lets people build, configure, run, and package management applications without writing code. It is not limited to complaint handling: the platform provides reusable business modules, visual designers, a local runtime, and an extension architecture.

## Principles
- Local-first: core features and generated applications work offline.
- No mandatory cloud, Firebase, hosted database, paid API key, SaaS account, or Docker.
- Windows and Linux desktop targets.
- Visual configuration for forms, pages, data models, workflows, permissions, and dashboards.
- Honest integrations: external services remain unavailable until a real connector is configured and verified.
- Donation-supported core; optional commercial extensions may be separate.

## Built-in modules
1. Complaint and service requests
2. Notification engine
3. Document and file manager
4. Calendar and scheduling
5. Inventory management
6. Customer and employee management
7. Task and project management
8. Billing and finance
9. Search and filtering
10. Audit logs
11. Localization and themes
12. Plugin and extension manager
13. Reporting and analytics

Every module is intended to provide persistent local storage, permission checks, audit events, workflow triggers/actions, import/export, and offline behavior. Scope is not a claim that all modules are already implemented; see [PROJECT_STATUS.md](PROJECT_STATUS.md).

## Foundation stack
- Tauri 2 desktop shell
- React + TypeScript + Vite frontend
- Rust native core
- SQLite via bundled rusqlite
- Playwright UI tests
- GitHub Actions CI

## Development
Prerequisites: Node.js 20+, Rust stable, and Tauri 2 platform prerequisites. Windows needs Microsoft C++ Build Tools and WebView2 Runtime. Linux needs WebKitGTK 4.1, GTK 3, and Tauri-supported system libraries.

```bash
npm install
npm run tauri dev
npm run build
npx playwright install chromium
npm run test:e2e
cd src-tauri && cargo fmt --check && cargo test && cargo check
```

Build desktop bundles with `npm run tauri build`. First dependency installation/build may require internet or pre-cached packages; the installed core runtime is designed not to need internet.

## Documentation
- [Project status](PROJECT_STATUS.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Module catalog](docs/MODULE_CATALOG.md)
- [Roadmap](docs/ROADMAP.md)
- [Security](docs/SECURITY.md)
- [Decisions](docs/DECISIONS.md)
- [Plugin contract](docs/PLUGIN_CONTRACT.md)

## License
License selection is pending. No license terms are granted by this README.
