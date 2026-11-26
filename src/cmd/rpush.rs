use std::vec::IntoIter;

use crate::{
	resp::encoder::Reply,
	store::{Store, Value},
};

pub struct RPush;

impl RPush {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(value)) = (args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'rpush' command");
		};

		let list = vec![value];
		let len = list.len();

		store.set(key, Value::List(list), None);
		Reply::Int(len)
	}
}
