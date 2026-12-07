use std::vec::IntoIter;

use crate::{
	resp::encoder::{ErrKind, Reply},
	store::Store,
	stream::{StreamField, StreamId, StreamQueryIdSpec},
};

pub struct XRange;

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
					StreamQueryIdSpec::FromStart => StreamId::new(0, 0),
					StreamQueryIdSpec::TillEnd => return Reply::err("Invalid id format for end"),
				};

				let end = match end {
					StreamQueryIdSpec::Exact(id) => id,
					StreamQueryIdSpec::AutoSeq(t) => StreamId::new(t, u64::MAX),
					StreamQueryIdSpec::TillEnd => StreamId::new(u64::MAX, u64::MAX),
					StreamQueryIdSpec::FromStart => return Reply::err("Invalid id format for end"),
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
