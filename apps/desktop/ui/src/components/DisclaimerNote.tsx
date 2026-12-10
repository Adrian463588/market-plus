import React from 'react';

interface DisclaimerNoteProps {
  compact?: boolean;
  context?: 'forecast' | 'backtest' | 'ai' | 'general';
}

export const DisclaimerNote: React.FC<DisclaimerNoteProps> = ({
  compact = false,
  context = 'general',
}) => {
  const prefix =
    context === 'forecast'
      ? 'Probabilistic quantile research only.'
      : context === 'backtest'
        ? 'Historical backtest (simulated) only.'
        : context === 'ai'
          ? 'Local AI restates deterministic facts only.'
          : 'Research workspace only.';

  return (
    <div
      role="note"
      style={{
        fontSize: compact ? '11px' : '12px',
        padding: compact ? '6px 10px' : '8px 12px',
        borderRadius: 'var(--mp-radius-sm)',
        background: 'var(--mp-surface-alt)',
        border: '1px solid var(--mp-border)',
        color: 'var(--mp-muted)',
      }}
    >
      {prefix} Past performance does not indicate future returns. No order execution; not
      OJK-licensed investment advice.
    </div>
  );
};
