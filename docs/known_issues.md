# Known issues

Things that work well enough to pass the stages so far, but aren't correct yet.

## Connection loop (`src/main.rs`)

- **Empty array crashes the connection's thread.** `*0\r\n` parses as a valid,
  empty command, then `list[0]` panics. Use `list.first()` and ignore an empty
  command, which is what real Redis does.
- **Pipelined commands don't get replies.** Only one command is parsed per
  read. If a client sends two commands in one burst, the second stays in the
  bag until the client sends something else. After draining a command, keep
  parsing until the parser returns `InComplete`, and only then read again.

## Parser (`src/parser.rs`)

- **`bag[0]` in `parse_command` can panic.** Safe today because the bag always
  has new bytes when it's called. It will panic once the pipelining loop above
  exists, since the bag can be empty after a drain. Use `bag.get(0)` and return
  `InComplete` for `None`.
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
- **Parser helpers are `pub` only for the tests.** Switch them to `pub(crate)`
  when the parser is split into a module folder.
