import React, { useEffect, useId, useMemo, useRef, useState } from 'react';
import { canonicalKey, Instrument } from '../ipc';
import { MNEMONIC_HINTS, ParsedCommand, parseTerminalCommand } from '../utils/commandParser';

interface CommandBarProps {
  instruments: Instrument[];
  onExecute: (parsed: ParsedCommand, matchedInstrument?: Instrument) => void;
}

export const CommandBar: React.FC<CommandBarProps> = ({ instruments, onExecute }) => {
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState(false);
  const [activeIdx, setActiveIdx] = useState(0);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const listboxId = useId();

  useEffect(() => {
    const onKeyDown = (ev: KeyboardEvent) => {
      if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === 'k') {
        ev.preventDefault();
        inputRef.current?.focus();
        setOpen(true);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const suggestions = useMemo(() => {
    const q = query.trim().toUpperCase();
    if (!q) {
      return MNEMONIC_HINTS.slice(0, 6).map((h) => ({
        id: `hint-${h.code}`,
        command: h.example,
        label: `${h.code} — ${h.label}`,
      }));
    }
    const firstTok = q.split(/\s+/)[0].replace('.JK', '').replace('=X', '');
    const instMatches = instruments
      .filter(
        (i) =>
          i.id.symbol.toUpperCase().includes(firstTok) ||
          i.name.toUpperCase().includes(firstTok),
      )
      .slice(0, 6)
      .map((i) => ({
        id: canonicalKey(i.id),
        command: `${i.id.symbol} GP`,
        label: `${i.id.symbol} (${i.id.venue}) · ${i.name}`,
      }));
    const hintMatches = MNEMONIC_HINTS.filter(
      (h) => h.code.includes(q) || h.label.toUpperCase().includes(q),
    ).map((h) => ({
      id: `hint-${h.code}`,
      command: h.example,
      label: `${h.code} — ${h.label}`,
    }));
    return [...instMatches, ...hintMatches].slice(0, 8);
  }, [query, instruments]);

  const runCommand = (rawText: string) => {
    const parsed = parseTerminalCommand(rawText);
    if (!parsed) return;
    const match = parsed.symbolQuery
      ? instruments.find((i) => {
          const sym = i.id.symbol.toUpperCase();
          if (sym !== parsed.symbolQuery) return false;
          if (parsed.assetHint === 'IDX') return i.id.venue === 'IDX';
          if (parsed.assetHint === 'CRYPTO') return i.id.asset_class === 'crypto';
          if (parsed.assetHint === 'FX') return i.id.asset_class === 'fx';
          return true;
        }) ?? instruments.find((i) => i.id.symbol.toUpperCase().includes(parsed.symbolQuery!))
      : undefined;
    onExecute(parsed, match);
    setOpen(false);
  };

  return (
    <div style={{ position: 'relative', minWidth: '280px', flex: '1 1 340px', maxWidth: '520px' }}>
      <label htmlFor="mp-command-bar" className="mp-sr-only">
        Terminal Command Bar (Ctrl+K)
      </label>
      <input
        id="mp-command-bar"
        ref={inputRef}
        type="text"
        role="combobox"
        aria-expanded={open}
        aria-controls={listboxId}
        aria-autocomplete="list"
        aria-activedescendant={open && suggestions[activeIdx] ? `${listboxId}-${activeIdx}` : undefined}
        value={query}
        onFocus={() => setOpen(true)}
        onBlur={() => setTimeout(() => setOpen(false), 150)}
        onChange={(e) => {
          setQuery(e.target.value);
          setActiveIdx(0);
          setOpen(true);
        }}
        onKeyDown={(e) => {
          if (e.key === 'ArrowDown') {
            e.preventDefault();
            setOpen(true);
            setActiveIdx((i) => Math.min(i + 1, Math.max(0, suggestions.length - 1)));
          } else if (e.key === 'ArrowUp') {
            e.preventDefault();
            setActiveIdx((i) => Math.max(i - 1, 0));
          } else if (e.key === 'Escape') {
            setOpen(false);
          } else if (e.key === 'Enter') {
            e.preventDefault();
            if (query.trim()) {
              runCommand(query);
            } else if (suggestions[activeIdx]) {
              runCommand(suggestions[activeIdx].command);
            }
          }
        }}
        placeholder="Command: BBCA.JK GP | BTCUSDT FC 20 | USDIDR=X BT sma-cross (Ctrl+K)"
        style={{
          width: '100%',
          minHeight: '36px',
          padding: '6px 12px',
          borderRadius: 'var(--mp-radius-sm)',
          border: '1px solid var(--mp-border-strong)',
          background: 'var(--mp-surface-alt)',
          color: 'var(--mp-ink)',
          fontSize: '13px',
        }}
      />
      {open && suggestions.length > 0 && (
        <ul
          id={listboxId}
          role="listbox"
          style={{
            position: 'absolute',
            top: '42px',
            left: 0,
            right: 0,
            zIndex: 60,
            margin: 0,
            padding: '4px',
            listStyle: 'none',
            borderRadius: 'var(--mp-radius-sm)',
            border: '1px solid var(--mp-border-strong)',
            background: 'var(--mp-surface)',
            boxShadow: '0 8px 24px rgba(0, 0, 0, 0.14)',
            maxHeight: '280px',
            overflowY: 'auto',
          }}
        >
          {suggestions.map((item, idx) => (
            <li
              key={item.id}
              id={`${listboxId}-${idx}`}
              role="option"
              aria-selected={idx === activeIdx}
              onMouseDown={(ev) => {
                ev.preventDefault();
                setQuery(item.command);
                runCommand(item.command);
              }}
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                gap: '8px',
                padding: '8px 10px',
                borderRadius: 'var(--mp-radius-sm)',
                cursor: 'pointer',
                background: idx === activeIdx ? 'var(--mp-pastel-blue)' : 'transparent',
                color: 'var(--mp-ink)',
                fontSize: '12px',
              }}
            >
              <strong>{item.command}</strong>
              <span className="mp-muted">{item.label}</span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
};
