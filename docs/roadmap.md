# Learning roadmap

Decided 2026-12-19, after finishing Redis Streams. Goal: learn Rust by building
interesting things, with breadth across networking, storage and languages.

## Order

| # | Project | Notes |
|---|---|---|
| 1 | **Redis: Replication** | Finish Redis here, on std threads. RDB Persistence (6 stages) is optional afterwards. The other extensions are low priority. See [stages.md](stages.md). |
| 2 | **PostgreSQL-style database** (custom path) | Replaces the CodeCrafters SQLite challenge. Claude writes the stages and tests, Aimen implements. Plan below. |
| 3 | **Interpreter or Inference Engine** | Not decided yet. Interpreter (84 stages) teaches the hard parts of ownership; Inference Engine (11 stages) is CPU-bound numeric work. |
| 4 | **Kafka** | The Tokio / async project. |
| 5 | **Git** | 7 stages, about a weekend. Can move up as a break between long projects. |

Later idea: an OS kernel, using Philipp Oppermann's *Writing an OS in Rust* as
the spine, with custom extension stages after it.

## PostgreSQL path (draft)

A read-and-write database, scoped like the CodeCrafters SQLite challenge:
small stages that each produce one visible result.

| Phase | What to build | What it teaches |
|---|---|---|
| 1. Pages | 8KB slotted pages modelled on Postgres: header, line pointers, tuples | How a row sits on disk |
| 2. Heap | Insert and scan rows across pages; a small catalog of tables | Table storage, free space |
| 3. SQL | Parser and executor for `CREATE TABLE`, `INSERT`, `SELECT … WHERE` | Parsing, query execution |
| 4. Wire protocol | Speak the Postgres protocol so the real `psql` connects | Real Postgres becomes the answer key for tests |
| 5. B-tree index | Lookups, then inserts with page splits | What the SQLite challenge leaves out |
| 6. WAL | Write-ahead log and crash recovery | Durability |
| 7. MVCC | `xmin`/`xmax` on tuples, snapshots, `BEGIN`/`COMMIT`, vacuum | Why Postgres never overwrites a row |
| 8. Wraparound | Reproduce TXID wraparound, implement freezing, then design a better solution | The finale |

Design choices:

- **Postgres-shaped, not byte-compatible.** Pages follow Postgres's layout
  ideas, with a simplified catalog of our own. No TOAST, no system catalogs.
- **Configurable transaction ID width.** Postgres uses 32 bits. Setting it to
  8 or 16 bits in a test triggers wraparound in under a second.
- **Testing.** Phases 1–3 use tests Claude writes (for example a tool that
  dumps a page). From phase 4, the same SQL runs against real Postgres and the
  output is compared.

Next step when Redis Replication is done: Claude writes the full stage map,
plus the descriptions and tests for phase 1. Later phases get written as they
come up, so they can follow the design that emerges.
