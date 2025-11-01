use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::time::Duration;

#[tokio::main]
async fn main() {
    // Kafka bootstrap server (matches docker-compose)
    let brokers = "localhost:9092";

    // Create a future-based producer
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", brokers)
        .create()
        .expect("Producer creation failed");

    for i in 0..5 {
        let key = format!("key-{}", i);
        let value = format!("Hello Kafka message {}", i);

        let record = FutureRecord::to("test-topic")
            .payload(&value)
            .key(&key);

        // Send message
        let delivery_status = producer.send(record, Duration::from_secs(0)).await;

        println!("Delivered: {:?}", delivery_status);
    }
}
