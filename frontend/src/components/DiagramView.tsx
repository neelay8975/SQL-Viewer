// @ts-nocheck
import { useCallback, useEffect, useMemo, useState } from 'react';
import {
  ReactFlow, ReactFlowProvider, Controls,
  Handle, Position, MarkerType, useNodesState, useEdgesState,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import dagre from 'dagre';
import type { DatabaseSchema, TableInfo } from '../types';

const NODE_W = 270;

function heightFor(t: TableInfo) {
  return 44 + Math.min(t.columns.length, 14) * 26 + 10;
}

function layoutGraph(schema: DatabaseSchema) {
  const g = new dagre.graphlib.Graph();
  g.setGraph({ rankdir: 'LR', nodesep: 60, ranksep: 110, marginx: 30, marginy: 30 });
  g.setDefaultEdgeLabel(() => ({}));
  for (const t of schema.tables) {
    g.setNode(t.name, { width: NODE_W, height: heightFor(t) });
  }
  for (const r of schema.relationships) {
    if (r.from_table !== r.to_table) g.setEdge(r.to_table, r.from_table);
  }
  dagre.layout(g);
  const pos = new Map<string, { x: number; y: number }>();
  for (const t of schema.tables) {
    const n = g.node(t.name);
    pos.set(t.name, { x: n.x - NODE_W / 2, y: n.y - heightFor(t) / 2 });
  }
  return pos;
}

function TableNode({ data, selected }: any) {
  const t: TableInfo = data.table;
  const fkCols = new Set(t.foreign_keys.map((f: any) => f.from_column));
  const shown = t.columns.slice(0, 14);
  const extra = t.columns.length - shown.length;
  return (
    <div className={`er-node ${selected ? 'selected' : ''}`}>
      <Handle type="target" position={Position.Left} id="tgt" />
      <Handle type="target" position={Position.Right} id="self-tgt" className="handle-self" />
      <div className="er-node-head">
        <span className="er-kind" title={t.type}>{t.type === 'view' ? 'V' : 'T'}</span>
        <span className="er-name">{t.name}</span>
        <span className="er-count">{t.row_count != null ? t.row_count.toLocaleString() : ''}</span>
      </div>
      {shown.map((c) => (
        <div key={c.cid} className="er-col">
          <span className="er-col-name">{c.name}</span>
          <span className="er-col-type">{c.type}</span>
          {c.pk > 0 && <span className="badge badge-pk">PK</span>}
          {fkCols.has(c.name) && <span className="badge badge-fk">FK</span>}
        </div>
      ))}
      {extra > 0 && <div className="er-col muted">+{extra} more columns</div>}
      <Handle type="source" position={Position.Right} id="src" />
      <Handle type="source" position={Position.Left} id="self-src" className="handle-self" />
      <button
        className="er-node-btn nodrag"
        onClick={(e: any) => { e.stopPropagation(); data.onOpen(); }}
      >
        View data
      </button>
    </div>
  );
}

const nodeTypes = { erTable: TableNode };

interface Props {
  schema: DatabaseSchema;
  selectedTable: string | null;
  onOpenTable: (name: string) => void;
}

function DiagramInner({ schema, selectedTable, onOpenTable }: Props) {
  const [highlight, setHighlight] = useState<string | null>(null);

  const { nodes: initNodes, edges: initEdges } = useMemo(() => {
    const pos = layoutGraph(schema);
    const tableByName = new Map(schema.tables.map((t) => [t.name, t]));
    const nodes = schema.tables.map((t) => ({
      id: t.name,
      type: 'erTable',
      position: pos.get(t.name) ?? { x: 0, y: 0 },
      data: { table: t, onOpen: () => onOpenTable(t.name) },
    }));
    const edges = schema.relationships
      .filter((r) => tableByName.has(r.from_table) && tableByName.has(r.to_table))
      .map((r) => {
        const self = r.from_table === r.to_table;
        return {
          id: r.id,
          // Referenced table -> referencing table: keeps edges flowing left-to-right
          // with the dagre layout (referenced parents on the left).
          source: r.to_table,
          target: r.from_table,
          sourceHandle: 'src',
          targetHandle: self ? 'self-tgt' : 'tgt',
          label: '',
          type: 'default',
          animated: false,
          markerEnd: { type: MarkerType.ArrowClosed, color: '#8a9bb4' },
          style: { stroke: '#8a9bb4', strokeWidth: 1.4 },
          labelStyle: { fill: '#5d5c57', fontSize: 10.5, fontFamily: 'ui-monospace, Consolas, monospace' },
          labelBgStyle: { fill: '#ffffff', fillOpacity: 0.95 },
          labelBgPadding: [5, 2],
          labelBgBorderRadius: 3,
          labelShowBg: true,
          data: {
            from: r.from_table,
            to: r.to_table,
            labelText: `${r.from_table}.${r.from_columns.join(', ')} → ${r.to_columns.map((c) => c ?? 'PK').join(', ')}`,
          },
        };
      });
    return { nodes: initNodesSafe(nodes), edges: initEdgesSafe(edges) };
  }, [schema, onOpenTable]);

  function initNodesSafe(n: any[]) { return n; }
  function initEdgesSafe(e: any[]) { return e; }

  const [nodes, setNodes, onNodesChange] = useNodesState(initNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState(initEdges);

  useEffect(() => { setNodes(initNodes); setEdges(initEdges); }, [initNodes, initEdges, setNodes, setEdges]);

  const active = highlight ?? selectedTable;
  const styledEdges = useMemo(() => {
    if (!active) return edges;
    return edges.map((e: any) => {
      const related = e.data?.from === active || e.data?.to === active;
      return {
        ...e,
        label: related ? e.data?.labelText : '',
        style: { ...e.style, stroke: related ? '#2b5f9e' : '#d6d5cf', strokeWidth: related ? 2 : 1.1 },
        markerEnd: { type: MarkerType.ArrowClosed, color: related ? '#2b5f9e' : '#c9ccd3' },
        zIndex: related ? 10 : 0,
      };
    });
  }, [edges, active]);

  const onNodeClick = useCallback((_e: any, node: any) => {
    setHighlight(node.id);
    onOpenTable(node.id);
  }, [onOpenTable]);

  if (schema.tables.length === 0) return <div className="empty-note">This database has no tables.</div>;

  return (
    <div className="diagram-wrap" onMouseLeave={() => setHighlight(null)}>
      <div className="diagram-toolbar">
        <span className="legend">
          <span className="badge badge-pk">PK</span> primary key
          <span className="badge badge-fk">FK</span> foreign key
          <span className="legend-line" /> relationship
        </span>
        <span className="muted">Drag to arrange · scroll to zoom · click a table to open its data</span>
      </div>
      <ReactFlow
        nodes={nodes}
        edges={styledEdges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onNodeClick={onNodeClick}
        nodeTypes={nodeTypes}
        fitView
        fitViewOptions={{ padding: 0.25 }}
        proOptions={{ hideAttribution: true }}
        minZoom={0.1}
        maxZoom={2}
      >
        <Controls showInteractive={false} />
      </ReactFlow>
    </div>
  );
}

export default function DiagramView(props: Props) {
  return (
    <ReactFlowProvider>
      <DiagramInner {...props} />
    </ReactFlowProvider>
  );
}
