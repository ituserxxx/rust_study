use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::{StreamExt, SinkExt};
use url::Url;

#[tokio::main]
async fn main() {
    // 启动 WebSocket 服务器作为异步任务运行
    tokio::spawn(async move {
        run_server().await;
    });

    // 等待 500 毫秒，确保服务器已启动
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    // 启动 WebSocket 客户端并连接到服务器
    run_client().await;
}

async fn run_server() {
    let listener = TcpListener::bind("127.0.0.1:9001").await.unwrap();
    println!("WebSocket server listening on ws://127.0.0.1:9001");
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(async move {
            let mut ws_stream = accept_async(stream).await.unwrap();
            println!("New WebSocket connection");
            while let Some(msg) = ws_stream.next().await {
                let msg = msg.unwrap();
                println!("Server received: {}", msg);
                ws_stream.send(msg).await.unwrap();
            }
        });
    }
}

async fn run_client() {
    let url = Url::parse("ws://127.0.0.1:9001").unwrap();
    let (mut ws_stream, _) = tokio_tungstenite::connect_async(url).await.unwrap();
    ws_stream.send(tungstenite::Message::Text("Hello WebSocket!".into())).await.unwrap();
    if let Some(msg) = ws_stream.next().await {
        println!("Client received: {}", msg.unwrap());
    }
}
