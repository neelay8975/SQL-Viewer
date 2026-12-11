import { useMemo, useState } from 'react';
import type { TableInfo } from '../types';

interface Props {
  tables: TableInfo[];
  selected: string | null;
  onSelect: (name: string) => void;
}

export default function Sidebar({ tables, selected, onSelect }: Props) {
  const [filter, setFilter] = useState('');
  const shown = useMemo(
    () => tables.filter((t) => t.name.toLowerCase().includes(filter.toLowerCase())),
    [tables, filter],
  );
  const totalRows = tables.reduce((a, t) => a + (t.row_count ?? 0), 0);

  return (
    <aside className="sidebar">
      <div className="sidebar-head">
        <input
          className="sidebar-search"
          placeholder="Filter tables…"
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
        <div className="sidebar-meta">{tables.length} objects · {totalRows.toLocaleString()} rows</div>
      </div>
      <nav className="table-list">
        {shown.map((t) => (
          <button
            key={t.name}
            className={`table-item ${selected === t.name ? 'active' : ''}`}
            onClick={() => onSelect(t.name)}
            title={t.name}
          >
            <span className="table-item-icon" title={t.type}>{t.type === 'view' ? 'V' : 'T'}</span>
            <span className="table-item-name">{t.name}</span>
            <span className="table-item-count">{t.row_count != null ? t.row_count.toLocaleString() : ''}</span>
          </button>
        ))}
        {shown.length === 0 && <div className="empty-note">No tables match.</div>}
      </nav>
    </aside>
  );
}
