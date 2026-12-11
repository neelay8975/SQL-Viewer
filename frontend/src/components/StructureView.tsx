import type { TableInfo } from '../types';

export default function StructureView({ table }: { table: TableInfo }) {
  const pkSet = new Set(table.primary_key);
  const fkCols = new Map<string, TableInfo['foreign_keys'][number][]>();
  for (const fk of table.foreign_keys) {
    const arr = fkCols.get(fk.from_column) ?? [];
    arr.push(fk);
    fkCols.set(fk.from_column, arr);
  }

  return (
    <div className="structure-wrap">
      <h3>Columns</h3>
      <table className="struct-table">
        <thead>
          <tr><th>#</th><th>Column</th><th>Type</th><th>Nullable</th><th>Default</th><th>Keys</th></tr>
        </thead>
        <tbody>
          {table.columns.map((c) => (
            <tr key={c.cid}>
              <td className="muted">{c.cid}</td>
              <td><code>{c.name}</code></td>
              <td><code>{c.type || '—'}</code></td>
              <td>{c.not_null ? 'NOT NULL' : 'nullable'}</td>
              <td><code>{c.default_value ?? '—'}</code></td>
              <td>
                {pkSet.has(c.name) && <span className="badge badge-pk" title="Primary key">PK</span>}
                {fkCols.has(c.name) && <span className="badge badge-fk" title="Foreign key">FK</span>}
                {c.hidden && <span className="badge badge-hidden">hidden</span>}
              </td>
            </tr>
          ))}
        </tbody>
      </table>

      {table.foreign_keys.length > 0 && (
        <>
          <h3>Foreign keys</h3>
          <table className="struct-table">
            <thead><tr><th>From column</th><th>References</th><th>On delete</th><th>On update</th></tr></thead>
            <tbody>
              {table.foreign_keys.map((fk, i) => (
                <tr key={i}>
                  <td><code>{fk.from_column}</code></td>
                  <td><code>{fk.to_table}({fk.to_column ?? 'PK'})</code></td>
                  <td>{fk.on_delete}</td>
                  <td>{fk.on_update}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {table.indexes.length > 0 && (
        <>
          <h3>Indexes</h3>
          <table className="struct-table">
            <thead><tr><th>Name</th><th>Unique</th><th>Origin</th><th>Columns</th></tr></thead>
            <tbody>
              {table.indexes.map((ix) => (
                <tr key={ix.name}>
                  <td><code>{ix.name}</code></td>
                  <td>{ix.unique ? 'yes' : 'no'}</td>
                  <td>{ix.origin}</td>
                  <td><code>{ix.columns.map((c) => c.name).join(', ')}</code></td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}

      {table.sql && (
        <>
          <h3>DDL</h3>
          <pre className="ddl-block">{table.sql};</pre>
        </>
      )}
    </div>
  );
}
