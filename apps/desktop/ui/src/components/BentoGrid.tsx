import React, { useEffect, useState } from 'react';
import { api } from '../ipc';

export interface BentoTileItem {
  id: string;
  title: string;
  subtitle?: string;
  spanCols: 4 | 6 | 8 | 12;
  accentToken: string;
  content: React.ReactNode;
}

interface BentoGridProps {
  layoutId: string;
  tiles: BentoTileItem[];
}

const STORAGE_PREFIX = 'marketplus:bento:';

export const BentoGrid: React.FC<BentoGridProps> = ({ layoutId, tiles }) => {
  const defaultOrderKey = tiles.map((t) => t.id).join(',');
  const [order, setOrder] = useState<string[]>(() => {
    try {
      const saved = localStorage.getItem(`${STORAGE_PREFIX}${layoutId}`);
      if (saved) {
        const parsed = JSON.parse(saved) as string[];
        if (Array.isArray(parsed) && parsed.length > 0) return parsed;
      }
    } catch {
      // ignore storage errors
    }
    return tiles.map((t) => t.id);
  });

  useEffect(() => {
    const expected = defaultOrderKey ? defaultOrderKey.split(',') : [];
    setOrder((prev) => {
      const valid = prev.filter((id) => expected.includes(id));
      for (const id of expected) {
        if (!valid.includes(id)) valid.push(id);
      }
      return valid.join(',') === prev.join(',') ? prev : valid;
    });
  }, [defaultOrderKey]);

  const persistOrder = (nextOrder: string[]) => {
    setOrder(nextOrder);
    try {
      localStorage.setItem(`${STORAGE_PREFIX}${layoutId}`, JSON.stringify(nextOrder));
    } catch {
      // ignore
    }
    api
      .saveWorkspaceLayout({
        layout_id: layoutId,
        name: 'Default Quant Bento',
        tiles_json: JSON.stringify(nextOrder),
        updated_at_ts: Date.now(),
      })
      .catch(() => {});
  };

  const moveTile = (idx: number, delta: -1 | 1) => {
    const target = idx + delta;
    if (target < 0 || target >= order.length) return;
    const next = [...order];
    const [picked] = next.splice(idx, 1);
    next.splice(target, 0, picked);
    persistOrder(next);
  };

  const orderedTiles = order
    .map((id) => tiles.find((t) => t.id === id))
    .filter((t): t is BentoTileItem => Boolean(t));

  return (
    <div
      style={{
        display: 'grid',
        gridTemplateColumns: 'repeat(12, minmax(0, 1fr))',
        gap: '12px',
      }}
    >
      {orderedTiles.map((tile, idx) => (
        <section
          key={tile.id}
          aria-label={tile.title}
          onKeyDown={(e) => {
            if (e.altKey && e.key === 'ArrowUp') {
              e.preventDefault();
              moveTile(idx, -1);
            } else if (e.altKey && e.key === 'ArrowDown') {
              e.preventDefault();
              moveTile(idx, 1);
            }
          }}
          className="mp-bento-tile"
          style={{
            gridColumn: `span ${tile.spanCols} / span ${tile.spanCols}`,
            background: 'var(--mp-surface)',
            border: '1px solid var(--mp-border)',
            borderTop: `3px solid ${tile.accentToken}`,
            borderRadius: 'var(--mp-radius-md)',
            padding: '12px',
            display: 'flex',
            flexDirection: 'column',
            gap: '8px',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: '8px' }}>
            <div>
              <strong style={{ fontSize: '14px', letterSpacing: '-0.01em' }}>{tile.title}</strong>
              {tile.subtitle && (
                <div className="mp-muted" style={{ fontSize: '12px', marginTop: '2px' }}>
                  {tile.subtitle}
                </div>
              )}
            </div>
            <div style={{ display: 'flex', gap: '4px', flexShrink: 0 }}>
              <button
                type="button"
                aria-label={`Move ${tile.title} earlier`}
                className="mp-btn-ghost mp-bento-order-btn"
                style={{ padding: '2px 7px', minHeight: '26px', fontSize: '11px' }}
                disabled={idx === 0}
                onClick={() => moveTile(idx, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                aria-label={`Move ${tile.title} later`}
                className="mp-btn-ghost mp-bento-order-btn"
                style={{ padding: '2px 7px', minHeight: '26px', fontSize: '11px' }}
                disabled={idx === orderedTiles.length - 1}
                onClick={() => moveTile(idx, 1)}
              >
                ↓
              </button>
            </div>
          </div>
          {tile.content}
        </section>
      ))}
    </div>
  );
};
