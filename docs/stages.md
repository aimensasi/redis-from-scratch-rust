# Stages roadmap

Every CodeCrafters Redis stage after the base stages, in the course's order.
Each stage's full instructions are available offline:

```sh
cd ~/Sites/CodeCrafter
./cc-test show <slug>    # read the stage
./cc-test run <slug>     # test just that stage
./cc-test upto <slug>    # test base stages + this extension up to <slug>
```

`upto` only re-runs the base stages and the extension the slug belongs to
(e.g. `upto cf6` runs base + Streams 01-02, not Lists).

Extensions are independent, so the order below is the course's suggestion,
not a requirement. The one exception: **Optimistic Locking builds on
Transactions** (`WATCH` works together with `MULTI`/`EXEC`).

Mark a stage done by changing its first column to ✅.

**Next up:** Replication (section 5). Streams is complete. What comes after Redis is in [roadmap.md](roadmap.md).

## 1. Lists

| ✅ | # | Slug | Stage |
|---|---|---|---|
| ✅ | 01 | `mh6` | Create a list |
| ✅ | 02 | `tn7` | Append an element |
| ✅ | 03 | `lx4` | Append multiple elements |
| ✅ | 04 | `sf6` | List elements (positive indexes) |
| ✅ | 05 | `ri1` | List elements (negative indexes) |
| ✅ | 06 | `gu5` | Prepend elements |
| ✅ | 07 | `fv6` | Query list length |
| ✅ | 08 | `ef1` | Remove an element |
| ✅ | 09 | `jp1` | Remove multiple elements |
|    | 10 | `ec3` | Blocking retrieval |
|    | 11 | `xj7` | Blocking retrieval with timeout |

## 2. Streams

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `cc3` | The TYPE command |
|    | 02 | `cf6` | Create a stream |
|    | 03 | `hq8` | Validating entry IDs |
|    | 04 | `yh3` | Partially auto-generated IDs |
|    | 05 | `xu6` | Fully auto-generated IDs |
|    | 06 | `zx1` | Query entries from stream |
|    | 07 | `yp1` | Query with - |
|    | 08 | `fs1` | Query with + |
|    | 09 | `um0` | Query single stream using XREAD |
|    | 10 | `ru9` | Query multiple streams using XREAD |
|    | 11 | `bs1` | Blocking reads |
|    | 12 | `hw1` | Blocking reads without timeout |
|    | 13 | `xu1` | Blocking reads using $ |

## 3. Transactions

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `si4` | The INCR command (1/3) |
|    | 02 | `lz8` | The INCR command (2/3) |
|    | 03 | `mk1` | The INCR command (3/3) |
|    | 04 | `pn0` | The MULTI command |
|    | 05 | `lo4` | The EXEC command |
|    | 06 | `we1` | Empty transaction |
|    | 07 | `rs9` | Queueing commands |
|    | 08 | `fy6` | Executing a transaction |
|    | 09 | `rl9` | The DISCARD command |
|    | 10 | `sg9` | Failures within transactions |
|    | 11 | `jf8` | Multiple transactions |

## 4. Optimistic Locking

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `jb7` | The WATCH command |
|    | 02 | `jq9` | WATCH inside transaction |
|    | 03 | `mh8` | Tracking key modifications |
|    | 04 | `fp0` | Watching multiple keys |
|    | 05 | `uo9` | Watching missing keys |
|    | 06 | `bn1` | The UNWATCH command |
|    | 07 | `fn4` | Unwatch on EXEC |
|    | 08 | `hq1` | Unwatch on DISCARD |

