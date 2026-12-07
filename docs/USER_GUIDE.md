# Market Plus user guide

Market Plus is an analysis and recommendation journal workstation for Indonesian equities (IDX), cryptocurrencies, and reference foreign exchange pairs. It runs locally on Windows and Android without broker logins or real-money order execution.

## First-time startup

1. Open Market Plus on Windows or Android.
2. Open the **Markets** tab to inspect connected public feeds (`Binance Vision`, `Gate.io Spot` fallback, `Yahoo Finance`, `Frankfurter / ECB`, and `KSEI` equity catalog).
3. To enable optional paid data (such as licensed IDX broker feeds or Twelve Data intraday FX), open **Settings**, choose the key type, paste a **read-only** API key, and save it to Windows Credential Manager or Android Keystore. Market Plus rejects any key containing trade, withdraw, transfer, or order-write permissions.

## Browsing symbols and charts

- **Desktop**: Press `Ctrl+K` or `/` (or click the search bar) to search symbols across IDX (`BBCA`, `BMRI`, `BBRI`, `TLKM`), crypto (`BTCUSDT`, `SOLUSDT`, `XRPUSDT`, `DOGEUSDT`), and FX (`USDJPY`, `AUDJPY`, `EURUSD`). Pick intervals from `1m` to `1M` and ranges from `1D` to `All`.
- **Android**: Tap **Markets** or the symbol button in the **Chart** top bar, filter by `IDX`, `Crypto`, or `FX`, or sort by `% Move` or `Price`. Rotating your phone to landscape switches the **Chart** tab to a full-width canvas automatically.

## Drawing tools and persistence

Market Plus saves chart drawings per instrument and projects anchors across timeframes using UTC timestamps:

- **Desktop**: Use the left rail (`T` Trendline, `H` Horizontal line, `F` Fibonacci, `R` Rectangle, plus Ray, Vertical line, Parallel channel, Brush, and Price measurement). Press `Ctrl+Z` / `Ctrl+Y` for Undo/Redo, toggle magnet snap, hide or lock objects from the Drawings list, and press `Delete` to remove unlocked shapes.
- **Android**: Tap **Draw** under the chart to select a drawing tool, toggle **Snap**, undo or redo, or open **Saved Drawings** to **Hide/Show**, **Lock/Unlock**, or **Delete** objects. Drag chart handles directly with touch gestures.

## Reading research and concept definitions

- Click or tap the **?** button (or **RSI?**, **CVD / Depth?**, **Broker Summary?**, **Sentiment?** chips on Android) beside technical indicators, flow panels, or backtests to view both a plain-language summary and the underlying formula and limitations.
- On **IDX Flow** (Desktop), click **Import File** in the toolbar to load an authorized `.csv` or `.json` broker summary or financial filing bundle (maximum 25 MB).
- Open **Journal** to inspect recorded recommendations, evaluate outcomes against stored subsequent bars (`Evaluate Journal`), and log personal notes for analysis tracking.

## Exporting backups without exposing keys

In **Settings**, enter a passphrase of at least 8 characters and select **Export Encrypted Backup** to generate an AES-256-GCM bundle containing your watchlists, drawings, and journal notes. API keys stored in your OS credential vault are never written into SQLite or backup bundles.
