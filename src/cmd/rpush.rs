use std::vec::IntoIter;

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::Store,
};

pub struct RPush;

impl RPush {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(value)) = (args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'rpush' command");
		};

		match store.rpush(key, value) {
			Some(len) => Reply::Int(len),
			None => Reply::Error(ErrKind::WrongType, "key is not a list".into()),
		}
	}
}
