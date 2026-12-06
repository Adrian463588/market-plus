import { render, screen, fireEvent } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import '@testing-library/jest-dom/vitest';
import App from './App';

describe('Market Plus Desktop UI', () => {
  it('renders workstation navigation, simulated badge, and i18n/theme toggles', () => {
    render(<App />);
    expect(screen.getByText('Market Plus')).toBeInTheDocument();
    expect(screen.getByText('SIMULATED ONLY')).toBeInTheDocument();
    expect(screen.getByText('Evidence & Signal Inspector')).toBeInTheDocument();

    const langBtn = screen.getByRole('button', { name: 'EN' });
    fireEvent.click(langBtn);
    expect(screen.getByRole('button', { name: 'ID' })).toBeInTheDocument();
    expect(screen.getByText('Inspektur Bukti & Sinyal')).toBeInTheDocument();
  });

  it('opens keyboard shortcuts modal and switches tabs cleanly', () => {
    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: /Shortcuts/i }));
    expect(screen.getByRole('dialog', { name: 'Keyboard Shortcuts' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Screener' }));
    expect(screen.getByText(/Alert Rules & Signal Triggers/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Paper Portfolio' }));
    expect(screen.getByText(/SIMULATED RESEARCH & PAPER TRADING ONLY/i)).toBeInTheDocument();
  });
});
