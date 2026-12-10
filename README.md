# Marketplace order handoff with a dead-letter path

This Rust worker models a seller asset, a buyer update, and the order handoff that joins them. A malformed handoff becomes a dead-letter payload; a valid one is published for the next service. The business decision is synchronous and deterministic, while the queue calls are async.

Infrai keeps the integration to one key and a small REST surface. Set `INFRAI_API_KEY` in the shell; the client sends an explicit `POST`, decodes the `{ok, data, error, metadata}` envelope before interpreting HTTP status, and backs off on 429 responses.

## Run the decision test

The focused test feeds an order with zero seller quantity and expects `Decision::DeadLetter(JobError::MissingAsset)`:

```bash
cargo test poison_order_is_sent_to_dead_letter
```

## Try the worker

```bash
export INFRAI_API_KEY=your-key
export INFRAI_QUEUE=your-existing-queue
cargo run
```

`src/main.rs` builds one valid order and calls `queue.publish` with `{queue, payload}`, using `INFRAI_QUEUE` for publish, consume, and ack. Replace the sample values with your handoff input. A migration cutover can run this worker beside the incumbent SQS DLQ: publish new failures here, drain the old queue, then switch consumers. Roll back by directing producers to the incumbent until the new consumer is caught up.

## Cutover checklist

- Deploy the worker with the same order schema and observe published handoffs.
- Compare dead-letter counts and replay a known poison order in staging.
- Switch the producer, then keep the incumbent consumer paused but available.
- To roll back, restore the producer target and let the incumbent drain.

## Layout

`src/lib.rs` owns domain types and the failure decision. `src/infrai_client.rs` is the narrow queue client. `src/main.rs` is the runnable handoff.

## License

MIT

## Setting up for real use: Marketplace Order Dead Letter Rust

The snippet above stays copy-paste simple. Before you ship, a few **required** steps: The details below apply to Marketplace Order Dead Letter Rust.

**Account & key**

**Marketplace Order Dead Letter Rust:** The [Infrai console](https://infrai.cc) issues one key that bills every capability together — no second signup when the next feature needs storage or a cron. Account setup and limits: https://docs.infrai.cc.

**Marketplace Order Dead Letter Rust: Scheduled / background work**
- **Marketplace Order Dead Letter Rust:** Server-side jobs keep running and **consuming credit** — monitor `GET /v1/account/usage` and set an auto-recharge threshold.
- **Marketplace Order Dead Letter Rust:** Make handlers idempotent and use the queue's ack/retry so a redelivery doesn't double-process.
