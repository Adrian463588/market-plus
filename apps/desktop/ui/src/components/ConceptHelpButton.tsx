import { useEffect, useState } from 'react';
import { getConceptEntry, type ConceptKey } from '../data/conceptGlossary';
import type { Locale } from '../i18n';

interface ConceptHelpButtonProps {
  conceptKey: ConceptKey;
  locale: Locale;
  label?: string;
}

export function ConceptHelpButton({ conceptKey, locale, label }: ConceptHelpButtonProps) {
  const [open, setOpen] = useState(false);
  const entry = getConceptEntry(conceptKey, locale);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        setOpen(false);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open]);

  const ariaLabel = label ?? `Explain ${entry.title}`;

  return (
    <>
      <button
        type="button"
        className="mp-btn-ghost"
        aria-label={ariaLabel}
        title={ariaLabel}
        onClick={() => setOpen(true)}
        style={{
          minWidth: '28px',
          minHeight: '28px',
          padding: '2px 7px',
          fontSize: '11px',
          fontWeight: 600,
          borderRadius: '999px',
          border: '1px solid var(--mp-border)',
        }}
      >
        ?
      </button>

      {open && (
        <div
          role="dialog"
          aria-modal="true"
          aria-label={entry.title}
          style={{
            position: 'fixed',
            inset: 0,
            background: 'rgba(17, 24, 39, 0.5)',
            display: 'grid',
            placeItems: 'center',
            zIndex: 60,
            padding: '16px',
          }}
          onClick={(e) => {
            if (e.target === e.currentTarget) setOpen(false);
          }}
        >
          <div
            className="mp-card"
            style={{
              width: 'min(520px, 100%)',
              display: 'grid',
              gap: '10px',
              maxHeight: '85vh',
              overflowY: 'auto',
            }}
          >
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '8px' }}>
              <strong>{entry.title}</strong>
              <button
                type="button"
                className="mp-btn"
                onClick={() => setOpen(false)}
                aria-label={`Close ${entry.title}`}
              >
                Close
              </button>
            </div>

            <div style={{ padding: '10px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
              <div className="mp-label" style={{ marginBottom: '4px' }}>
                {locale === 'id' ? 'Penjelasan Sederhana' : 'Simple explanation'}
              </div>
              <p style={{ margin: 0, fontSize: '13px', lineHeight: 1.45 }}>{entry.simple}</p>
            </div>

            <div style={{ padding: '10px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
              <div className="mp-label" style={{ marginBottom: '4px' }}>
                {locale === 'id' ? 'Penjelasan Teknis & Rumus' : 'Technical explanation'}
              </div>
              <p style={{ margin: 0, fontSize: '13px', lineHeight: 1.45 }}>{entry.technical}</p>
            </div>

            <div style={{ fontSize: '12px' }} className="mp-muted">
              <strong>{locale === 'id' ? 'Batasan:' : 'Limitations:'}</strong> {entry.limitation}
            </div>

            <div style={{ fontSize: '11px' }} className="mp-muted">
              <code>{entry.codeRef}</code>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
