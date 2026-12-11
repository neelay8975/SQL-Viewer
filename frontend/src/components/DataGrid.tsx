import { useCallback, useEffect, useRef, useState } from 'react';
import { fetchRows } from '../api';
import { isBlob, type RowsResponse } from '../types';

interface Props {
  sessionId: string;
  table: string;
}

function Cell({ value }: { value: unknown }) {
  if (value === null || value === undefined) return <span className="null-val">NULL</span>;
  if (isBlob(value)) return <span className="blob-val">blob · {value.size} B</span>;
  if (typeof value === 'boolean') return <span>{String(value)}</span>;
  return <>{String(value)}</>;
}

export default function DataGrid({ sessionId, table }: Props) {
  const [data, setData] = useState<RowsResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(50);
  const [sort, setSort] = useState<string | undefined>(undefined);
  const [dir, setDir] = useState<'asc' | 'desc'>('asc');
  const [searchInput, setSearchInput] = useState('');
  const [search, setSearch] = useState('');
  const [selectedIndex, setSelectedIndex] = useState<number | null>(null);
  const reqId = useRef(0);

  useEffect(() => {
    setPage(1); setSort(undefined); setDir('asc');
    setSearchInput(''); setSearch(''); setSelectedIndex(null);
  }, [table]);

  useEffect(() => {
    const t = setTimeout(() => { setSearch(searchInput.trim()); setPage(1); }, 350);
    return () => clearTimeout(t);
  }, [searchInput]);

  const load = useCallback(async () => {
    const my = ++reqId.current;
    setLoading(true);
    try {
      const res = await fetchRows(sessionId, table, { page, pageSize, sort, dir, search: search || undefined });
      if (reqId.current !== my) return;
      setData(res);
      setError(null);
    } catch (e) {
      if (reqId.current !== my) return;
      setError(e instanceof Error ? e.message : 'Failed to load rows');
      setData(null);
    } finally {
      if (reqId.current === my) setLoading(false);
    }
  }, [sessionId, table, page, pageSize, sort, dir, search]);

  useEffect(() => { void load(); }, [load]);

  const onSort = (col: string) => {
    if (sort === col) setDir((d) => (d === 'asc' ? 'desc' : 'asc'));
    else { setSort(col); setDir('asc'); }
    setPage(1);
  };

  if (error) return <div className="error-box">{error}</div>;

  const offset = ((data?.page ?? page) - 1) * (data?.page_size ?? pageSize);
  const selectedRow = selectedIndex != null ? data?.rows[selectedIndex] : null;

  return (
    <div className="data-wrap">
      <div className="data-toolbar">
        <input
          className="search-input"
          placeholder="Search all columns…"
          value={searchInput}
          onChange={(e) => setSearchInput(e.target.value)}
        />
        <label className="pagesize-label">
          Rows
          <select value={pageSize} onChange={(e) => { setPageSize(Number(e.target.value)); setPage(1); }}>
            {[25, 50, 100, 200].map((n) => <option key={n} value={n}>{n}</option>)}
          </select>
        </label>
        <span className="toolbar-meta">
          {loading ? 'Loading…' : data ? `${data.total.toLocaleString()} rows` : ''}
        </span>
        <span className="toolbar-spacer" />
        <button className="btn" disabled={page <= 1} onClick={() => { setSelectedIndex(null); setPage((p) => p - 1); }}>Previous</button>
        <span className="page-label">{data?.page ?? page} / {data?.total_pages ?? 1}</span>
        <button className="btn" disabled={data ? page >= data.total_pages : true} onClick={() => { setSelectedIndex(null); setPage((p) => p + 1); }}>Next</button>
      </div>

      <div className="grid-scroll">
        <table className="data-table">
          <thead>
            <tr>
              <th className="rownum-head" aria-label="Row number" />
              {(data?.columns ?? []).map((c) => (
                <th key={c} onClick={() => onSort(c)} title={`Sort by ${c}`}>
                  {c}
                  {sort === c && <span className="sort-arrow">{dir === 'asc' ? '▲' : '▼'}</span>}
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {data?.rows.map((row, i) => (
              <tr
                key={i}
                onClick={() => setSelectedIndex(i)}
                className={selectedIndex === i ? 'row-selected' : ''}
              >
                <td className="rownum">{offset + i + 1}</td>
                {row.map((v, j) => <td key={j}><Cell value={v} /></td>)}
              </tr>
            ))}
            {data && data.rows.length === 0 && !loading && (
              <tr><td colSpan={Math.max(data.columns.length + 1, 1)} className="empty-cell">No rows{search ? ' match your search' : ''}.</td></tr>
            )}
          </tbody>
        </table>
      </div>

      {selectedRow && data && (
        <aside className="row-drawer">
          <div className="drawer-head">
            <span>Row {offset + (selectedIndex ?? 0) + 1}</span>
            <button className="btn-small" onClick={() => setSelectedIndex(null)} aria-label="Close row detail">Close</button>
          </div>
          <dl className="drawer-body">
            {data.columns.map((c, i) => (
              <div key={c} className="drawer-field">
                <dt>{c}</dt>
                <dd>
                  <Cell value={selectedRow[i]} />
                  {isBlob(selectedRow[i]) && (
                    <code className="blob-hex">{(selectedRow[i] as { hex_preview: string }).hex_preview}…</code>
                  )}
                </dd>
              </div>
            ))}
          </dl>
        </aside>
      )}
    </div>
  );
}
