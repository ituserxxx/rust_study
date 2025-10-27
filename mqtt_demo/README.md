

```
  let mut mqttoptions = MqttOptions::new("mqtt_demo", "broker.emqx.io", 1883);
    mqttoptions.set_keep_alive(Duration::from_secs(5));

    let (mut client, mut connection) = Client::new(mqttoptions, 10);
    client.subscribe("test/topic", QoS::AtMostOnce).unwrap();

```