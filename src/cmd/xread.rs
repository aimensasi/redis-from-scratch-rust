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
		let query_entries = match Self::get_query_entries(args) {
			Some(val) => val,
			None => return Reply::err("Wrong number of argument for 'xread' command"),
		};

		let Some(entries) = query_entries
			.into_iter()
			.map(Self::parse_entries)
			.collect::<Option<Vec<(String, StreamId)>>>()
		else {
			return Reply::err("Failed to parse some of the given ids");
		};

		let replies = entries
			.iter()
			.map(|(key, id)| Self::handle_command(store, key, id))
			.collect();

		Reply::Array(replies)
	}

	fn handle_command(store: &Store, key: &str, id: &StreamId) -> Reply {
		store
			.stream(key, |stream| {
				let range = stream.range((Excluded(id), Unbounded));
				Reply::Array(vec![
					Reply::Bulk(key.to_string()),
					Reply::Array(range.map(stream_reply).collect()),
				])
			})
			.unwrap_or_else(|| {
				Reply::Error(
					ErrKind::WrongType,
					"Operation against a key holding the wrong kind of value.".into(),
				)
			})
	}

	fn get_query_entries(args: &mut IntoIter<String>) -> Option<Vec<(String, String)>> {
		if !args.len().is_multiple_of(2) {
			return None;
		}

		let keys_count = args.len() / 2;
		let mut keys: Vec<String> = args.collect();
		let ids = keys.split_off(keys_count);

		Some(keys.into_iter().zip(ids).collect())
	}

	fn parse_entries((key, id): (String, String)) -> Option<(String, StreamId)> {
		let id = match id.parse::<StreamQueryIdSpec>().ok()? {
			StreamQueryIdSpec::Exact(id) => id,
			StreamQueryIdSpec::AutoSeq(t) => StreamId::new(t, 0),
			StreamQueryIdSpec::FromStart => StreamId::new(0, 0),
			StreamQueryIdSpec::TillEnd => return None,
		};

		Some((key, id))
	}
}
