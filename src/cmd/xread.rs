use std::{
	ops::Bound::{Excluded, Unbounded},
	vec::IntoIter,
};

use crate::{
	cmd::stream_reply::stream_reply,
	resp::encoder::{ErrKind, Reply},
	store::Store,
	stream::{StreamId, StreamQueryIdSpec},
};

pub struct XRead;

impl XRead {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let _ = args.next();
		let (Some(key), Some(id)) = (args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'xread' command");
		};

		let Ok(id) = id.parse::<StreamQueryIdSpec>() else {
			return Reply::err("Invalid id format");
		};

		store
			.stream(&key, |stream| {
				let start = match id {
					StreamQueryIdSpec::Exact(id) => id,
					StreamQueryIdSpec::AutoSeq(t) => StreamId::new(t, 0),
					StreamQueryIdSpec::FromStart => StreamId::new(0, 0),
					StreamQueryIdSpec::TillEnd => return Reply::err("Invalid id format for end"),
				};

				let range = stream.range((Excluded(start), Unbounded));
				Reply::Array(vec![Reply::Array(vec![
					Reply::Bulk(key.clone()),
					Reply::Array(range.map(stream_reply).collect()),
				])])
			})
			.unwrap_or_else(|| {
				Reply::Error(
					ErrKind::WrongType,
					"Operation against a key holding the wrong kind of value.".into(),
				)
			})
	}
}
