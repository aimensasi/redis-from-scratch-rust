use std::vec::IntoIter;

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::Store,
};

pub struct LRange;

impl LRange {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(start), Some(stop)) = (args.next(), args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'rpush' command");
		};

		let (Ok(start), Ok(stop)) = (start.parse::<i64>(), stop.parse::<i64>()) else {
			return Reply::err("value is not an integer or out of range,");
		};

		let handler = store.read_list(key.as_str(), |items| {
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
				items[start..end]
					.iter()
					.map(|item| Reply::Bulk(item.clone()))
					.collect(),
			)
		});

		handler.unwrap_or_else(Self::empty)
	}

	fn empty() -> Reply {
		Reply::Array(Vec::new())
	}
}
