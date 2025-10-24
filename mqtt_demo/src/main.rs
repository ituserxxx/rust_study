use rumqttc::{MqttOptions, Client, QoS};
use std::time::Duration;

fn main() {
    // 配置 MQTT 连接参数
    let mut mqttoptions = MqttOptions::new("mqtt_demo", "broker.emqx.io", 1883);
    mqttoptions.set_keep_alive(Duration::from_secs(5));

    let (mut client, mut connection) = Client::new(mqttoptions, 10);
    client.subscribe("test/topic", QoS::AtMostOnce).unwrap();

    println!("等待消息...");
    for notification in connection.iter() {
        println!("收到: {:?}", notification);
    }
}
