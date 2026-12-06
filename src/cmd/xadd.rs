use std::{collections::HashMap, vec::IntoIter};

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::Store,
	stream::{InvalidStreamIdErr, StreamField, StreamIdSpec},
};

pub struct Xadd;

impl Xadd {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(id)) = (args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'xadd' command");
		};

		let Ok(id) = id.parse::<StreamIdSpec>() else {
			return Reply::err("Invalid id format");
		};

		let payload = match Self::generate_payload(args) {
			Ok(n) => n,
			Err(reply) => return reply,
		};

		store
			.stream_mut_or_default(key, |stream| {
				let latest_id = stream.keys().next_back();
				let id = id.resolve(latest_id);

				match id.validate(latest_id) {
					Ok(()) => {
						stream.insert(id, payload);
						Reply::Bulk(id.to_string())
					}
					Err(InvalidStreamIdErr::NotIncreasing) => Reply::err(
						"The ID specified in XADD is equal or smaller than the target stream top item",
					),
					Err(InvalidStreamIdErr::Zero) => {
						Reply::err("The ID specified in XADD must be greater than 0-0")
					}
				}
			})
			.unwrap_or_else(|| {
				Reply::Error(
					ErrKind::WrongType,
					"Operation against a key holding the wrong kind of value.".into(),
				)
			})
	}

	fn generate_payload(args: &mut IntoIter<String>) -> Result<StreamField, Reply> {
		let mut data: StreamField = HashMap::new();
		while let Some(key_pair) = args.next() {
			let Some(val_pair) = args.next() else {
				return Err(Reply::err("wrong number of argument for 'xadd' command"));
			};

			data.insert(key_pair, val_pair);
		}

		Ok(data)
	}
}
