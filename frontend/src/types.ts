export interface ColumnInfo {
  cid: number;
  name: string;
  type: string;
  not_null: boolean;
  default_value: string | null;
  pk: number;
  hidden: boolean;
}
export interface ForeignKey {
  id: number;
  seq: number;
  from_column: string;
  to_table: string;
  to_column: string | null;
  on_update: string;
  on_delete: string;
}
export interface IndexInfo {
  name: string;
  unique: boolean;
  origin: string;
  partial: boolean;
  columns: { seq_no: number; name: string | null }[];
}
export interface TableInfo {
  name: string;
  type: 'table' | 'view';
  sql: string | null;
  row_count: number | null;
  columns: ColumnInfo[];
  foreign_keys: ForeignKey[];
  indexes: IndexInfo[];
  primary_key: string[];
}
export interface Relationship {
  id: string;
  from_table: string;
  from_columns: string[];
  to_table: string;
  to_columns: (string | null)[];
  on_update: string;
  on_delete: string;
}
export interface DatabaseSchema {
  tables: TableInfo[];
  relationships: Relationship[];
}
export interface UploadResponse {
  sessionId: string;
  filename: string;
  sizeBytes: number;
  tableCount: number;
  schema: DatabaseSchema;
}
export interface RowsResponse {
  table: string;
  columns: string[];
  rows: unknown[][];
  total: number;
  page: number;
  page_size: number;
  total_pages: number;
}
export type CellValue = unknown;
export function isBlob(v: unknown): v is { __blob: true; size: number; hex_preview: string; truncated: boolean } {
  return typeof v === 'object' && v !== null && (v as { __blob?: boolean }).__blob === true;
}
