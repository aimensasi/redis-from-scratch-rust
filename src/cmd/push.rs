use std::{fmt, vec::IntoIter};

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::Store,
};

pub enum PushSide {
	Left,
	Right,
}

pub struct Push;

impl Push {
	pub fn run(store: &Store, args: &mut IntoIter<String>, direction: PushSide) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err(format!(
				"wrong number of arguments for '{}' command",
				direction,
			));
		};

		let values: Vec<String> = args.collect();

		if values.is_empty() {
			return Reply::err(format!(
				"wrong number of arguments for '{}' command",
				direction,
			));
		}

		store
			.list_mut_or_default(key, |items| {
				match direction {
					PushSide::Left => {
						items.reserve(values.len());
						values
							.into_iter()
							.for_each(|value| items.push_front(value.into_boxed_str()))
					}
					PushSide::Right => items.extend(values.into_iter().map(String::into_boxed_str)),
				}

				Reply::Int(items.len())
			})
			.unwrap_or_else(|| Reply::Error(ErrKind::WrongType, "key is not a list".into()))
	}
}

impl fmt::Display for PushSide {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		match self {
			PushSide::Left => f.write_str("lpush"),
			PushSide::Right => f.write_str("rpush"),
		}
	}
}
