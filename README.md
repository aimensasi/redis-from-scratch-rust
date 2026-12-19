[![progress-banner](https://backend.codecrafters.io/progress/redis/63971fed-5380-484e-9993-e392cca74322)](https://app.codecrafters.io/users/aimensasi?r=2qF)

# Redis from scratch, in Rust

A Redis-compatible server written from scratch in Rust, built while working
through the CodeCrafters
["Build Your Own Redis"](https://codecrafters.io/challenges/redis) challenge.
It speaks the real Redis protocol, so `redis-cli` and other Redis clients can
talk to it.

This is a learning project: my first Rust codebase, written by hand to learn
the language by building something real.

## What works

| Area | Commands | Notes |
|---|---|---|
| Basics | `PING`, `ECHO`, `TYPE` | |
| Strings | `SET`, `GET` | Expiry with `EX` (seconds) and `PX` (milliseconds) |
| Lists | `RPUSH`, `LPUSH`, `LRANGE`, `LLEN`, `LPOP`, `BLPOP` | `BLPOP` blocks with an optional timeout |
| Streams | `XADD`, `XRANGE`, `XREAD` | Auto-generated IDs (`*`, `ms-*`), `-` / `+` ranges, multiple streams, `BLOCK` and `$` |

## How it's built

- **RESP parser and encoder** written by hand (`src/resp`).
- **One thread per connection**, using only the standard library. No async
  runtime: the goal was to understand threads, locks and channels first.
- **A shared store** behind `Arc<Mutex<..>>` (`src/store`). Commands hand the
  store a closure, so the lock is never held longer than one operation.
- **Blocking commands** use channels:
  - `BLPOP` is a *hand-off*: a push pops the value and sends it straight to the
    first waiting client.
  - `XREAD BLOCK` is a *wake-up*: `XADD` signals every reader waiting on that
    stream, and each one re-reads from its own ID.
- **Streams** are a `BTreeMap` keyed by entry ID, which keeps entries sorted
  and makes range queries cheap (`src/stream.rs`).

## Running it

Needs a recent Rust toolchain (edition 2024).

```sh
cargo run --release      # listens on 127.0.0.1:6379
```

Then, from another terminal:

```sh
redis-cli PING
redis-cli SET greeting hello PX 5000
redis-cli XADD events '*' temperature 36
redis-cli XREAD BLOCK 1000 STREAMS events '$'
```

## Layout

```
src/
  main.rs         entry point
  server.rs       TCP listener, one thread per connection
  connection.rs   reads requests, writes replies
  resp/           protocol parser and encoder
  cmd/            one file per command
  store/          shared state, entries, blocked-client registry
  stream.rs       stream IDs and the stream data model
docs/             notes written along the way
```

## What's next

Replication (leader and follower), then on to other projects. The plan is in
[docs/roadmap.md](docs/roadmap.md).
