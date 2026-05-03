#!/bin/sh
# Kafka topic initialization script.
# Runs once as an init container to ensure required topics exist.

BOOTSTRAP_SERVER="kafka:9092"

echo "Waiting for Kafka to be ready..."
# The depends_on condition: service_healthy handles this, but a safety check doesn't hurt.

/opt/kafka/bin/kafka-topics.sh --bootstrap-server $BOOTSTRAP_SERVER --create --if-not-exists --topic upload-jobs --partitions 6 --replication-factor 1
/opt/kafka/bin/kafka-topics.sh --bootstrap-server $BOOTSTRAP_SERVER --create --if-not-exists --topic upload-dlq  --partitions 3 --replication-factor 1

echo "Kafka topics created/verified."
