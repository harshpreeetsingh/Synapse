# Synapse

A durable local mailbox for agents that speak JSON.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- send planner reviewer '{"task":"audit","ref":"A4"}'
cargo run -- read reviewer
cargo run -- ack reviewer 1
```

Share one working directory between trusted processes. Each read returns up to 50 pending messages in order. Acknowledge after processing. SQLite transactions protect writes and IDs allow deduplication. One consumer per inbox. Names are routing labels with no authentication. Keep the database private.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
