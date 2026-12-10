#!/usr/bin/env python3
"""Independent Python parity fixture generator (research sidecar, Task 6.1 / 2.7).

Generates a deterministic 160-bar daily price series and independent reference
equity curves & metrics for `sma-cross` (fast=5, slow=20) and `buy-and-hold`
matching strict t -> t+1 open fill semantics and fee/slippage modeling.
Writes `crates/backtest/tests/fixtures/vectorbt_parity.json`.
"""
from __future__ import annotations

import json
import math
import pathlib
from dataclasses import dataclass

import numpy as np


@dataclass
class ParityConfig:
    initial_capital: float = 100_000_000.0
    fee_bps: float = 15.0
    slippage_bps: float = 10.0
    annual_days: float = 245.0


def build_synthetic_series(n: int = 160) -> list[dict[str, float | int]]:
    # Deterministic regime-switching wave used strictly inside test fixtures.
    t0 = 1_704_067_200_000  # 2024-01-01T00:00:00Z
    day_ms = 86_400_000
    rows: list[dict[str, float | int]] = []
    price = 5_000.0
    for i in range(n):
        drift = 0.0018 if (i // 35) % 2 == 0 else -0.0012
        cyc = 0.0065 * math.sin(i * 0.27) + 0.003 * math.cos(i * 0.11)
        ret = drift + cyc
        open_px = round(price, 2)
        close_px = round(max(100.0, open_px * (1.0 + ret)), 2)
        hi = round(max(open_px, close_px) * 1.008, 2)
        lo = round(min(open_px, close_px) * 0.992, 2)
        rows.append(
            {
                "open_ts": t0 + i * day_ms,
                "close_ts": t0 + (i + 1) * day_ms - 1,
                "open": open_px,
                "high": hi,
                "low": lo,
                "close": close_px,
                "volume": float(1_200_000 + (i % 7) * 50_000),
            }
        )
        price = close_px
    return rows


def run_reference(
    bars: list[dict[str, float | int]],
    signals: list[str | None],
    cfg: ParityConfig,
) -> dict[str, object]:
    cash = cfg.initial_capital
    qty = 0.0
    trades = 0
    equity_curve: list[float] = []

    for i, bar in enumerate(bars):
        if i > 0 and signals[i - 1] is not None and float(bar["volume"]) > 0.0:
            sig = signals[i - 1]
            raw_open = float(bar["open"])
            if sig == "buy" and qty == 0.0:
                px = raw_open * (1.0 + cfg.slippage_bps / 10_000.0)
                q = math.floor((cash * 0.95) / (px * (1.0 + cfg.fee_bps / 10_000.0)))
                if q > 0.0:
                    notional = q * px
                    fee = notional * (cfg.fee_bps / 10_000.0)
                    cash -= notional + fee
                    qty = q
                    trades += 1
            elif sig == "sell" and qty > 0.0:
                px = raw_open * (1.0 - cfg.slippage_bps / 10_000.0)
                notional = qty * px
                fee = notional * (cfg.fee_bps / 10_000.0)
                cash += notional - fee
                qty = 0.0
                trades += 1
        equity_curve.append(round(cash + qty * float(bar["close"]), 6))

    eq = np.asarray(equity_curve, dtype=float)
    rets = np.diff(eq) / np.maximum(eq[:-1], 1e-9)
    peak = np.maximum.accumulate(eq)
    dd = (peak - eq) / np.maximum(peak, 1e-9)
    max_dd_pct = float(np.max(dd) * 100.0)
    total_ret_pct = float((eq[-1] / cfg.initial_capital - 1.0) * 100.0)
    mean_r = float(np.mean(rets)) if len(rets) else 0.0
    std_r = float(np.std(rets, ddof=1)) if len(rets) > 1 else 0.0
    sharpe = (mean_r / std_r) * math.sqrt(cfg.annual_days) if std_r > 1e-12 else 0.0
    return {
        "final_equity": float(eq[-1]),
        "total_return_pct": round(total_ret_pct, 6),
        "max_drawdown_pct": round(max_dd_pct, 6),
        "sharpe": round(sharpe, 6),
        "trades": trades,
        "equity_curve": equity_curve,
    }


def main() -> None:
    root = pathlib.Path(__file__).resolve().parents[2]
    out_path = root / "crates" / "backtest" / "tests" / "fixtures" / "vectorbt_parity.json"
    out_path.parent.mkdir(parents=True, exist_ok=True)

    bars = build_synthetic_series(160)
    closes = np.array([float(b["close"]) for b in bars])
    sma_fast = np.array(
        [np.mean(closes[max(0, i - 4) : i + 1]) if i >= 4 else np.nan for i in range(len(closes))]
    )
    sma_slow = np.array(
        [np.mean(closes[max(0, i - 19) : i + 1]) if i >= 19 else np.nan for i in range(len(closes))]
    )
    sma_signals: list[str | None] = []
    for i in range(len(bars)):
        if np.isnan(sma_fast[i]) or np.isnan(sma_slow[i]):
            sma_signals.append(None)
        elif sma_fast[i] > sma_slow[i]:
            sma_signals.append("buy")
        elif sma_fast[i] < sma_slow[i]:
            sma_signals.append("sell")
        else:
            sma_signals.append(None)

    bh_signals: list[str | None] = ["buy" if i == 0 else None for i in range(len(bars))]
    cfg = ParityConfig()
    payload = {
        "schema_version": 1,
        "generated_by": "research/scripts/gen_parity_fixtures.py",
        "config": {
            "initial_capital": cfg.initial_capital,
            "fee_bps": cfg.fee_bps,
            "slippage_bps": cfg.slippage_bps,
            "annual_days": cfg.annual_days,
        },
        "bars": bars,
        "sma_cross_5_20": run_reference(bars, sma_signals, cfg),
        "buy_and_hold": run_reference(bars, bh_signals, cfg),
    }
    out_path.write_text(json.dumps(payload, indent=2), encoding="utf-8")
    print(f"Wrote parity fixture: {out_path} ({len(bars)} bars)")


if __name__ == "__main__":
    main()
