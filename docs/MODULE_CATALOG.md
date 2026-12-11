# Built-in Module Catalog

All modules are first-party capabilities for generated applications. Each must be configurable, permission-aware, offline-capable, auditable, and integrated with shared data/workflow engines.

| Module | Core entities | Example events/actions |
|---|---|---|
| Complaint & service requests | Complaint, Category, Department, Assignment, SLA, Resolution | submitted, assigned, escalated, resolved, reopen |
| Notification engine | Notification, Template, Channel, DeliveryAttempt | enqueue, schedule, deliver, retry, mark read |
| Document & file manager | File, Folder, Version, Tag, AccessGrant | upload, version, approve, archive |
| Calendar & scheduling | Calendar, Event, Attendee, Resource, Recurrence | create, reschedule, remind, conflict |
| Inventory | Product, SKU, Warehouse, StockMovement, Supplier, PurchaseOrder | receive, issue, transfer, reorder |
| Customer & employee management | Customer, Employee, Team, Department, ContactMethod | create, assign, status changed |
| Tasks & projects | Project, Milestone, Task, Dependency, TimeEntry | created, assigned, due, completed, blocked |
| Billing & finance | Account, Invoice, InvoiceLine, Payment, Expense, LedgerEntry | issued, payment posted, overdue |
| Search & filtering | SearchIndex, SavedFilter, SearchHistory | index, reindex, query |
| Audit logs | AuditEvent, Actor, ResourceRef, IntegrityCheckpoint | record, export, verify |
| Localization & themes | Locale, Translation, Theme, ThemeToken, FormatProfile | locale/theme changed |
| Plugin & extension manager | Plugin, Manifest, CapabilityGrant, InstallRecord | install, enable, disable, update, revoke |
| Reports & analytics | ReportDefinition, Widget, MetricSnapshot, ExportJob | generate, schedule, export |

## Shared module contract
Each module provides a stable ID/version, declarative manifest/config schema, SQLite migrations, UI routes and empty/loading/error/offline states, validated commands, role/permission declarations, audit events, workflow triggers/actions, search rules, import/export validation, and automated tests.

## Cross-module examples
- Complaint resolution creates a task, schedules a technician, reserves inventory, stores evidence, sends a notification, and records costs.
- An overdue invoice schedules a reminder and audit event.
- A stock threshold creates a reorder task and notification.
- Employee leave updates scheduling availability and resource-conflict checks.

No cross-module action may bypass permissions or transaction/audit requirements.
