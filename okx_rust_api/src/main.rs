use crate::base64;
use crate::hmac;
use crate::sha2;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio_tungstenite::connect_async;
use futures_util::{StreamExt, SinkExt};
use serde_json::json;

type HmacSha256 = Hmac<Sha256>;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = "your_api_key";
    let secret_key = "your_secret_key";
    let passphrase = "your_passphrase";

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs_f64()
        .to_string();

    let method = "GET";
    let request_path = "/api/v5/account/balance";
    let prehash = format!("{}{}{}", timestamp, method, request_path);

    let mut mac = HmacSha256::new_from_slice(secret_key.as_bytes())?;
    mac.update(prehash.as_bytes());
    let signature = base64::encode(mac.finalize().into_bytes());

    let client = Client::new();
    let res = client
        .get("https://www.okx.com/api/v5/account/balance")
        .header("OK-ACCESS-KEY", api_key)
        .header("OK-ACCESS-SIGN", signature)
        .header("OK-ACCESS-TIMESTAMP", timestamp)
        .header("OK-ACCESS-PASSPHRASE", passphrase)
        .send()
        .await?;

    println!("{}", res.text().await?);

    // WebSocket 示例
    let url = "wss://ws.okx.com:8443/ws/v5/public";
    let (mut ws_stream, _) = connect_async(url).await.expect("Failed to connect");

    // 订阅频道
    let subscribe_msg = json!({
        "op": "subscribe",
        "args": [{
            "channel": "tickers",
            "instId": "BTC-USDT"
        }]
    });
    ws_stream.send(tungstenite::Message::Text(subscribe_msg.to_string())).await.unwrap();

    // 处理消息
    while let Some(msg) = ws_stream.next().await {
        println!("Received: {}", msg.unwrap());
    }

    Ok(())
}
