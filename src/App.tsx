import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type RuntimeStatus = {
  appVersion: string;
  platform: string;
  database: string;
  offlineMode: boolean;
  databasePath: string;
};

const modules = [
  ["📣", "Complaint & service requests", "Tickets, SLAs, assignments and resolution"],
  ["🔔", "Notification engine", "Local alerts, templates, schedules and delivery adapters"],
  ["📁", "Document & file manager", "Folders, metadata, versions, approvals and access grants"],
  ["🗓️", "Calendar & scheduling", "Events, recurring schedules, resources and conflict checks"],
  ["📦", "Inventory management", "Products, warehouses, stock movements and suppliers"],
  ["👥", "Customer & employee management", "Contacts, teams, departments, roles and service history"],
  ["☑️", "Task & project management", "Projects, milestones, tasks, dependencies and time entries"],
  ["💳", "Billing & finance", "Invoices, payments, expenses, ledgers and financial reports"],
  ["🔎", "Search & filtering", "Global local search, advanced filters and saved views"],
  ["🛡️", "Audit logs", "Traceable changes, security events and integrity checks"],
  ["🌐", "Localization & themes", "Languages, RTL layouts, date formats and appearance"],
  ["🧩", "Plugin & extension manager", "Local packages, capability grants and compatibility checks"],
  ["📊", "Reports & analytics", "Dashboards, metrics, exports and scheduled reports"],
] as const;

const navigation = [
  "Overview", "Applications", "Templates", "Page designer", "Form designer",
  "Data designer", "Workflow studio", "Module library", "Users & permissions",
  "Integrations", "Backups & restore", "Settings",
];

export default function App() {
  const [runtime, setRuntime] = useState<RuntimeStatus | null>(null);
  const [activeNav, setActiveNav] = useState("Overview");

  useEffect(() => {
    invoke<RuntimeStatus>("get_runtime_status").then(setRuntime).catch(() => setRuntime(null));
  }, []);

  const isNative = Boolean(runtime);

  return (
    <main className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <span className="brand-mark">N</span>
          <span><strong>NEXORA</strong><small>UNIVERSAL BUILDER</small></span>
        </div>
        <div className="workspace-switcher">
          <small>LOCAL WORKSPACE</small>
          <strong>My Applications <span>⌄</span></strong>
        </div>
        <p className="nav-label">WORKSPACE</p>
        <nav aria-label="Main navigation">
          {navigation.map((item, index) => (
            <button
              className={activeNav === item ? "nav-item active" : "nav-item"}
              key={item}
              onClick={() => setActiveNav(item)}
              type="button"
            >
              <span className="nav-glyph">{["◈", "▦", "▤", "◫", "▧", "▥", "⌘", "▣", "♙", "⇄", "◷", "⚙"][index]}</span>
              {item}
            </button>
          ))}
        </nav>
        <div className="sidebar-footer">
          <span className="status-dot" />
          <strong>{isNative ? "OFFLINE READY" : "LOCAL PREVIEW"}</strong>
          <small>{isNative ? runtime?.platform : "Browser preview"}</small>
        </div>
      </aside>

      <section className="main-area">
        <header className="topbar">
          <div className="search-box"><span>⌕</span><span>Search projects, modules, data…</span></div>
          <div className="topbar-meta">
            <span className="connection"><i />{isNative ? "Local database connected" : "Preview mode"}</span>
            <span className="locale">EN</span><span className="avatar">AR</span>
          </div>
        </header>

        <section className="welcome-row">
          <div>
            <p className="eyebrow">YOUR OFFLINE APPLICATION FACTORY</p>
            <h1>NEXORA Universal Builder</h1>
            <p className="subtitle">Build, customize and run management systems without writing code.</p>
          </div>
          <button className="primary-button" type="button" onClick={() => setActiveNav("Applications")}>＋ New application</button>
        </section>

        <section className="metrics-grid" aria-label="Platform overview">
          <article className="metric-card"><span>Built-in modules</span><strong>13</strong><small>Ready to configure</small></article>
          <article className="metric-card"><span>Custom applications</span><strong>∞</strong><small>Limited by local resources</small></article>
          <article className="metric-card"><span>Core runtime</span><strong>100%</strong><small>Designed for offline use</small></article>
          <article className="metric-card"><span>Mandatory cloud services</span><strong>0</strong><small>No hosted dependency</small></article>
        </section>

        <section className="content-grid">
          <div className="primary-column">
            <div className="section-heading">
              <div><h2>Start building</h2><p>Choose a starting point for your next application.</p></div>
              <button className="quiet-button" type="button" onClick={() => setActiveNav("Templates")}>Browse templates →</button>
            </div>
            <div className="template-grid">
              <button className="template-card" type="button" onClick={() => setActiveNav("Applications")}><span className="template-icon">◉</span><strong>Complaint management</strong><small>Tickets, departments, SLAs and escalation</small><em>Use template →</em></button>
              <button className="template-card" type="button" onClick={() => setActiveNav("Applications")}><span className="template-icon">▣</span><strong>CRM & customer hub</strong><small>Contacts, pipelines and service history</small><em>Use template →</em></button>
              <button className="template-card" type="button" onClick={() => setActiveNav("Applications")}><span className="template-icon">▤</span><strong>Inventory & operations</strong><small>Products, stock, suppliers and orders</small><em>Use template →</em></button>
            </div>

            <article className="workflow-card">
              <div className="section-heading compact"><div><h2>Visual workflow builder</h2><p>Connect triggers, conditions and actions without code.</p></div><span className="tag">AUTOMATION</span></div>
              <div className="workflow-nodes">
                {[["01", "Trigger", "New complaint"], ["02", "Condition", "Priority = High"], ["03", "Action", "Assign technician"], ["04", "Notify", "Send alert"]].map(([number, title, detail]) => (
                  <div className="workflow-node" key={number}><small>{number}</small><strong>{title}</strong><span>{detail}</span></div>
                ))}
              </div>
              <p className="workflow-note">Workflow editor foundation preview · execution engine is planned.</p>
            </article>
          </div>

          <aside className="secondary-column">
            <article className="panel modules-panel">
              <div className="panel-heading"><h2>Built-in platform modules</h2><span>13</span></div>
              <div className="module-list">
                {modules.map(([icon, name, description]) => (
                  <button className="module-row" key={name} type="button" onClick={() => setActiveNav("Module library")}>
                    <span className="module-icon">{icon}</span>
                    <span><strong>{name}</strong><small>{description}</small></span>
                    <span className="module-arrow">›</span>
                  </button>
                ))}
              </div>
            </article>
            <article className="panel activity-panel">
              <h2>Workspace status</h2>
              <div className="activity-row"><span className="status-dot" /><span><strong>{isNative ? "SQLite database initialized" : "Native runtime not attached"}</strong><small>{runtime?.databasePath ?? "Run through the Tauri desktop shell to connect local storage."}</small></span></div>
              <div className="activity-row"><span className="status-dot" /><span><strong>Offline-first mode</strong><small>{runtime?.offlineMode ? "Core runtime reports offline mode enabled." : "No network service is required by this preview."}</small></span></div>
              <div className="activity-row"><span className="status-dot" /><span><strong>Foundation build</strong><small>Visual designers and module engines are next in the roadmap.</small></span></div>
            </article>
          </aside>
        </section>

        <footer className="footer">
          <span>NEXORA Universal Builder · v{runtime?.appVersion ?? "0.1.0"}</span>
          <span>Windows + Linux · Offline-first</span>
        </footer>
      </section>
    </main>
  );
}
