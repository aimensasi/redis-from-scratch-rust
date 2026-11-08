# Concepts

## RESP (REdis Serialization Protocol)

Every RESP message starts with one type byte, then the payload, terminated by `\r\n` (CRLF).

| Prefix | Type                          | Example                    |
|--------|-------------------------------|----------------------------|
| `+`    | Simple string                 | `+PONG\r\n`                |
| `-`    | Error                         | `-ERR unknown command\r\n` |
| `:`    | Integer                       | `:42\r\n`                  |
| `$`    | Bulk string (length-prefixed) | `$5\r\nAlice\r\n`          |
| `*`    | Array                         | `*2\r\n$4\r\nPING\r\n...`  |

- Simple strings cannot contain CRLF, so real values use bulk strings: `$<len>\r\n<bytes>\r\n`. The length tells the reader exactly how many bytes to consume, which makes parsing fast and binary-safe.
- A client command is sent as an array of bulk strings. `redis-cli ping` sends `*1\r\n$4\r\nPING\r\n`, not the bare text `PING`.
