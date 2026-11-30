use std::vec::IntoIter;

use crate::{resp::encoder::Reply, store::Store};

pub struct LPop;

impl LPop {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'llen' command");
		};

		let Ok(count) = args.next().map(|val| val.parse::<usize>()).transpose() else {
			return Reply::err("wrong type for 'llen' command size");
		};

		store
			.list_mut(&key, |items| match count {
				Some(count) => Reply::Array(
					items
						.drain(..count.min(items.len()))
						.map(|item| Reply::Bulk(item.into_string()))
						.collect(),
				),
				None => items
					.pop_front()
					.map(|item| Reply::Bulk(item.into_string()))
					.unwrap_or(Reply::Null),
			})
			.unwrap_or(Reply::Null)
	}
}
