use rdkafka::config::ClientConfig;
use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::message::Message;
use rdkafka::util::get_rdkafka_version;

#[tokio::main]
async fn main() {
    let (version_n, version_s) = get_rdkafka_version();
    println!("rd_kafka version: 0x{:08x}, {}", version_n, version_s);

    let consumer: StreamConsumer = ClientConfig::new()
        .set("group.id", "console-consumer-99996")
        .set("bootstrap.servers", "localhost:9092")
        .set("enable.partition.eof", "false")
        .set("auto.offset.reset", "earliest")
        .create()
        .expect("Consumer creation failed");

    consumer
        .subscribe(&["test-topic"])
        .expect("Can't subscribe to topic");

    println!("Listening for messages on 'test-topic'...");

    loop {
        match consumer.recv().await {
            Err(e) => eprintln!("Kafka error: {}", e),
            Ok(msg) => {
                if let Some(payload) = msg.payload_view::<str>() {
                    println!(
                        "Received message: key={:?}, payload='{}'",
                        msg.key(),
                        payload.unwrap_or("<no payload>")
                    );
                }
            }
        }
    }
}
