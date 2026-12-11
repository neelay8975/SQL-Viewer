import { useRef, useState } from 'react';

interface Props {
  onFile: (f: File) => void;
  onSample: () => void;
  busy: boolean;
  error: string | null;
}

export function DatabaseIcon({ size = 22 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <ellipse cx="12" cy="5.5" rx="7.5" ry="3" />
      <path d="M4.5 5.5v13c0 1.66 3.36 3 7.5 3s7.5-1.34 7.5-3v-13" />
      <path d="M4.5 12c0 1.66 3.36 3 7.5 3s7.5-1.34 7.5-3" />
    </svg>
  );
}

export default function UploadScreen({ onFile, onSample, busy, error }: Props) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [drag, setDrag] = useState(false);

  const pick = () => inputRef.current?.click();

  return (
    <div className="upload-wrap">
      <div className="brand">
        <span className="brand-mark"><DatabaseIcon /></span>
        <h1>SQLite Viewer</h1>
      </div>
      <p className="upload-lead">Open a SQLite database to inspect its tables, rows and relationships.</p>

      <div
        className={`dropzone ${drag ? 'dragging' : ''} ${busy ? 'busy' : ''}`}
        onClick={pick}
        onDragOver={(e) => { e.preventDefault(); setDrag(true); }}
        onDragLeave={() => setDrag(false)}
        onDrop={(e) => {
          e.preventDefault(); setDrag(false);
          const f = e.dataTransfer.files?.[0];
          if (f) onFile(f);
        }}
        role="button"
        tabIndex={0}
        onKeyDown={(e) => { if (e.key === 'Enter' || e.key === ' ') pick(); }}
      >
        <span className="dz-icon">
          <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <path d="M12 16V4" /><path d="m7 9 5-5 5 5" /><path d="M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3" />
          </svg>
        </span>
        <div className="dz-title">{busy ? 'Reading database…' : 'Drop a .db file here, or click to browse'}</div>
        <div className="dz-sub">.db · .sqlite · .sqlite3 — opened read-only, nothing is modified</div>
        <input
          ref={inputRef}
          type="file"
          accept=".db,.sqlite,.sqlite3,.db3"
          hidden
          onChange={(e) => {
            const f = e.target.files?.[0];
            if (f) onFile(f);
            e.target.value = '';
          }}
        />
      </div>

      {error && <div className="error-box">{error}</div>}

      <div className="upload-alt">
        <span>No file handy</span>
        <button className="btn" onClick={onSample} disabled={busy}>
          {busy ? 'Loading…' : 'Open sample database'}
        </button>
      </div>

      <p className="hint">
        The sample contains users, posts, tags, comments and a many-to-many join table,
        plus a view — useful for trying the data grid and the relationship diagram.
      </p>
    </div>
  );
}
