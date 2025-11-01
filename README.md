To run this:
* Open 3 terminals
* 1st Terminal - In the root directory where the docker-compose.yml file resides, run:
```
sudo docker compose up -d
```
* 2nd Terminal - navigate to kafka-producer directory and run:
```
cargo run
```

* 3rd Terminal - navigate to kafka-consumer directory and run:
```
cargo run
```
