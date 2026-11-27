# Ownership

To study after the Redis project is finished, before starting a new one.

For now I'm picking between owned and borrowed types partly by guessing, and fixing what the compiler complains about. That's enough to keep moving. Once the project is done, come back here and work through ownership and borrowing properly (Rust Book chapter 4), using the errors I hit in this project as examples.

## Errors to recheck

### Moving out of a borrowed value in a `match` (`Store::rpush`)

```rust
let Some(list) = data.get_mut(key) else { ... };   // list: &mut Data, a borrow into the map

match list.value {
	Value::List(mut items) => { items.push(value); }   // error
	_ => {}
}
```

```
cannot move out of `list.value` as enum variant `List` which is behind a mutable reference
```

What I was told: a pattern like `Value::List(items)` *moves* the `Vec` out of the value into `items`. `list` is only a borrow of the entry in the map, so I'm not allowed to take things out of it. Even if I could, I'd be pushing onto a `Vec` that's no longer in the map.

The fix was to match on a borrow: `match &mut list.value { Value::List(items) => ... }`. Then `items` is a `&mut Vec<String>` pointing inside the map, and `push` changes the map's list.

Question to answer when I come back: why does `match` move by default, and how does matching on `&` or `&mut` change what the pattern's names become? (Rust Book chapter 18, and "match ergonomics".)
