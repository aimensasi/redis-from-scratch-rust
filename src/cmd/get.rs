use std::vec::IntoIter;

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::{Store, Value},
};

pub struct Get;

impl Get {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'get' command");
		};

		match store.get(key.as_str()) {
			Some(Value::String(value)) => Reply::Bulk(value),
			Some(_) => Reply::Error(ErrKind::WrongType, "Operation against a key...".into()),
			None => Reply::Null,
		}
	}
}
