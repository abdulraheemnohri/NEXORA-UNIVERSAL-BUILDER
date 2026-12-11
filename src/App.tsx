import { FormEvent, useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type RuntimeStatus = { appVersion: string; platform: string; database: string; offlineMode: boolean; databasePath: string };
type Project = { id: string; name: string; description: string; status: "active" | "archived"; createdAt: string; updatedAt: string };
type ProjectDocument = { id: string; projectId: string; documentType: string; name: string; contentJson: string; revision: number; createdAt: string; updatedAt: string };
type FormField = { id: string; label: string; fieldType: string; required: boolean };
type ModelField = { id: string; name: string; fieldType: string; required: boolean; unique: boolean };
type ModelEntity = { id: string; name: string; fields: ModelField[] };
type ModelRelationship = { id: string; fromEntityId: string; toEntityId: string; cardinality: "one-to-one" | "one-to-many" | "many-to-many" };
type SchemaMigration = { migrationHash: string; sourceRevision: number; sqlText: string; appliedAt: string };
type RuntimeRecord = Record<string, unknown>;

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
const navigation = ["Overview", "Applications", "Templates", "Page designer", "Form designer", "Data designer", "Data records", "Workflow studio", "Module library", "Users & permissions", "Integrations", "Backups & restore", "Settings"];

export default function App() {
  const [runtime, setRuntime] = useState<RuntimeStatus | null>(null);
  const [activeNav, setActiveNav] = useState("Overview");
  const [projects, setProjects] = useState<Project[]>([]);
  const [includeArchived, setIncludeArchived] = useState(false);
  const [showCreate, setShowCreate] = useState(false);
  const [projectName, setProjectName] = useState("");
  const [projectDescription, setProjectDescription] = useState("");
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");
  const [selectedProject, setSelectedProject] = useState<Project | null>(null);
  const [formDocs, setFormDocs] = useState<ProjectDocument[]>([]);
  const [formName, setFormName] = useState("Main Form");
  const [formTitle, setFormTitle] = useState("New form");
  const [formDescription, setFormDescription] = useState("");
  const [formFields, setFormFields] = useState<FormField[]>([]);
  const [formRevision, setFormRevision] = useState<number | null>(null);
  const [activeDocId, setActiveDocId] = useState<string | null>(null);
  const [modelDocs, setModelDocs] = useState<ProjectDocument[]>([]);
  const [modelName, setModelName] = useState("Main data model");
  const [modelEntities, setModelEntities] = useState<ModelEntity[]>([{ id: crypto.randomUUID(), name: "Complaint", fields: [{ id: crypto.randomUUID(), name: "reference_number", fieldType: "text", required: true, unique: true }, { id: crypto.randomUUID(), name: "description", fieldType: "text", required: true, unique: false }] }]);
  const [modelRevision, setModelRevision] = useState<number | null>(null);
  const [activeModelId, setActiveModelId] = useState<string | null>(null);
  const [modelRelationships, setModelRelationships] = useState<ModelRelationship[]>([]);
  const [migrationPreview, setMigrationPreview] = useState("");
  const [previewedModelJson, setPreviewedModelJson] = useState("");
  const [schemaMigrations, setSchemaMigrations] = useState<SchemaMigration[]>([]);
  const [recordEntityId, setRecordEntityId] = useState("");
  const [recordRows, setRecordRows] = useState<RuntimeRecord[]>([]);
  const [recordDraft, setRecordDraft] = useState<Record<string, string>>({});
  const [editingRecordId, setEditingRecordId] = useState<string | null>(null);

  const loadProjects = useCallback(async () => {
    try {
      const result = await invoke<Project[]>("list_projects", { includeArchived });
      setProjects(result);
      setError("");
    } catch (err) {
      setError(String(err));
    }
  }, [includeArchived]);

  useEffect(() => {
    invoke<RuntimeStatus>("get_runtime_status")
      .then((status) => { setRuntime(status); })
      .catch(() => setRuntime(null));
  }, []);

  useEffect(() => {
    if (runtime) void loadProjects();
  }, [runtime, loadProjects]);


  async function loadForms(project: Project) {
    const docs = await invoke<ProjectDocument[]>("list_project_documents", { projectId: project.id, documentType: "form" });
    setFormDocs(docs);
    const doc = docs.find((item) => item.name === formName) ?? docs[0];
    if (doc) {
      const data = JSON.parse(doc.contentJson) as { title?: string; description?: string; fields?: FormField[] };
      setFormName(doc.name); setFormTitle(data.title ?? doc.name); setFormDescription(data.description ?? "");
      setFormFields(data.fields ?? []); setFormRevision(doc.revision); setActiveDocId(doc.id);
    } else {
      setFormRevision(null); setActiveDocId(null); setFormTitle(project.name + " form");
      setFormDescription(""); setFormFields([{ id: crypto.randomUUID(), label: "Full name", fieldType: "text", required: true }]);
    }
  }
  async function saveForm() {
    if (!selectedProject) return;
    setBusy(true); setError(""); setNotice("");
    try {
      const saved = await invoke<ProjectDocument>("save_project_document", {
        projectId: selectedProject.id, documentType: "form", name: formName,
        contentJson: JSON.stringify({ version: 1, title: formTitle, description: formDescription, fields: formFields }),
        expectedRevision: formRevision,
      });
      setFormRevision(saved.revision); setActiveDocId(saved.id);
      await loadForms(selectedProject); setNotice("Form saved locally.");
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }
  function addField() {
    setFormFields((items) => [...items, { id: crypto.randomUUID(), label: "New field", fieldType: "text", required: false }]);
  }
  function openSavedForm(doc: ProjectDocument) {
    const data = JSON.parse(doc.contentJson) as { title?: string; description?: string; fields?: FormField[] };
    setFormName(doc.name); setFormTitle(data.title ?? doc.name); setFormDescription(data.description ?? "");
    setFormFields(data.fields ?? []); setFormRevision(doc.revision); setActiveDocId(doc.id);
  }

  async function loadModels(project: Project) {
    const docs = await invoke<ProjectDocument[]>("list_project_documents", { projectId: project.id, documentType: "data_model" });
    setModelDocs(docs);
    const history = await invoke<SchemaMigration[]>("list_schema_migrations", { projectId: project.id });
    setSchemaMigrations(history);
    const doc = docs.find((item) => item.name === modelName) ?? docs[0];
    if (doc) {
      const data = JSON.parse(doc.contentJson) as { entities?: ModelEntity[]; relationships?: ModelRelationship[] };
      setModelName(doc.name); setModelEntities(data.entities ?? []); setModelRelationships(data.relationships ?? []);
      setModelRevision(doc.revision); setActiveModelId(doc.id);
    } else {
      setModelRevision(null); setActiveModelId(null); setModelRelationships([]);
    }
  }
  async function saveModel() {
    if (!selectedProject) return;
    const identifier = /^[A-Za-z][A-Za-z0-9_]{0,63}$/;
    const entityNames = modelEntities.map((entity) => entity.name.trim().toLowerCase());
    if (modelEntities.some((entity) => !identifier.test(entity.name.trim())) || new Set(entityNames).size !== entityNames.length) {
      setError("Entity names must be unique identifiers (letters, numbers and underscores; start with a letter)."); return;
    }
    if (modelEntities.length === 0) { setError("Add at least one entity before saving the data model."); return; }
    for (const entity of modelEntities) {
      const names = entity.fields.map((field) => field.name.trim().toLowerCase());
      if (entity.fields.some((field) => !identifier.test(field.name.trim())) || new Set(names).size !== names.length) {
        setError("Field names in each entity must be unique identifiers."); return;
      }
    }
    const entityIds = new Set(modelEntities.map((entity) => entity.id));
    const relationshipKeys = modelRelationships.map((relation) => `${relation.fromEntityId}:${relation.toEntityId}`);
    if (modelRelationships.some((relation) => !entityIds.has(relation.fromEntityId) || !entityIds.has(relation.toEntityId) || !["one-to-one", "one-to-many", "many-to-many"].includes(relation.cardinality)) || new Set(relationshipKeys).size !== relationshipKeys.length) {
      setError("Relationships must reference existing entities and must not duplicate the same entity pair."); return;
    }
    setBusy(true); setError(""); setNotice("");
    try {
      const saved = await invoke<ProjectDocument>("save_project_document", {
        projectId: selectedProject.id, documentType: "data_model", name: modelName,
        contentJson: JSON.stringify({ version: 1, entities: modelEntities, relationships: modelRelationships }),
        expectedRevision: modelRevision,
      });
      setModelRevision(saved.revision); setActiveModelId(saved.id);
      await loadModels(selectedProject); setNotice("Data model saved locally.");
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }
  function openSavedModel(doc: ProjectDocument) {
    const data = JSON.parse(doc.contentJson) as { entities?: ModelEntity[]; relationships?: ModelRelationship[] };
    setModelName(doc.name); setModelEntities(data.entities ?? []); setModelRelationships(data.relationships ?? []);
    setModelRevision(doc.revision); setActiveModelId(doc.id);
  }
  function addEntity() {
    setModelEntities((items) => [...items, { id: crypto.randomUUID(), name: "NewEntity", fields: [{ id: crypto.randomUUID(), name: "id", fieldType: "text", required: true, unique: true }] }]);
  }
  function addModelField(entityId: string) {
    setModelEntities((items) => items.map((entity) => entity.id === entityId ? { ...entity, fields: [...entity.fields, { id: crypto.randomUUID(), name: "new_field", fieldType: "text", required: false, unique: false }] } : entity));
  }
  async function previewModelMigration() {
    setBusy(true); setError("");
    try {
      const sql = await invoke<string>("preview_data_model_migration", { contentJson: JSON.stringify({ version: 1, entities: modelEntities, relationships: modelRelationships }) });
      setMigrationPreview(sql);
      setPreviewedModelJson(JSON.stringify({ version: 1, entities: modelEntities, relationships: modelRelationships }));
    } catch (err) { setError(String(err)); setMigrationPreview(""); }
    finally { setBusy(false); }
  }

  async function applyModelMigration() {
    if (!selectedProject || modelRevision === null) {
      setError("Save the data model before applying its schema migration.");
      return;
    }
    if (!migrationPreview) {
      setError("Generate and review the SQL preview before applying.");
      return;
    }
    const currentModelJson = JSON.stringify({ version: 1, entities: modelEntities, relationships: modelRelationships });
    if (currentModelJson !== previewedModelJson) {
      setError("The data model changed after preview. Generate a fresh SQL preview before applying.");
      return;
    }
    const approved = window.confirm(
      "Apply this schema migration to the local database? This creates tables and relationships and cannot currently be automatically rolled back. Export a backup first."
    );
    if (!approved) return;
    setBusy(true); setError(""); setNotice("");
    try {
      const migrationHash = await invoke<string>("apply_data_model_migration", {
        projectId: selectedProject.id,
        contentJson: currentModelJson,
        sourceRevision: modelRevision,
      });
      const history = await invoke<SchemaMigration[]>("list_schema_migrations", { projectId: selectedProject.id });
      setSchemaMigrations(history);
      setNotice("Schema migration applied. ID: " + migrationHash.slice(0, 12));
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }

  function addModelRelationship() {
    if (modelEntities.length < 2) { setError("Add at least two entities before defining a relationship."); return; }
    setModelRelationships((items) => [...items, { id: crypto.randomUUID(), fromEntityId: modelEntities[0].id, toEntityId: modelEntities[1].id, cardinality: "one-to-many" }]);
    setError("");
  }


  async function openRecordExplorer(project: Project) {
    setSelectedProject(project);
    const docs = await invoke<ProjectDocument[]>("list_project_documents", { projectId: project.id, documentType: "data_model" });
    const doc = docs[0];
    if (!doc) { setModelEntities([]); setRecordEntityId(""); setRecordRows([]); setError("Create and save a data model first."); return; }
    const data = JSON.parse(doc.contentJson) as { entities?: ModelEntity[] };
    const entities = data.entities ?? [];
    setModelEntities(entities);
    if (entities.length === 0) { setRecordEntityId(""); setRecordRows([]); setError("The saved data model has no entities."); return; }
    setRecordEntityId(entities[0].id);
    setRecordDraft({});
    setEditingRecordId(null);
    await loadRuntimeRecords(project.id, entities[0].id);
  }

  async function loadRuntimeRecords(projectId: string, entityId: string) {
    setBusy(true); setError("");
    try {
      const rows = await invoke<RuntimeRecord[]>("list_runtime_records_command", { projectId, entityId, limit: 100, offset: 0 });
      setRecordRows(rows);
    } catch (err) { setRecordRows([]); setError(String(err)); }
    finally { setBusy(false); }
  }

  function resetRecordDraft() { setRecordDraft({}); setEditingRecordId(null); }

  async function saveRuntimeRecord() {
    if (!selectedProject || !recordEntityId) return;
    const entity = modelEntities.find((item) => item.id === recordEntityId);
    if (!entity) return;
    const values: Record<string, unknown> = {};
    try {
      for (const field of entity.fields) {
        const raw = recordDraft[field.name] ?? "";
        if (raw === "") { values[field.name] = null; continue; }
        if (field.fieldType === "integer") values[field.name] = Number.parseInt(raw, 10);
        else if (field.fieldType === "decimal") values[field.name] = Number(raw);
        else if (field.fieldType === "boolean") values[field.name] = raw === "true";
        else if (field.fieldType === "json") values[field.name] = JSON.parse(raw);
        else values[field.name] = raw;
      }
    } catch (err) { setError("Check the record values: " + String(err)); return; }
    setBusy(true); setError(""); setNotice("");
    try {
      if (editingRecordId) {
        await invoke("update_runtime_record_command", { projectId: selectedProject.id, entityId: recordEntityId, recordId: editingRecordId, values });
        setNotice("Record updated.");
      } else {
        await invoke<string>("create_runtime_record_command", { projectId: selectedProject.id, entityId: recordEntityId, values });
        setNotice("Record created.");
      }
      resetRecordDraft();
      await loadRuntimeRecords(selectedProject.id, recordEntityId);
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }

  function editRuntimeRecord(record: RuntimeRecord) {
    const entity = modelEntities.find((item) => item.id === recordEntityId);
    if (!entity) return;
    const draft: Record<string, string> = {};
    for (const field of entity.fields) {
      const value = record[field.name];
      draft[field.name] = value === null || value === undefined ? "" :
        field.fieldType === "json" ? JSON.stringify(value) :
        field.fieldType === "boolean" ? (value ? "true" : "false") : String(value);
    }
    setRecordDraft(draft);
    setEditingRecordId(String(record.id));
  }

  async function removeRuntimeRecord(record: RuntimeRecord) {
    if (!selectedProject || !recordEntityId || !window.confirm("Permanently delete this record?")) return;
    setBusy(true); setError("");
    try {
      await invoke("delete_runtime_record_command", { projectId: selectedProject.id, entityId: recordEntityId, recordId: String(record.id) });
      setNotice("Record deleted.");
      await loadRuntimeRecords(selectedProject.id, recordEntityId);
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }

  async function createProject(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true); setError(""); setNotice("");
    try {
      await invoke<Project>("create_project", { name: projectName, description: projectDescription });
      setProjectName(""); setProjectDescription(""); setShowCreate(false);
      await loadProjects(); setNotice("Application created and saved locally.");
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }

  async function duplicateProject(project: Project) {
    setBusy(true); setError(""); setNotice("");
    try {
      await invoke<Project>("duplicate_project", { projectId: project.id });
      await loadProjects(); setNotice("Application duplicated.");
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }

  async function archiveProject(project: Project) {
    if (!window.confirm(`Archive "${project.name}"? It will remain available in the archived view.`)) return;
    setBusy(true); setError(""); setNotice("");
    try {
      await invoke("archive_project", { projectId: project.id });
      await loadProjects(); setNotice("Application archived.");
    } catch (err) { setError(String(err)); }
    finally { setBusy(false); }
  }

  const isNative = Boolean(runtime);
  return (
    <main className="app-shell">
      <aside className="sidebar">
        <div className="brand"><span className="brand-mark">N</span><span><strong>NEXORA</strong><small>UNIVERSAL BUILDER</small></span></div>
        <div className="workspace-switcher"><small>LOCAL WORKSPACE</small><strong>My Applications <span>⌄</span></strong></div>
        <p className="nav-label">WORKSPACE</p>
        <nav aria-label="Main navigation">
          {navigation.map((item, index) => <button className={activeNav === item ? "nav-item active" : "nav-item"} key={item} onClick={() => { setActiveNav(item); if (item === "Data designer" && selectedProject) void loadModels(selectedProject).catch((err) => setError(String(err))); if (item === "Data records" && selectedProject) void openRecordExplorer(selectedProject).catch((err) => setError(String(err))); }} type="button"><span className="nav-glyph">{["◈", "▦", "▤", "◫", "▧", "▥", "▤", "⌘", "▣", "♙", "⇄", "◷", "⚙"][index]}</span>{item}</button>)}
        </nav>
        <div className="sidebar-footer"><span className="status-dot" /><strong>{isNative ? "OFFLINE READY" : "LOCAL PREVIEW"}</strong><small>{runtime?.platform ?? "Browser preview"}</small></div>
      </aside>
      <section className="main-area">
        <header className="topbar"><div className="search-box"><span>⌕</span><span>Search projects, modules, data…</span></div><div className="topbar-meta"><span className="connection"><i />{isNative ? "Local database connected" : "Preview mode"}</span><span className="locale">EN</span><span className="avatar">AR</span></div></header>
        {activeNav === "Applications" ? (
          <section className="applications-view">
            <div className="welcome-row"><div><p className="eyebrow">WORKSPACE / APPLICATIONS</p><h1>Your applications</h1><p className="subtitle">Create and manage local no-code applications. Your projects stay on this device.</p></div><button className="primary-button" type="button" onClick={() => setShowCreate(true)} disabled={!isNative}>＋ New application</button></div>
            {!isNative && <div className="notice warning">Project persistence is available inside the Tauri desktop app. Browser preview cannot access the local SQLite database.</div>}
            {notice && <div className="notice success" role="status">{notice}</div>}
            {error && <div className="notice error" role="alert">{error}</div>}
            <div className="applications-toolbar"><div><strong>{projects.length}</strong> {includeArchived ? "applications shown (including archived)" : "active applications"}</div><label className="archive-toggle"><input type="checkbox" checked={includeArchived} onChange={(e) => setIncludeArchived(e.target.checked)} /> Show archived</label></div>
            {projects.length ? <div className="project-grid">{projects.map((project) => <article className="project-card" key={project.id}><div className="project-card-top"><span className="project-icon">▦</span><span className={project.status === "active" ? "project-status" : "project-status archived"}>{project.status}</span></div><h2>{project.name}</h2><p>{project.description || "No description provided."}</p><small>Updated {new Date(project.updatedAt).toLocaleString()}</small><div className="project-actions"><button type="button" disabled={busy || project.status !== "active"} onClick={() => { setSelectedProject(project); setActiveNav("Form designer"); void loadForms(project).catch((err) => setError(String(err))); }}>Open</button><button type="button" disabled={busy || project.status !== "active"} onClick={() => void duplicateProject(project)}>Duplicate</button><button type="button" className="danger-action" disabled={busy || project.status !== "active"} onClick={() => void archiveProject(project)}>Archive</button></div></article>)}</div> : <div className="empty-state"><span>▦</span><h2>No applications yet</h2><p>Create your first application to start designing forms, data and workflows.</p><button className="primary-button" type="button" onClick={() => setShowCreate(true)} disabled={!isNative}>Create first application</button></div>}
            {showCreate && <div className="modal-backdrop" role="presentation"><section className="create-modal" role="dialog" aria-modal="true" aria-labelledby="create-title"><div className="modal-heading"><div><p className="eyebrow">NEW WORKSPACE PROJECT</p><h2 id="create-title">Create application</h2></div><button className="modal-close" type="button" onClick={() => setShowCreate(false)} aria-label="Close">×</button></div><form onSubmit={createProject}><label>Application name<input autoFocus maxLength={80} required value={projectName} onChange={(e) => setProjectName(e.target.value)} placeholder="e.g. Water complaint management" /></label><label>Description <span>(optional)</span><textarea maxLength={500} rows={3} value={projectDescription} onChange={(e) => setProjectDescription(e.target.value)} placeholder="What will this application manage?" /></label><div className="modal-actions"><button type="button" className="secondary-button" onClick={() => setShowCreate(false)}>Cancel</button><button className="primary-button" type="submit" disabled={busy || !projectName.trim()}>{busy ? "Creating…" : "Create application"}</button></div></form></section></div>}
          </section>
        ) : activeNav === "Form designer" ? (
          <section className="applications-view">
            <div className="welcome-row"><div><p className="eyebrow">DESIGN / FORMS</p><h1>Form designer</h1><p className="subtitle">{selectedProject ? selectedProject.name : "Choose an application first."}</p></div><button className="primary-button" onClick={() => void saveForm()} disabled={!isNative || !selectedProject || busy}>Save form</button></div>
            {!isNative && <div className="notice warning">Form storage requires the Tauri desktop app. Browser preview is read-only.</div>}
            {!selectedProject ? <div className="empty-state"><h2>No application selected</h2><button className="primary-button" onClick={() => setActiveNav("Applications")}>Go to applications</button></div> : <div className="panel form-editor">
              <label className="editor-label">Document name<input value={formName} onChange={(e) => setFormName(e.target.value)} maxLength={120} disabled={formRevision !== null}/></label>
              <label className="editor-label">Form title<input value={formTitle} onChange={(e) => setFormTitle(e.target.value)}/></label>
              <label className="editor-label">Description<textarea value={formDescription} onChange={(e) => setFormDescription(e.target.value)} rows={2}/></label>
              <div className="panel-heading"><h2>Form fields</h2><button className="secondary-button" onClick={addField}>＋ Add field</button></div>
              {formFields.map((field, index) => <div className="field-row" key={field.id}><input aria-label={"Field "+(index+1)+" label"} value={field.label} onChange={(e) => setFormFields((items) => items.map((f) => f.id === field.id ? {...f,label:e.target.value} : f))}/><select aria-label={"Field "+(index+1)+" type"} value={field.fieldType} onChange={(e) => setFormFields((items) => items.map((f) => f.id === field.id ? {...f,fieldType:e.target.value} : f))}><option value="text">Text</option><option value="email">Email</option><option value="number">Number</option><option value="date">Date</option><option value="textarea">Long text</option><option value="select">Select</option></select><label><input type="checkbox" checked={field.required} onChange={(e) => setFormFields((items) => items.map((f) => f.id === field.id ? {...f,required:e.target.checked} : f))}/> Required</label><button aria-label={"Remove field "+(index+1)} onClick={() => setFormFields((items) => items.filter((f) => f.id !== field.id))}>×</button></div>)}
              <div className="form-preview"><h2>{formTitle}</h2><p>{formDescription}</p>{formFields.map((field) => <label key={field.id}>{field.label}{field.required ? " *" : ""}<input disabled placeholder={field.fieldType+" preview"}/></label>)}</div>
              <h2>Saved forms</h2>{formDocs.map((doc) => <button className={activeDocId === doc.id ? "document-choice selected" : "document-choice"} key={doc.id} onClick={() => openSavedForm(doc)}>{doc.name} · revision {doc.revision}</button>)}
            </div>}
          </section>
        ) : activeNav === "Data records" ? (
          <section className="applications-view">
            <div className="welcome-row"><div><p className="eyebrow">RUNTIME / DATA</p><h1>Data records</h1><p className="subtitle">{selectedProject ? selectedProject.name : "Open an application first."}</p></div></div>
            {!isNative && <div className="notice warning">Record operations require the native Tauri runtime and local SQLite database.</div>}
            {notice && <div className="notice success" role="status">{notice}</div>}
            {error && <div className="notice error" role="alert">{error}</div>}
            {!selectedProject ? <div className="empty-state"><h2>No application selected</h2><button className="primary-button" onClick={() => setActiveNav("Applications")}>Go to applications</button></div> : <div className="panel record-explorer">
              <div className="record-toolbar"><label className="editor-label">Entity<select aria-label="Record entity" value={recordEntityId} onChange={(event) => { const id = event.target.value; setRecordEntityId(id); resetRecordDraft(); void loadRuntimeRecords(selectedProject.id, id); }}>{modelEntities.map((entity) => <option key={entity.id} value={entity.id}>{entity.name}</option>)}</select></label><button className="primary-button" onClick={resetRecordDraft} disabled={!recordEntityId || busy}>＋ New record</button></div>
              {recordEntityId && <div className="record-form"><div className="panel-heading"><h2>{editingRecordId ? "Edit record" : "Create record"}</h2><span>{modelEntities.find((item) => item.id === recordEntityId)?.name}</span></div>
                {(modelEntities.find((item) => item.id === recordEntityId)?.fields ?? []).map((field) => <label className="editor-label" key={field.id}>{field.name}{field.required ? " *" : ""}{field.fieldType === "boolean" ? <select aria-label={field.name} value={recordDraft[field.name] ?? ""} onChange={(event) => setRecordDraft((draft) => ({...draft,[field.name]:event.target.value}))}><option value="">Not set</option><option value="true">True</option><option value="false">False</option></select> : <input aria-label={field.name} type={field.fieldType === "integer" || field.fieldType === "decimal" ? "number" : field.fieldType === "date" ? "date" : "text"} step={field.fieldType === "decimal" ? "any" : undefined} value={recordDraft[field.name] ?? ""} onChange={(event) => setRecordDraft((draft) => ({...draft,[field.name]:event.target.value}))} placeholder={field.fieldType === "json" ? "Enter valid JSON" : field.fieldType}/>}</label>)}
                <div className="model-actions"><button className="secondary-button" onClick={resetRecordDraft}>Cancel</button><button className="primary-button" onClick={() => void saveRuntimeRecord()} disabled={busy}>{editingRecordId ? "Update record" : "Create record"}</button></div>
              </div>}
              <div className="panel-heading"><h2>Records</h2><span>{recordRows.length} loaded · max 100</span></div>
              {recordRows.length === 0 ? <p className="workflow-note">No records found. Create the first record above after applying the data model migration.</p> : <div className="record-list">{recordRows.map((record) => <article className="record-row" key={String(record.id)}><div><strong>{String(record.id).slice(0, 12)}</strong><small>{(modelEntities.find((item) => item.id === recordEntityId)?.fields ?? []).map((field) => field.name + ": " + String(record[field.name] ?? "—")).join(" · ")}</small></div><div className="record-actions"><button className="quiet-button" onClick={() => editRuntimeRecord(record)}>Edit</button><button className="danger-action" onClick={() => void removeRuntimeRecord(record)} disabled={busy}>Delete</button></div></article>)}</div>}
            </div>}
          </section>
        ) : activeNav === "Data designer" ? (
          <section className="applications-view">
            <div className="welcome-row"><div><p className="eyebrow">DESIGN / DATA MODELS</p><h1>Data designer</h1><p className="subtitle">{selectedProject ? selectedProject.name : "Choose an application first."}</p></div><div className="model-actions"><button className="secondary-button" onClick={() => void previewModelMigration()} disabled={!isNative || !selectedProject || busy}>Preview SQL migration</button><button className="primary-button" onClick={() => void saveModel()} disabled={!isNative || !selectedProject || busy}>Save data model</button></div></div>
            {!isNative && <div className="notice warning">Data model storage requires the Tauri desktop app. Browser preview is read-only.</div>}
            {notice && <div className="notice success" role="status">{notice}</div>}
            {error && <div className="notice error" role="alert">{error}</div>}
            {!selectedProject ? <div className="empty-state"><h2>No application selected</h2><button className="primary-button" onClick={() => setActiveNav("Applications")}>Go to applications</button></div> : <div className="panel model-editor">
              <label className="editor-label">Model document name<input value={modelName} onChange={(e) => setModelName(e.target.value)} maxLength={120} disabled={modelRevision !== null}/></label>
              <div className="panel-heading"><h2>Entities & fields</h2><button className="secondary-button" onClick={addEntity}>＋ Add entity</button></div>
              {modelEntities.map((entity) => <section className="entity-card" key={entity.id}>
                <div className="entity-heading"><label className="editor-label">Entity name<input aria-label="Entity name" value={entity.name} onChange={(e) => setModelEntities((items) => items.map((item) => item.id === entity.id ? {...item,name:e.target.value} : item))}/></label><button className="danger-action" onClick={() => { setModelEntities((items) => items.filter((item) => item.id !== entity.id)); setModelRelationships((items) => items.filter((relation) => relation.fromEntityId !== entity.id && relation.toEntityId !== entity.id)); }}>Remove entity</button></div>
                {entity.fields.map((field) => <div className="model-field-row" key={field.id}>
                  <input aria-label="Field name" value={field.name} onChange={(e) => setModelEntities((items) => items.map((item) => item.id === entity.id ? {...item,fields:item.fields.map((f) => f.id === field.id ? {...f,name:e.target.value} : f)} : item))}/>
                  <select aria-label="Field data type" value={field.fieldType} onChange={(e) => setModelEntities((items) => items.map((item) => item.id === entity.id ? {...item,fields:item.fields.map((f) => f.id === field.id ? {...f,fieldType:e.target.value} : f)} : item))}><option value="text">Text</option><option value="integer">Integer</option><option value="decimal">Decimal</option><option value="boolean">Boolean</option><option value="date">Date</option><option value="datetime">Date & time</option><option value="json">JSON</option></select>
                  <label><input type="checkbox" checked={field.required} onChange={(e) => setModelEntities((items) => items.map((item) => item.id === entity.id ? {...item,fields:item.fields.map((f) => f.id === field.id ? {...f,required:e.target.checked} : f)} : item))}/> Required</label>
                  <label><input type="checkbox" checked={field.unique} onChange={(e) => setModelEntities((items) => items.map((item) => item.id === entity.id ? {...item,fields:item.fields.map((f) => f.id === field.id ? {...f,unique:e.target.checked} : f)} : item))}/> Unique</label>
                  <button aria-label="Remove model field" onClick={() => setModelEntities((items) => items.map((item) => item.id === entity.id ? {...item,fields:item.fields.filter((f) => f.id !== field.id)} : item))}>×</button>
                </div>)}
                <button className="secondary-button" onClick={() => addModelField(entity.id)}>＋ Add field</button>
              </section>)}
              <section className="relationship-section"><div className="panel-heading"><div><h2>Relationships</h2><p>Connect entities and define their cardinality.</p></div><button className="secondary-button" onClick={addModelRelationship} disabled={modelEntities.length < 2}>＋ Add relationship</button></div>{modelRelationships.length === 0 && <p className="workflow-note">No relationships defined yet.</p>}{modelRelationships.map((relation) => <div className="relationship-row" key={relation.id}><select aria-label="Relationship source entity" value={relation.fromEntityId} onChange={(e) => setModelRelationships((items) => items.map((item) => item.id === relation.id ? {...item,fromEntityId:e.target.value} : item))}>{modelEntities.map((entity) => <option key={entity.id} value={entity.id}>{entity.name}</option>)}</select><span>→</span><select aria-label="Relationship target entity" value={relation.toEntityId} onChange={(e) => setModelRelationships((items) => items.map((item) => item.id === relation.id ? {...item,toEntityId:e.target.value} : item))}>{modelEntities.map((entity) => <option key={entity.id} value={entity.id}>{entity.name}</option>)}</select><select aria-label="Relationship cardinality" value={relation.cardinality} onChange={(e) => setModelRelationships((items) => items.map((item) => item.id === relation.id ? {...item,cardinality:e.target.value as ModelRelationship["cardinality"]} : item))}><option value="one-to-one">One to one</option><option value="one-to-many">One to many</option><option value="many-to-many">Many to many</option></select><button aria-label="Remove relationship" onClick={() => setModelRelationships((items) => items.filter((item) => item.id !== relation.id))}>×</button></div>)}</section><p className="workflow-note">Definitions are stored as versioned JSON documents. SQL preview is read-only; no tables are created or modified.</p>{migrationPreview && <section className="migration-preview"><div className="panel-heading"><h2>Generated SQL preview</h2><div className="model-actions"><button className="quiet-button" onClick={() => setMigrationPreview("")}>Clear</button><button className="primary-button" onClick={() => void applyModelMigration()} disabled={!isNative || busy || modelRevision === null}>Review & apply migration</button></div></div><p className="workflow-note">Applying changes requires a saved model and explicit confirmation. Automatic rollback is not yet available; create a backup first.</p><pre>{migrationPreview}</pre></section>}
              <section className="migration-history"><div className="panel-heading"><h2>Migration history</h2><span>{schemaMigrations.length} applied</span></div>{schemaMigrations.length === 0 ? <p className="workflow-note">No schema migrations have been applied to this application.</p> : schemaMigrations.map((migration) => <article className="migration-history-row" key={migration.migrationHash}><div><strong>{migration.migrationHash.slice(0, 16)}</strong><small>Model revision {migration.sourceRevision} · {new Date(migration.appliedAt).toLocaleString()}</small></div><span className="project-status">Applied</span></article>)}</section>
              <h2>Saved data models</h2>{modelDocs.map((doc) => <button className={activeModelId === doc.id ? "document-choice selected" : "document-choice"} key={doc.id} onClick={() => openSavedModel(doc)}>{doc.name} · revision {doc.revision}</button>)}
            </div>}
          </section>
        ) : (
          <>
            <section className="welcome-row"><div><p className="eyebrow">YOUR OFFLINE APPLICATION FACTORY</p><h1>NEXORA Universal Builder</h1><p className="subtitle">Build, customize and run management systems without writing code.</p></div><button className="primary-button" type="button" onClick={() => setActiveNav("Applications")}>＋ New application</button></section>
            <section className="metrics-grid" aria-label="Platform overview"><article className="metric-card"><span>Built-in modules</span><strong>13</strong><small>Ready to configure</small></article><article className="metric-card"><span>Custom applications</span><strong>∞</strong><small>Limited by local resources</small></article><article className="metric-card"><span>Core runtime</span><strong>100%</strong><small>Designed for offline use</small></article><article className="metric-card"><span>Mandatory cloud services</span><strong>0</strong><small>No hosted dependency</small></article></section>
            <section className="content-grid"><div className="primary-column"><div className="section-heading"><div><h2>Start building</h2><p>Choose a starting point for your next application.</p></div><button className="quiet-button" type="button" onClick={() => setActiveNav("Templates")}>Browse templates →</button></div><div className="template-grid"><button className="template-card" type="button" onClick={() => setActiveNav("Applications")}><span className="template-icon">◉</span><strong>Complaint management</strong><small>Tickets, departments, SLAs and escalation</small><em>Use template →</em></button><button className="template-card" type="button" onClick={() => setActiveNav("Applications")}><span className="template-icon">▣</span><strong>CRM & customer hub</strong><small>Contacts, pipelines and service history</small><em>Use template →</em></button><button className="template-card" type="button" onClick={() => setActiveNav("Applications")}><span className="template-icon">▤</span><strong>Inventory & operations</strong><small>Products, stock, suppliers and orders</small><em>Use template →</em></button></div><article className="workflow-card"><div className="section-heading compact"><div><h2>Visual workflow builder</h2><p>Connect triggers, conditions and actions without code.</p></div><span className="tag">AUTOMATION</span></div><div className="workflow-nodes">{[["01", "Trigger", "New complaint"], ["02", "Condition", "Priority = High"], ["03", "Action", "Assign technician"], ["04", "Notify", "Send alert"]].map(([number, title, detail]) => <div className="workflow-node" key={number}><small>{number}</small><strong>{title}</strong><span>{detail}</span></div>)}</div><p className="workflow-note">Workflow editor foundation preview · execution engine is planned.</p></article></div>
            <aside className="secondary-column"><article className="panel modules-panel"><div className="panel-heading"><h2>Built-in platform modules</h2><span>13</span></div><div className="module-list">{modules.map(([icon, name, description]) => <button className="module-row" key={name} type="button" onClick={() => setActiveNav("Module library")}><span className="module-icon">{icon}</span><span><strong>{name}</strong><small>{description}</small></span><span className="module-arrow">›</span></button>)}</div></article><article className="panel activity-panel"><h2>Workspace status</h2><div className="activity-row"><span className="status-dot" /><span><strong>{isNative ? "SQLite database initialized" : "Native runtime not attached"}</strong><small>{runtime?.databasePath ?? "Run through the Tauri desktop shell to connect local storage."}</small></span></div><div className="activity-row"><span className="status-dot" /><span><strong>Offline-first mode</strong><small>{runtime?.offlineMode ? "Core runtime reports offline mode enabled." : "No network service is required by this preview."}</small></span></div><div className="activity-row"><span className="status-dot" /><span><strong>Foundation build</strong><small>Visual designers and module engines are next in the roadmap.</small></span></div></article></aside></section>
          </>
        )}
        <footer className="footer"><span>NEXORA Universal Builder · v{runtime?.appVersion ?? "0.1.0"}</span><span>Windows + Linux · Offline-first</span></footer>
      </section>
    </main>
  );
}
