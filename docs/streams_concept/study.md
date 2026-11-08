# Study plan: streams (TCP connections, buffers, framing)

Goal: understand what the `stream` in `src/main.rs` is, well enough to
picture bytes moving between `redis-cli` and my server, and to know why
reading and writing look the way they do.

Rules for this plan:
- One step per session chunk. We don't move on until I can explain the
  step back in my own words.
- Each step has a "you can picture it" check, not a quiz on terminology.
- Code only appears when the concept is already clear.

## Step 1. A connection is two pipes
- What a TCP connection actually is: two one-way byte pipes between
  two programs (client -> server, server -> client).
- The difference between the *listener* (the door) and the *stream*
  (one open conversation with one client).
- Check: draw/describe what exists after `redis-cli` connects, and
  what exists after two clients connect.

## Step 2. Bytes, not messages
- A pipe carries bytes with no boundaries. Two "sends" can arrive as
  one chunk, or one send as two chunks.
- Why this is different from an HTTP request/response I'm used to
  (HTTP hides this from me; here I'm the one who has to deal with it).
- Check: given a client that sends "PING" twice, list the possible
  ways the server might receive those 8 bytes.

## Step 3. Reading from a pipe
- What "read" means: ask for whatever is available right now, up to a
  limit. It waits if nothing is there. It returns 0 only when the
  client has hung up.
- What a buffer is: a fixed box of bytes I own, which the read fills.
  The read tells me how many bytes it put in the box.
- Check: walk through a read with a 512-byte box when the client sent
  4 bytes. What's in the box, what number comes back, what's garbage.

## Step 4. Writing to a pipe
- Writing is the mirror: hand over bytes, they go into the pipe.
- "write" may send only part; "write_all" keeps going until done.
- Why the reply must end with `\r\n` (links back to RESP).
- Check: explain what the client sees if I write "+PONG" without the
  ending.

## Step 5. Framing: turning bytes back into messages
- Since the pipe has no boundaries, the protocol must carry them.
  RESP does it two ways: a terminator (`\r\n`) or a length prefix (`$4`).
- The loop every network server runs: read into buffer -> is there a
  complete message yet? -> if yes handle it and remove it, if no read
  more.
- Check: given a buffer containing `*1\r\n$4\r\nPI`, say whether a full
  command is there and what should happen next.

## Step 6. One client at a time, and why that's a problem
- A blocking read means the server is frozen waiting on one client.
- What "the server is stuck" looks like with two redis-cli windows.
- Preview of the two ways out (a thread per client, or an event loop)
  without choosing yet.
- Check: describe what the second client experiences while the first
  one is idle.

## Step 7. Mapping all of it onto Rust
- `TcpListener` = Step 1's door. `TcpStream` = Step 1's conversation.
- `Read` and `Write` traits = Steps 3 and 4. Why the trait must be in
  scope. Why `mut` is required.
- `[u8]` byte slices vs `&str` text, and why sockets are bytes.
- Only after this step do I write the PONG stage.

## Step 8. How real Redis does it (context, not required)
- Single thread + event loop. Why Redis can afford that.
- Where tokio fits later.
