import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import '@testing-library/jest-dom/vitest';
import App from './App';

describe('Market Plus Desktop UI', () => {
  it('renders workstation navigation, analysis badge, and language/theme toggles', () => {
    render(<App />);
    expect(screen.getByText('Market Plus')).toBeInTheDocument();
    expect(screen.getByText('Analysis Only')).toBeInTheDocument();
    expect(screen.getByText('Signal Inspector')).toBeInTheDocument();

    const langBtn = screen.getByRole('button', { name: 'EN' });
    fireEvent.click(langBtn);
    expect(screen.getByRole('button', { name: 'ID' })).toBeInTheDocument();
    expect(screen.getByText('Inspektur Sinyal')).toBeInTheDocument();
  });

  it('opens keyboard shortcuts modal and enforces single primary button per tab', () => {
    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: /Shortcuts/i }));
    expect(screen.getByRole('dialog', { name: 'Keyboard Shortcuts' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Screener' }));
    expect(screen.getByText(/Price & Signal Alerts/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: /More \/ Labs/i }));
    fireEvent.click(screen.getByRole('button', { name: 'Historical Test' }));
    const runBtn = screen.getByRole('button', { name: 'Run Historical Test' });
    const explainBtn = screen.getByRole('button', { name: 'Explain Signal' });
    expect(runBtn.className).toContain('mp-btn-primary');
    expect(explainBtn.className).not.toContain('mp-btn-primary');
    expect(screen.queryByText(/Paper Trading Only/i)).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Journal' }));
    expect(screen.getByText(/Recommendation Journal/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
    expect(screen.getByText(/labs\.paperTrading/i)).toBeInTheDocument();
  });

  it('surfaces plain retryable error state with expandable technical details', async () => {
    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: 'Refresh Prices' }));
    await waitFor(() => expect(screen.getByRole('alert')).toBeInTheDocument());
    expect(screen.getByRole('button', { name: 'Retry' })).toBeInTheDocument();
    expect(screen.getByText('Technical details')).toBeInTheDocument();
  });

  it('renders chart-first terminal with 30m timeframe, MA20/30/45+Stoch indicators, 10 drawing tools, and collapsible inspector', () => {
    render(<App />);
    expect(screen.getByRole('button', { name: '30m' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: '6M' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Trendline' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Parallel Channel' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Price Measure' })).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Indicators' }));
    expect(screen.getByRole('button', { name: 'MA20' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'MA30' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'MA45' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Stoch(14,3)' })).toBeInTheDocument();

    const toggleBtn = screen.getByRole('button', { name: 'Hide Inspector' });
    fireEvent.click(toggleBtn);
    expect(screen.getByRole('button', { name: 'Inspector' })).toBeInTheDocument();
  });
});
