import type { RowsResponse, UploadResponse } from './types';

async function parse<T>(res: Response): Promise<T> {
  if (!res.ok) {
    let msg = `Request failed (${res.status})`;
    try {
      const j = await res.json();
      if (j?.error) msg = j.error;
    } catch { /* keep default */ }
    throw new Error(msg);
  }
  return res.json() as Promise<T>;
}

export async function uploadFile(file: File): Promise<UploadResponse> {
  const fd = new FormData();
  fd.append('file', file);
  let res: Response;
  try {
    res = await fetch('/api/upload', { method: 'POST', body: fd });
  } catch {
    throw new Error(
      `Upload of ${file.name} (${(file.size / 1024 / 1024).toFixed(1)} MB) was aborted before reaching the server. ` +
      'Check the server (run.bat) is still running, try in an Incognito window (browser extensions can block uploads), or try the sample database first.',
    );
  }
  return parse<UploadResponse>(res);
}

export async function loadSample(): Promise<UploadResponse> {
  const res = await fetch('/api/sample', { method: 'POST' });
  return parse<UploadResponse>(res);
}

export async function deleteSession(id: string): Promise<void> {
  await fetch(`/api/db/${id}/schema`, { method: 'DELETE' });
}

export interface RowsParams {
  page?: number;
  pageSize?: number;
  sort?: string;
  dir?: 'asc' | 'desc';
  search?: string;
}

export async function fetchRows(sessionId: string, table: string, p: RowsParams): Promise<RowsResponse> {
  const qs = new URLSearchParams();
  if (p.page) qs.set('page', String(p.page));
  if (p.pageSize) qs.set('pageSize', String(p.pageSize));
  if (p.sort) qs.set('sort', p.sort);
  if (p.dir) qs.set('dir', p.dir);
  if (p.search) qs.set('search', p.search);
  const res = await fetch(`/api/db/${sessionId}/tables/${encodeURIComponent(table)}/rows?${qs}`);
  return parse<RowsResponse>(res);
}

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}
