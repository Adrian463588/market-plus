import { describe, expect, it } from 'vitest';
import { parseTerminalCommand } from './commandParser';

describe('parseTerminalCommand', () => {
  it('parses IDX chart mnemonic', () => {
    expect(parseTerminalCommand('BBCA.JK GP')).toEqual({
      raw: 'BBCA.JK GP',
      symbolQuery: 'BBCA',
      assetHint: 'IDX',
      mnemonic: 'GP',
      arg: null,
      compareSymbols: [],
    });
  });

  it('parses crypto forecast horizon mnemonic', () => {
    expect(parseTerminalCommand('BTCUSDT FC 20')).toEqual({
      raw: 'BTCUSDT FC 20',
      symbolQuery: 'BTCUSDT',
      assetHint: 'CRYPTO',
      mnemonic: 'FC',
      arg: '20',
      compareSymbols: [],
    });
  });

  it('parses FX backtest strategy mnemonic', () => {
    expect(parseTerminalCommand('USDIDR=X BT sma-cross')).toEqual({
      raw: 'USDIDR=X BT sma-cross',
      symbolQuery: 'USDIDR',
      assetHint: 'FX',
      mnemonic: 'BT',
      arg: 'sma-cross',
      compareSymbols: [],
    });
  });

  it('parses multi-symbol CMP and standalone SCR', () => {
    expect(parseTerminalCommand('CMP BBCA.JK BMRI.JK BBRI.JK TLKM.JK XRPUSDT')).toMatchObject({
      mnemonic: 'CMP',
      compareSymbols: ['BBCA', 'BMRI', 'BBRI', 'TLKM'],
    });
    expect(parseTerminalCommand('SCR')).toMatchObject({
      mnemonic: 'SCR',
      symbolQuery: null,
    });
  });
});
