use std::vec::IntoIter;

use crate::{resp::encoder::Reply, store::Store};

pub struct TypeCmd;

impl TypeCmd {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'type' command");
		};

		match store.get_stored_type(key.as_str()) {
			Some(value) => Reply::Simple(value),
			None => Reply::Simple("none".into()),
		}
	}
}
