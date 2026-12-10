# Plugin and Extension Contract (Draft)

## Manifest
A plugin manifest will define:
- `id`: reverse-domain identifier.
- `name`, `description`, `version`, and `publisher`.
- `apiVersion` and supported NEXORA version range.
- `entrypoint` and artifact hashes.
- `capabilities`: requested host APIs.
- `permissions`: scoped data, filesystem, and optional network access.
- `dependencies`: plugin IDs and compatible version ranges.
- `contributions`: pages, commands, workflow nodes, data types, import/export adapters, and settings.

## Lifecycle
1. Import package into quarantine.
2. Validate archive paths, manifest schema, size limits, signatures, hashes, and dependencies.
3. Display requested permissions.
4. User explicitly grants capabilities.
5. Install into a versioned local plugin directory.
6. Enable in an isolated runtime.
7. Record lifecycle events in audit logs.
8. Disable/revoke/uninstall without deleting plugin-owned user data unless separately confirmed.

## Safety requirements
- Deny permissions by default.
- No arbitrary shell execution or unrestricted host filesystem access.
- No implicit network access.
- Resource limits and execution timeouts.
- Plugin crashes must not crash the host.
- Updates must be reversible.
- Check plugin API compatibility before activation.

This contract is a design baseline, not a completed sandbox implementation.
