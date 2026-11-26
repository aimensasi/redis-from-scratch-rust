use std::vec::IntoIter;

use crate::{resp::encoder::Reply, store::Store};

pub struct Get;

impl Get {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::Error("wrong number of arguments for 'get' command".into());
		};

		match store.get(key.as_str()) {
			Some(value) => Reply::Bulk(value),
			None => Reply::Null,
		}
	}
}
