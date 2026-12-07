use std::{collections::HashMap, vec::IntoIter};

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::Store,
	stream::{InvalidStreamIdErr, StreamField, StreamId, StreamQueryIdSpec},
};

pub struct XRange;

enum XrangeList {
	Str(String),
	List(Vec<String>),
}

impl XRange {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(start), Some(end)) = (args.next(), args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'xadd' command");
		};

		let (Ok(start), Ok(end)) = (
			start.parse::<StreamQueryIdSpec>(),
			end.parse::<StreamQueryIdSpec>(),
		) else {
			return Reply::err("Invalid id format");
		};

		store
			.stream(&key, |stream| {
				let start = match start {
					StreamQueryIdSpec::Exact(id) => id,
					StreamQueryIdSpec::AutoSeq(t) => StreamId::new(t, 0),
				};

				let end = match end {
					StreamQueryIdSpec::Exact(id) => id,
					StreamQueryIdSpec::AutoSeq(t) => StreamId::new(t, u64::MAX),
				};

				let range = stream.range(start..=end);
				Reply::Array(range.map(Self::entry_reply).collect())
			})
			.unwrap_or_else(|| {
				Reply::Error(
					ErrKind::WrongType,
					"Operation against a key holding the wrong kind of value.".into(),
				)
			})
	}

	fn entry_reply((id, payload): (&StreamId, &StreamField)) -> Reply {
		let pairs = payload
			.iter()
			.flat_map(|(key, val)| [Reply::Bulk(key.clone()), Reply::Bulk(val.clone())])
			.collect();

		Reply::Array(vec![Reply::Bulk(id.to_string()), Reply::Array(pairs)])
	}
}
