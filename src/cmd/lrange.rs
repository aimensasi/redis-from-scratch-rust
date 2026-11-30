use std::{collections::VecDeque, vec::IntoIter};

use crate::{resp::encoder::Reply, store::Store};

pub struct LRange;

impl LRange {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(start), Some(stop)) = (args.next(), args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'rpush' command");
		};

		let (Ok(start), Ok(stop)) = (start.parse::<i64>(), stop.parse::<i64>()) else {
			return Reply::err("value is not an integer or out of range,");
		};

		store
			.list(&key, |items| Self::handle(items, start, stop))
			.unwrap_or_else(Self::empty)
	}

	fn handle(items: &VecDeque<Box<str>>, start: i64, stop: i64) -> Reply {
		let list_size = items.len();
		let len = list_size as i64;

		let start = if start < 0 {
			(start + len).max(0)
		} else {
			start
		};

		let stop = if stop < 0 { stop + len } else { stop };

		if stop < 0 {
			return Self::empty();
		}

		let start = start as usize;
		let stop = stop as usize;

		if start >= list_size || start > stop {
			return Self::empty();
		}

		let end = stop.saturating_add(1).min(list_size);

		Reply::Array(
			items
				.range(start..end)
				.map(|item| Reply::Bulk(item.to_string()))
				.collect(),
		)
	}

	fn empty() -> Reply {
		Reply::Array(Vec::new())
	}
}
