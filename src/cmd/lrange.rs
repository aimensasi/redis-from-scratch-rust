use std::vec::IntoIter;

use crate::{resp::encoder::Reply, store::Store};

pub struct LRange;

impl LRange {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(start), Some(stop)) = (args.next(), args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'rpush' command");
		};

		let (Ok(start_int), Ok(stop_int)) = (start.parse::<usize>(), stop.parse::<usize>()) else {
			return Self::empty();
		};

		let handler = store.read_list(key.as_str(), |items| {
			let list_size = items.len();

			if start_int >= list_size || start_int > stop_int {
				return Self::empty();
			}

			let end = stop_int.saturating_add(1).min(list_size);

			Reply::Array(
				items[start_int..end]
					.iter()
					.map(|item| Reply::Bulk(item.clone()))
					.collect(),
			)
		});

		handler.unwrap_or(Self::empty())
	}

	fn empty() -> Reply {
		Reply::Array(Vec::new())
	}
}
