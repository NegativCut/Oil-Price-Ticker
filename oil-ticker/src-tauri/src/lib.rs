use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct PriceRow {
    pub name: String,
    pub price: String,
    pub pct: f64,
}

#[derive(Serialize)]
pub struct PriceData {
    pub rows: Vec<PriceRow>,
}

async fn fetch_text(client: &reqwest::Client, url: &str) -> Option<String> {
    client.get(url).send().await.ok()?.text().await.ok()
}

/// Yahoo Finance JSON API → (current_price, prev_close)
/// Replaces Stooq which began blocking requests.
/// Symbols: BZ=F (Brent), CL=F (WTI), NG=F (NatGas)
async fn fetch_yahoo(client: &reqwest::Client, symbol: &str) -> Option<(f64, f64)> {
    let url = format!("https://query1.finance.yahoo.com/v8/finance/chart/{}", symbol);
    let text = fetch_text(client, &url).await?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let meta = v.pointer("/chart/result/0/meta")?;
    let price = meta["regularMarketPrice"].as_f64()?;
    let prev  = meta["previousClose"].as_f64()?;
    if price <= 0.0 || prev <= 0.0 { return None; }
    Some((price, prev))
}

fn pct(price: f64, prev: f64) -> f64 {
    if prev != 0.0 { (price - prev) / prev * 100.0 } else { 0.0 }
}

/// AAA HTML → regular unleaded price in $/gallon
fn parse_aaa_price(html: &str) -> Option<String> {
    for term in &["National Average", "Regular"] {
        if let Some(pos) = html.find(term) {
            let end = (pos + 600).min(html.len());
            let slice = &html[pos..end];
            if let Some(dollar) = slice.find('$') {
                let after = &slice[dollar + 1..];
                let len = after.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(after.len().min(8));
                let s = &after[..len];
                if let Ok(v) = s.parse::<f64>() {
                    if v > 1.5 && v < 10.0 && s.contains('.') {
                        return Some(format!("${}/gal", s));
                    }
                }
            }
        }
    }
    None
}

/// motorist.co.th HTML → BCP Gasohol 95 retail price in ฿/litre
/// Previously relied on embedded Chartkick JSON ("key":"bcp") which is now
/// loaded dynamically. Instead parse the ฿ price visible in the static table.
fn parse_motorist_price(html: &str) -> Option<String> {
    for chunk in html.split('\u{e3f}').skip(1) {
        let trimmed = chunk.trim_start();
        let len = trimmed.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(trimmed.len().min(8));
        let s = &trimmed[..len];
        if let Ok(v) = s.parse::<f64>() {
            if v > 20.0 && v < 100.0 && s.contains('.') {
                return Some(format!("\u{e3f}{:.2}/L", v));
            }
        }
    }
    None
}

/// globalpetrolprices.com UK page → petrol price in pence/litre
/// The page shows a "GBP X.XX" current price; convert to pence.
/// UK petrol is typically 1.00–2.00 GBP/L, which distinguishes it from the
/// USD price also on the page (currently ~2.1 USD/L, outside this range).
fn parse_globalpetrol_uk(html: &str) -> Option<String> {
    let pos = html.find("GBP")?;
    let bytes = html.as_bytes();
    let end = (pos + 500).min(bytes.len());
    let slice = &bytes[pos..end];
    let mut i = 0;
    while i < slice.len() {
        if slice[i].is_ascii_digit() {
            let start = i;
            while i < slice.len() && slice[i].is_ascii_digit() { i += 1; }
            if i < slice.len() && slice[i] == b'.' {
                i += 1;
                while i < slice.len() && slice[i].is_ascii_digit() { i += 1; }
            }
            if let Ok(s) = std::str::from_utf8(&slice[start..i]) {
                if let Ok(v) = s.parse::<f64>() {
                    if v >= 1.0 && v < 2.0 && s.contains('.') {
                        let pence = (v * 100.0).round();
                        return Some(format!("{:.0}p/L", pence));
                    }
                }
            }
        } else {
            i += 1;
        }
    }
    None
}

#[tauri::command]
async fn fetch_prices() -> Result<PriceData, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| e.to_string())?;

    // Yahoo Finance symbols: BZ=F=Brent, CL=F=WTI, NG=F=NatGas
    let (brent, wti, natgas, aaa, motorist, uk) = tokio::join!(
        fetch_yahoo(&client, "BZ=F"),
        fetch_yahoo(&client, "CL=F"),
        fetch_yahoo(&client, "NG=F"),
        fetch_text(&client, "https://gasprices.aaa.com/"),
        fetch_text(&client, "https://www.motorist.co.th/en/petrol-prices"),
        fetch_text(&client, "https://www.globalpetrolprices.com/United-Kingdom/gasoline_prices/"),
    );

    let us_pump   = aaa.as_deref().and_then(parse_aaa_price).unwrap_or_else(|| "N/A".into());
    let thai_pump = motorist.as_deref().and_then(parse_motorist_price).unwrap_or_else(|| "N/A".into());
    let uk_pump   = uk.as_deref().and_then(parse_globalpetrol_uk).unwrap_or_else(|| "N/A".into());

    let mut rows = Vec::new();

    if let Some((price, prev)) = brent {
        rows.push(PriceRow {
            name: "BRENT CRUDE".into(),
            price: format!("${:.2}/bbl", price),
            pct: pct(price, prev),
        });
    }

    if let Some((price, prev)) = wti {
        rows.push(PriceRow {
            name: "LIGHT CRUDE".into(),
            price: format!("${:.2}/bbl", price),
            pct: pct(price, prev),
        });
    }

    if let Some((price, prev)) = natgas {
        rows.push(PriceRow {
            name: "NATURAL GAS".into(),
            price: format!("${:.2}/MMBtu", price),
            pct: pct(price, prev),
        });
    }

    let us = us_pump.trim_end_matches("/gal").to_string();
    let uk = uk_pump.trim_end_matches("/L").to_string();
    let th = thai_pump.trim_end_matches("/L").to_string();
    rows.push(PriceRow {
        name: "GASOLINE".into(),
        price: format!("{}  {}  {}", us, uk, th),
        pct: 0.0,
    });

    Ok(PriceData { rows })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![fetch_prices])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
