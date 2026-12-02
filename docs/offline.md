# Working offline

Everything below works with no internet connection.

## What's installed

All of it lives in `~/Sites/CodeCrafter/`:

| Path | What it is |
|---|---|
| `cc-test` | Helper script that runs the tests (use this) |
| `redis-tester/` | The official CodeCrafters Redis tester, already built (`dist/main.out`) |
| `build-your-own-redis/` | The course itself: every stage's instructions in `stage_descriptions/` |
| `codecrafters-redis-rust/` | This project. Its crates are cached, so `cargo build --offline` works |

## Running tests

Run these from `~/Sites/CodeCrafter`:

```sh
cd ~/Sites/CodeCrafter

./cc-test list lists        # list the stages of an extension, with their slugs
./cc-test show ec3          # read a stage's instructions (q to quit)
./cc-test run ec3           # run one stage
./cc-test upto ec3          # run base stages + Lists up to ec3 (like --previous)
```

`run` builds the project with `cargo build --release --offline` first, then
starts the tester, which runs `your_program.sh` exactly like the online run.

### Your next stages

| Slug | Stage |
|---|---|
| `ec3` | Lists 10: Blocking retrieval (BLPOP) |
| `xj7` | Lists 11: Blocking retrieval with timeout |

All stages after this, with their slugs: [`docs/stages.md`](stages.md).

Other extensions: `./cc-test list streams`, `./cc-test list transactions`, ...
(run `ls ~/Sites/CodeCrafter/build-your-own-redis/stage_descriptions` for all prefixes).

### Back online

Local runs aren't recorded on codecrafters.io. When you have a connection
again, run `codecrafters submit` to mark the stages as done.

## Docs

| Command | Opens |
|---|---|
| `rustup doc --book` | The Rust Book |
| `rustup doc --std` | Standard library API docs (`VecDeque`, `mpsc`, `Mutex`, ...) |
| `rustup doc std::sync::mpsc` | Jump straight to one module |
| `rustup doc --rust-by-example` | Rust by Example (short runnable examples) |
| `cargo doc --open` | Docs for this project and its dependencies |

All of these open local HTML files in the browser; no connection needed.

## If something breaks

- **`cargo build --offline` complains about a missing crate**: you added a new
  dependency while offline. Crates can't be downloaded without a connection;
  remove it or wait until you're online.
- **`cc-test: unknown stage slug`**: check the slug with `./cc-test list`.
- **The tester hangs**: a stage waits for a reply your server never sends
  (likely in BLPOP). Ctrl+C stops it.
