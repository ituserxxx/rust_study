use once_cell::sync::Lazy;
use rumqttc::{Client, Event, MqttOptions, Packet, QoS};
use serde_json::Value;
use std::sync::Mutex;
use std::time::Duration;
static GLOBAL_CLIENT: Lazy<Mutex<Option<Client>>> = Lazy::new(|| Mutex::new(None));

#[warn(dead_code)]
fn main() {
    // 配置 MQTT 连接参数
    let mut mqttoptions = MqttOptions::new("mqtt_demo", "broker.emqx.io", 1883);
    mqttoptions.set_keep_alive(Duration::from_secs(5));

    let (mut client, mut connection) = Client::new(mqttoptions, 10);
    client.subscribe("test/topic", QoS::AtMostOnce).unwrap();
    // 设置全局 client
    {
        let mut global = GLOBAL_CLIENT.lock().unwrap();
        *global = Some(client);
    }

    println!("等待消息...");
    for notification in connection.iter() {
        if let Ok(Event::Incoming(Packet::Publish(p))) = notification {
            let json_data = p.payload;
            let parsed_json: Value =
                serde_json::from_slice(&json_data).expect("Failed to parse JSON");
            println!("收到: {}", parsed_json);
        } else {
            println!("收到: {:?}", notification);
        }
    }
}

// 全局推送消息函数

fn push_msg(topic: &str, payload: &str) {
    let mut global = GLOBAL_CLIENT.lock().unwrap();
    if let Some(client) = global.as_mut() {
        client
            .publish(topic, QoS::AtMostOnce, false, payload)
            .unwrap();
    } else {
        println!("Client not initialized");
    }
}
