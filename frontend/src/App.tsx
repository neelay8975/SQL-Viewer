import { useCallback, useMemo, useState } from 'react';
import UploadScreen, { DatabaseIcon } from './components/UploadScreen';
import Sidebar from './components/Sidebar';
import DataGrid from './components/DataGrid';
import StructureView from './components/StructureView';
import DiagramView from './components/DiagramView';
import { deleteSession, loadSample, uploadFile, formatBytes } from './api';
import type { UploadResponse } from './types';

type Tab = 'data' | 'structure' | 'diagram';

export default function App() {
  const [session, setSession] = useState<UploadResponse | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [tab, setTab] = useState<Tab>('data');

  const applySession = useCallback((s: UploadResponse) => {
    setSession(s);
    setSelected(s.schema.tables[0]?.name ?? null);
    setTab('data');
    setError(null);
  }, []);

  const onFile = useCallback(async (f: File) => {
    setBusy(true); setError(null);
    try {
      applySession(await uploadFile(f));
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Upload failed');
    } finally { setBusy(false); }
  }, [applySession]);

  const onSample = useCallback(async () => {
    setBusy(true); setError(null);
    try {
      applySession(await loadSample());
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Failed to load sample');
    } finally { setBusy(false); }
  }, [applySession]);

  const onClose = useCallback(async () => {
    if (session) { try { await deleteSession(session.sessionId); } catch { /* ignore */ } }
    setSession(null); setSelected(null); setError(null);
  }, [session]);

  const openTable = useCallback((name: string) => {
    setSelected(name);
    setTab('data');
  }, []);

  const selectedTable = useMemo(
    () => session?.schema.tables.find((t) => t.name === selected) ?? null,
    [session, selected],
  );

  if (!session) {
    return <UploadScreen onFile={onFile} onSample={onSample} busy={busy} error={error} />;
  }

  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-left">
          <span className="brand-mark small"><DatabaseIcon size={16} /></span>
          <span className="topbar-title">SQLite Viewer</span>
          <span className="topbar-sep">/</span>
          <span className="topbar-file" title={session.filename}>{session.filename}</span>
          <span className="topbar-meta">
            {formatBytes(session.sizeBytes)} · {session.tableCount} objects · {session.schema.relationships.length} relationships
          </span>
        </div>
        <div className="topbar-right">
          <button className="btn-quiet" onClick={onClose}>Close</button>
        </div>
      </header>

      <div className="app-body">
        <Sidebar tables={session.schema.tables} selected={selected} onSelect={setSelected} />

        <main className="content">
          <div className="content-head">
            <div>
              <h2>{selectedTable ? selectedTable.name : 'No table selected'}</h2>
              {selectedTable && (
                <div className="content-sub">
                  {selectedTable.type === 'view' ? 'View' : 'Table'} · {selectedTable.columns.length} columns
                  {selectedTable.row_count != null && <> · {selectedTable.row_count.toLocaleString()} rows</>}
                  {selectedTable.primary_key.length > 0 && <> · primary key {selectedTable.primary_key.join(', ')}</>}
                </div>
              )}
            </div>
            <nav className="tabs">
              <button className={tab === 'data' ? 'tab active' : 'tab'} onClick={() => setTab('data')}>Data</button>
              <button className={tab === 'structure' ? 'tab active' : 'tab'} onClick={() => setTab('structure')}>Structure</button>
              <button className={tab === 'diagram' ? 'tab active' : 'tab'} onClick={() => setTab('diagram')}>Diagram</button>
            </nav>
          </div>

          {tab === 'diagram' && (
            <DiagramView schema={session.schema} selectedTable={selected} onOpenTable={openTable} />
          )}

          {tab === 'data' && selectedTable && (
            <DataGrid key={selectedTable.name} sessionId={session.sessionId} table={selectedTable.name} />
          )}
          {tab === 'structure' && selectedTable && (
            <StructureView table={selectedTable} />
          )}
          {tab !== 'diagram' && !selectedTable && (
            <div className="empty-note">Select a table in the sidebar, or open the Diagram tab.</div>
          )}
        </main>
      </div>
    </div>
  );
}
