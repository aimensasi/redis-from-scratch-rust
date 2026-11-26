# Known issues

Things that work well enough to pass the stages so far, but aren't correct yet.

## Server (`src/server.rs`)

- **No limit on connections.** Every client gets its own thread, with no
  upper bound. Enough clients at once would exhaust memory or the OS thread
  limit. A cap on concurrent connections (for example a counter shared
  between threads, built from `Mutex` and `Condvar`) would fix it.

## Parser (`src/resp/parser.rs`)

- **Bulk strings must be valid UTF-8.** Real bulk strings can hold any bytes,
  like an image. Returning `&[u8]` instead of `&str` would fix it.
- **No size limits.** A huge length like `$99999999999999999999` can overflow
  `usize` when added to a position, which panics in a debug build. A client
  that never sends `\r\n` makes the bag grow forever. Real Redis caps bulk
  strings at 512 MB and rejects anything larger.
- **Error messages can contain client bytes.** Messages like "Unable to parse
  number ..." include the client's input, and they're sent back inside a
  `-ERR` simple string, which can't contain `\r\n`. Keep client bytes out of
  the messages, or strip `\r` and `\n` from them.
- **Parser helpers are `pub` only for the tests.** The tests live in `tests/`,
  which can only reach `pub` items. Switching the helpers to `pub(crate)` would
  mean moving those tests inside the `resp` module.

## Fixed

- Empty array crashing the connection's thread: `Command::run` handles a
  command with no arguments.
- Pipelined commands not getting replies: `read_command` checks the bag for a
  complete command before reading again.
- `bag[0]` panicking in `parse_command`: an empty bag is treated as
  incomplete.
