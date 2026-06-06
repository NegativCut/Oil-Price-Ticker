# Oil Ticker

A minimal always-on-top desktop widget (Tauri + React) that displays live oil, gas, and fuel prices with a retro CRT aesthetic.

## What it shows

| Row | Source |
|-----|--------|
| BRENT CRUDE ($/bbl) | Yahoo Finance (`BZ=F`) |
| LIGHT CRUDE / WTI ($/bbl) | Yahoo Finance (`CL=F`) |
| NATURAL GAS ($/MMBtu) | Yahoo Finance (`NG=F`) |
| GASOLINE US ($/gal) | AAA Gas Prices |
| GASOLINE UK (p/L) | GlobalPetrolPrices.com |
| GASOLINE TH (฿/L) | Motorist.co.th |

Prices refresh every 15 minutes. Right-click anywhere on the widget to force a refresh.

## Data sources

- **Commodity futures** — Yahoo Finance unofficial JSON API (`query1.finance.yahoo.com/v8/finance/chart/<symbol>`). Returns `regularMarketPrice` and `previousClose` from the `chart.result[0].meta` object.
- **US pump** — AAA (`gasprices.aaa.com`) HTML, scraped for the National Average regular price.
- **UK pump** — GlobalPetrolPrices.com UK page, scraped for the GBP/litre current price and converted to pence.
- **Thai pump** — Motorist.co.th, scraped for the first ฿ price in the static table (BCP Gasohol 95).

## Controls

| Action | Effect |
|--------|--------|
| Left-click drag | Move the window |
| Right-click | Force price refresh |
| ✕ button | Close |

## Price colour coding

- Red (↑) — up more than 0.05% vs previous close
- Green (↓) — down more than 0.05%
- Amber — within ±0.05% (flat / market closed)

## Dev setup

```bash
cd oil-ticker
npm install
npm run tauri dev
```

Requires Rust + Cargo and the Tauri CLI (`npm run tauri`).

## Build

```bash
npm run tauri build
```

Produces a Windows installer under `src-tauri/target/release/bundle/`.

## Source layout

```
oil-ticker/
  src/               # React frontend (App.tsx)
  src-tauri/
    src/
      lib.rs         # All fetch + parse logic, Tauri command
      main.rs        # Entry point
    Cargo.toml
```

## Data source history

| Date | Change |
|------|--------|
| 2026-06 | Switched commodities from Stooq CSV to Yahoo Finance JSON (Stooq began blocking). Switched UK pump from fuel-finder.uk / rac.co.uk (both 403) to GlobalPetrolPrices.com. Fixed Thai pump parser: motorist.co.th migrated chart data to dynamic JS load; now parse static ฿ table value. |
