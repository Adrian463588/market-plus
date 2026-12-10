# Market Plus v2.6.0 release notes

GitHub repository: `https://github.com/Adrian463588/market-plus`

## Highlights

Market Plus `v2.6.0` (`versionCode 260` on Android) expands the workstation into a reproducible quantitative research terminal across desktop and mobile while keeping live order routing disabled and local AI strictly loopback-bound.

- **Data platform & market rules (`E1`)**: Added a data-driven `MarketRuleProfile` registry (IDX ticks, 100-share lots, `T+2` cash settlement, `ARA/ARB` bounds, asymmetric fees; crypto and FX rules), OpenBB-inspired `TetProvider` provenance, Yahoo `CircuitBreaker` + TTL cache + split-jump check, `DataQualityReport` gating, runtime/CI outbound host allowlist + non-copyleft license checks (`560` crates checked, `0` copyleft), and additive SQLite migration `0005`.
- **Event-driven backtester & parity (`E2`)**: Added declarative TOML/JSON strategies with 4 presets (`sma-cross`, `rsi-mean-reversion`, `donchian-breakout`, `buy-and-hold`), next-bar open fills honoring `T+2`, `ARA/ARB`, and zero-volume rejection, Calmar/alpha/beta/IR metrics, parameter sweeps with Deflated Sharpe penalties, lookahead canaries, `proptest` invariants, and `<= 0.1%` Python reference parity fixtures.
- **7D / 20D probabilistic forecasts (`E3`)**: Added `crates/forecast` with `M0`/`M1`/`M2` baselines plus `M3` pure-Rust quantile tree inference (`ADR-002`), expanding walk-forward pinball/coverage/PIT validation, a strict Promotion Gate defaulting unpromoted models to `"baseline, no edge detected"`, and an append-only SQLite `forecast_ledger` with maturity scoring.
- **Terminal UX & local multi-role AI (`E4`, `E5`)**: Added `CommandBar` mnemonics (`BBCA.JK GP`, `BTCUSDT FC 20`, `USDIDR=X BT sma-cross`, `CMP`, `SCR`, `DES`, `AI`), persisted Pastel `BentoGrid` workspace, `ForecastCard`, `ComparePanel`, mandatory research disclaimers, WCAG 2.2 AA contrast verification, `:cloud`-filtered loopback Ollama multi-role analysts with 100% numeric faithfulness validation, and Android `QuantForecastSection` (`versionCode 260`).

## Verified artifacts (`dist/release/`)

| Artifact | Size | SHA-256 | Notes |
|---|---:|---|---|
| `MarketPlus-v2.6.0-windows-x64-setup.exe` | `4,815,524` B (`4.59 MiB`) | `eefab885bdbc1c7987c9078c8f189cc281c6fdee9c5d7eae804e88ea51d9eb6c` | Unsigned Windows NSIS installer; installed & launched outside repo (`1456x939` `PrintWindow` verified) |
| `MarketPlus-v2.6.0-android-arm64-unsigned.apk` | `37,338,522` B (`35.61 MiB`) | `27495a23521a21015e3699310749ca72c78515582964e0a990b15405120cccbc` | Unsigned release APK (`versionCode 260`); sign with release keystore before `adb install -r` |
| `sbom.spdx.json` | `207,200` B | `51c5c733dc60be0247ceebde28e79f22fbb542546bf0624587b3e7b20f9b2bbd` | SPDX 2.3 manifest covering `967` Cargo, npm, and Gradle runtime packages |
| `SHA256SUMS.txt` | `301` B | `7b10b82f434db8454efab488751ba28da12f763e3fc2eb021ec2db8b1090669f` | Digest manifest matching all three release artifacts |

## Signing the Android release APK

Because the release keystore passphrase is kept outside automated environments, `MarketPlus-v2.6.0-android-arm64-unsigned.apk` ships unsigned. To sign it with your local keystore for in-place upgrade over `v2.5.0`:

```powershell
apksigner sign --ks "$env:LOCALAPPDATA\MarketPlus\marketplus-release.jks" --out MarketPlus-v2.6.0-android-arm64.apk MarketPlus-v2.6.0-android-arm64-unsigned.apk
```

## Honest limitations and blockers

- **Analysis only**: Order placement, brokerage custody, and live execution remain disabled (`labs.paperTrading = OFF`).
- **Windows & Android signing**: Commercial Authenticode cert is absent on the build host (NSIS installer unsigned), and Android keystore passphrase was omitted from session env (unsigned release APK published alongside verified Gradle unit tests, `:lintDebug`, `:lintVitalRelease`, and `arm64-v8a` / `x86_64` `.so` cross-compilation).
- **Commercial data feeds**: Live IDX Broker Summary API (`ADR-007`) and paid FX Economic Calendar remain `BLOCKED` without licensed keys.
