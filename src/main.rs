use anyhow::Result;
use serde::Deserialize;
use std::time::Duration;

// Mum verisi yapısı
#[derive(Debug, Clone)]
struct Candle {
    // open_time: i64,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}

// Binance API yanıtı
#[derive(Deserialize)]
#[allow(dead_code)]
struct KlineResponse(
    i64,    // Open time
    String, // Open
    String, // High
    String, // Low
    String, // Close
    String, // Volume
    i64,    // Close time
    String, // Quote asset volume
    i64,    // Number of trades
    String, // Taker buy base asset volume
    String, // Taker buy quote asset volume
    String, // Ignore
);

#[tokio::main]
async fn main() -> Result<()> {
    // Coin Listesi
    let symbols = vec![
        "BTC", "ETH", "SUI", "SOL", "AAVE", "AVAX", "1000PEPE", "WIF", "TRUMP", "DOGE", "XRP",
        "BNB", "LINK", "NEAR", "ENA",
    ];

    // Ayarlar
    let timeframe = "1m";
    let lookback_candles = 10; // Geriye dönük kaç mum taranacak

    println!("--- Binance Futures Tarayıcı (v2) ---");
    println!(
        "Zaman Dilimi: {}, Geriye Bakış: {} mum\n",
        timeframe, lookback_candles
    );

    let client = reqwest::Client::new();

    for coin in symbols {
        let symbol = format!("{}USDT", coin.to_uppercase());

        match fetch_candles(&client, &symbol, timeframe).await {
            Ok(candles) => {
                scan_pattern(&symbol, &candles, lookback_candles);
            }
            Err(_e) => {
                // eprintln!("Hata: {} verisi alınamadı.", symbol);
            }
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    println!("\n--- Tarama Bitti ---");
    Ok(())
}

async fn fetch_candles(
    client: &reqwest::Client,
    symbol: &str,
    interval: &str,
) -> Result<Vec<Candle>> {
    // ***** //
    let url = format!(
        "https://fapi.binance.com/fapi/v1/klines?symbol={}&interval={}&limit=50",
        symbol, interval
    );

    let response = client.get(&url).send().await?;
    let klines: Vec<KlineResponse> = response.json().await?;

    let mut candles = Vec::new();
    for k in klines {
        candles.push(Candle {
            // open_time: k.0,
            open: k.1.parse()?,
            high: k.2.parse()?,
            low: k.3.parse()?,
            close: k.4.parse()?,
            volume: k.5.parse()?,
        });
    }

    Ok(candles)
}

fn scan_pattern(symbol: &str, candles: &[Candle], lookback: usize) {
    if candles.len() < 5 {
        return;
    }

    let last_index = candles.len() - 1;
    let start_scan_index = if candles.len() > lookback + 4 {
        candles.len() - lookback
    } else {
        4
    };

    // Sondan geriye doğru tarıyoruz
    for i in (start_scan_index..=last_index).rev() {
        // Kaç mum önce olduğunu hesapla
        let candles_ago = last_index - i;

        let c0 = &candles[i]; // Formasyonun son mumu
        let c1 = &candles[i - 1];
        let c2 = &candles[i - 2];
        let c3 = &candles[i - 3]; // Formasyonun ilk mumu

        // --- Bearish (SH 4'lü - Düşüş) ---
        let is_bearish = c3.close > c3.open && // c3 Yeşil
            c2.close > c2.open && // c2 Yeşil
            c1.open > c1.close && // c1 Kırmızı
            c0.open > c0.close && // c0 Kırmızı
            c2.high > c3.high && c1.high > c3.high && 
            c2.low > c3.open && c2.low > c0.close && 
            c1.low > c3.open && c1.low > c0.close && 
            (c0.volume + c1.volume) > (c2.volume + c3.volume);

        if is_bearish {
            println!(
                "🚨 {} -> [SH 4'lü - Düşüş] | Durum: {} mum önce",
                symbol, candles_ago
            );
        }

        // --- Bullish (DH 4'lü - Yükseliş) ---
        let is_bullish = c3.close < c3.open && // c3 Kırmızı
            c2.close < c2.open && // c2 Kırmızı
            c1.open < c1.close && // c1 Yeşil
            c0.open < c0.close && // c0 Yeşil
            c2.low < c3.low && c1.low < c3.low && 
            c2.high < c3.open && c2.high < c0.close && 
            c1.high < c3.open && c1.high < c0.close && 
            (c0.volume + c1.volume) > (c2.volume + c3.volume);

        if is_bullish {
            println!(
                "🚀 {} -> [DH 4'lü - Yükseliş] | Durum: {} mum önce",
                symbol, candles_ago
            );
        }
    }
}
