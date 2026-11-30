use std::vec::IntoIter;

use crate::{resp::encoder::Reply, store::Store};

pub struct LPop;

impl LPop {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'llen' command");
		};

		store
			.list_mut(&key, |items| match items.pop_front() {
				Some(value) => Reply::Bulk(value.into_string()),
				None => return Reply::Null,
			})
			.unwrap_or(Reply::Null)
	}
}
