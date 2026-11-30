use std::vec::IntoIter;

use crate::{resp::encoder::Reply, store::Store};

pub struct Len;

impl Len {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'llen' command");
		};

		store
			.list(&key, |items| Reply::Int(items.len()))
			.unwrap_or(Reply::Int(0))
	}
}