## 5. Replication

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `bw1` | Configure listening port |
|    | 02 | `ye5` | The INFO command |
|    | 03 | `hc6` | The INFO command on a replica |
|    | 04 | `xc1` | Initial replication ID and offset |
|    | 05 | `gl7` | Send handshake (1/3) |
|    | 06 | `eh4` | Send handshake (2/3) |
|    | 07 | `ju6` | Send handshake (3/3) |
|    | 08 | `fj0` | Receive handshake (1/2) |
|    | 09 | `vm3` | Receive handshake (2/2) |
|    | 10 | `cf8` | Empty RDB transfer |
|    | 11 | `zn8` | Single-replica propagation |
|    | 12 | `hd5` | Multi-replica propagation |
|    | 13 | `yg4` | Command processing |
|    | 14 | `xv6` | ACKs with no commands |
|    | 15 | `yd3` | ACKs with commands |
|    | 16 | `my8` | WAIT with no replicas |
|    | 17 | `tu8` | WAIT with no commands |
|    | 18 | `na2` | WAIT with multiple commands |

## 6. RDB Persistence

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `zg5` | RDB file config |
|    | 02 | `jz6` | Read a key |
|    | 03 | `gc6` | Read a string value |
|    | 04 | `jw4` | Read multiple keys |
|    | 05 | `dq3` | Read multiple string values |
|    | 06 | `sm4` | Read value with expiry |

## 7. AOF Persistence

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `uj3` | Default AOF options |
|    | 02 | `vd9` | AOF options from flags |
|    | 03 | `fm0` | Create append-only directory |
|    | 04 | `dw4` | Create append-only file |
|    | 05 | `pb9` | Create manifest file |
|    | 06 | `dc8` | Write a single command |
|    | 07 | `fi1` | Write multiple commands |
|    | 08 | `ep6` | Filter write commands |
|    | 09 | `xz2` | Replay a single command |
|    | 10 | `kn2` | Replay multiple commands |

## 8. Pub/Sub

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `mx3` | Subscribe to a channel |
|    | 02 | `zc8` | Subscribe to multiple channels |
|    | 03 | `aw8` | Enter subscribed mode |
|    | 04 | `lf1` | PING in subscribed mode |
|    | 05 | `hf2` | Publish a message |
|    | 06 | `dn4` | Deliver messages |
|    | 07 | `ze9` | Unsubscribe |

## 9. Sorted Sets

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `ct1` | Create a sorted set |
|    | 02 | `hf1` | Add members |
|    | 03 | `lg6` | Retrieve member rank |
|    | 04 | `ic1` | List sorted set members |
|    | 05 | `bj4` | ZRANGE with negative indexes |
|    | 06 | `kn4` | Count sorted set members |
|    | 07 | `gd7` | Retrieve member score |
|    | 08 | `sq7` | Remove a member |

## 10. Bitmaps

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `bq9` | Create a bitmap |
|    | 02 | `qj1` | Retrieve a bit |
|    | 03 | `yj2` | Read a string as bits |
|    | 04 | `pk5` | Read bits as a string |
|    | 05 | `yf6` | Grow a bitmap |
|    | 06 | `nx3` | Count set bits |
|    | 07 | `hv4` | AND two bitmaps |
|    | 08 | `dk2` | AND bitmaps of different lengths |
|    | 09 | `fr8` | OR two bitmaps |

## 11. Geospatial Commands

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `zt4` | Respond to GEOADD |
|    | 02 | `ck3` | Validate coordinates |
|    | 03 | `tn5` | Store a location |
|    | 04 | `cr3` | Calculate location score |
|    | 05 | `xg4` | Respond to GEOPOS |
|    | 06 | `hb5` | Decode coordinates |
|    | 07 | `ek6` | Calculate distance |
|    | 08 | `rm9` | Search within radius |

## 12. Authentication

| ✅ | # | Slug | Stage |
|---|---|---|---|
|    | 01 | `jn4` | Respond to ACL WHOAMI |
|    | 02 | `gx8` | Respond to ACL GETUSER |
|    | 03 | `ql6` | The nopass flag |
|    | 04 | `pl7` | The passwords property |
|    | 05 | `uv9` | Setting default user password |
|    | 06 | `hz3` | The AUTH command |
|    | 07 | `nm2` | Enforce authentication |
|    | 08 | `ws7` | Authenticate using AUTH |
