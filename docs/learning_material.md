# Learning material

## Rust Atomics and Locks, by Mara Bos

https://marabos.nl/atomics/ (free to read online)

**Why it's here:** added while designing `BLPOP`. Several clients can wait on the same list, and the one that has waited longest must get the item first. That needs threads to coordinate: a waiting thread has to sleep until another thread wakes it, and in the right order. I didn't know the tools for this yet, so this book is the place to learn them properly.

**What it covers that applies to this project:**

- **Mutexes** (chapter 1 and 9): how `Mutex` works and how to build one. This is what protects the shared `Store`.
- **Condition variables** (chapters 1 and 9): `Condvar`, which lets a thread sleep until another thread signals that something changed. It's one way to make `BLPOP` wait without a busy loop, and it explains why a `Condvar` on its own doesn't decide *which* waiting thread wakes up.
- **Channels** (chapter 5): building a channel step by step. This is the tool behind the `BLPOP` design: each waiting client gets its own channel, and a push hands the item to the waiter at the front of the queue.
- **Arc and shared ownership** (chapters 1 and 6): how `Arc` works inside, which is what lets every connection share the `Store`.

Read after the Redis project, alongside `docs/ownership.md`.
