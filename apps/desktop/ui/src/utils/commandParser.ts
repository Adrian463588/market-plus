export type CommandMnemonic = 'GP' | 'DES' | 'N' | 'FA' | 'BT' | 'FC' | 'CMP' | 'SCR' | 'AI';

export interface ParsedCommand {
  raw: string;
  symbolQuery: string | null;
  assetHint: 'IDX' | 'CRYPTO' | 'FX' | null;
  mnemonic: CommandMnemonic;
  arg: string | null;
  compareSymbols: string[];
}

export const MNEMONIC_HINTS: Array<{ code: CommandMnemonic; label: string; example: string }> = [
  { code: 'GP', label: 'Interactive price chart & drawings', example: 'BBCA.JK GP' },
  { code: 'DES', label: 'Terminal bento overview for symbol', example: 'BMRI.JK DES' },
  { code: 'FC', label: '7D / 20D probabilistic quantile forecast', example: 'BTCUSDT FC 20' },
  { code: 'BT', label: 'Walk-forward quantitative backtest', example: 'USDIDR=X BT sma-cross' },
  { code: 'FA', label: 'Financial statements & valuation ratios', example: 'BBCA.JK FA' },
  { code: 'N', label: 'News feed & sentiment evidence', example: 'SOLUSDT N' },
  { code: 'CMP', label: 'Compare up to 4 instruments', example: 'CMP BBCA BMRI BBRI' },
  { code: 'SCR', label: 'Market screener across assets', example: 'SCR' },
  { code: 'AI', label: 'Local Ollama multi-role FactBundle analysts', example: 'BBCA.JK AI' },
];

const MNEMONIC_SET = new Set<string>(['GP', 'DES', 'N', 'FA', 'BT', 'FC', 'CMP', 'SCR', 'AI']);

function cleanSymbolToken(tok: string): { symbolQuery: string; assetHint: 'IDX' | 'CRYPTO' | 'FX' | null } {
  const upper = tok.trim().toUpperCase();
  if (upper.endsWith('.JK')) {
    return { symbolQuery: upper.slice(0, -3), assetHint: 'IDX' };
  }
  if (upper.endsWith('=X')) {
    return { symbolQuery: upper.slice(0, -2), assetHint: 'FX' };
  }
  if (upper.includes('USDT') || upper.includes('USD') || upper.includes('/')) {
    return { symbolQuery: upper.replace('/', ''), assetHint: upper.includes('USDT') ? 'CRYPTO' : null };
  }
  return { symbolQuery: upper, assetHint: null };
}

export function parseTerminalCommand(input: string): ParsedCommand | null {
  const trimmed = input.trim();
  if (!trimmed) return null;
  const tokens = trimmed.split(/\s+/);
  const firstUpper = tokens[0].toUpperCase();

  // Command starts with standalone mnemonic: e.g. "SCR" or "CMP BBCA BMRI" or "FC 20"
  if (MNEMONIC_SET.has(firstUpper)) {
    const mnemonic = firstUpper as CommandMnemonic;
    const rest = tokens.slice(1);
    if (mnemonic === 'CMP') {
      const compareSymbols = rest
        .slice(0, 4)
        .map((t) => cleanSymbolToken(t).symbolQuery)
        .filter(Boolean);
      return {
        raw: trimmed,
        symbolQuery: compareSymbols[0] ?? null,
        assetHint: null,
        mnemonic,
        arg: rest.join(' ') || null,
        compareSymbols,
      };
    }
    return {
      raw: trimmed,
      symbolQuery: null,
      assetHint: null,
      mnemonic,
      arg: rest.join(' ') || null,
      compareSymbols: [],
    };
  }

  // Otherwise "<SYMBOL> [MNEMONIC] [ARG...]"
  const { symbolQuery, assetHint } = cleanSymbolToken(tokens[0]);
  if (tokens.length === 1) {
    return {
      raw: trimmed,
      symbolQuery,
      assetHint,
      mnemonic: 'GP',
      arg: null,
      compareSymbols: [],
    };
  }

  const secondUpper = tokens[1].toUpperCase();
  if (MNEMONIC_SET.has(secondUpper)) {
    const mnemonic = secondUpper as CommandMnemonic;
    const rest = tokens.slice(2);
    if (mnemonic === 'CMP') {
      const compareSymbols = [symbolQuery, ...rest.map((t) => cleanSymbolToken(t).symbolQuery)].slice(0, 4);
      return {
        raw: trimmed,
        symbolQuery,
        assetHint,
        mnemonic,
        arg: rest.join(' ') || null,
        compareSymbols,
      };
    }
    return {
      raw: trimmed,
      symbolQuery,
      assetHint,
      mnemonic,
      arg: rest.join(' ') || null,
      compareSymbols: [],
    };
  }

  return {
    raw: trimmed,
    symbolQuery,
    assetHint,
    mnemonic: 'GP',
    arg: tokens.slice(1).join(' ') || null,
    compareSymbols: [],
  };
}
