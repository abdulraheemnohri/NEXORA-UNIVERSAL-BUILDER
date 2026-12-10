# Security Model

## Principles
- Local-first does not mean trust-everything.
- The UI is untrusted; native commands are the security boundary.
- Least privilege applies to users, modules, plugins, and connectors.
- Sensitive operations must be auditable and reversible where possible.

## Required controls
- Passwords hashed with Argon2id; never store plaintext passwords.
- Use OS-protected key storage where available; never hard-code encryption keys.
- Use parameterized SQLite queries; never accept renderer-supplied arbitrary SQL.
- Enforce project-scoped authorization on every data operation.
- Restrict file access to workspace and explicitly granted directories.
- Validate file size, extension, MIME signature, and path traversal.
- Plugin capabilities are deny-by-default.
- External network access is disabled unless a connector is configured and granted.
- Audit important mutations with actor, project, resource, timestamp, action, and outcome.
- Integrity-check backups; encrypt backups when they contain sensitive data.

## Operations
- Back up before schema migrations; restore only after integrity checks.
- Never log secrets, tokens, passwords, private file contents, or sensitive payloads.
- Confirm destructive operations explicitly.
- Provide session lock and local account recovery policy.
- Treat imported project packages and plugins as untrusted.
- Maintain dependency inventory and review security advisories before releases.

## Open decisions
- Final at-rest encryption strategy and supported OS key stores.
- Multi-user local/LAN authentication model.
- Plugin sandbox implementation and signing trust roots.
- Backup encryption and recovery-key UX.
