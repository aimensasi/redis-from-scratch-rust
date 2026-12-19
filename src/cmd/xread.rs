use std::{
	num::ParseIntError,
	ops::Bound::{Excluded, Unbounded},
	vec::IntoIter,
};

use crate::{
	cmd::stream_reply::stream_reply,
	resp::encoder::{ErrKind, Reply},
	store::{Store, StreamWaiterStatus},
	stream::{StreamId, StreamQueryIdSpec},
};

pub struct XRead;

impl XRead {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let keyword = args.next();

		let Ok(timeout) = Self::get_blocking_timeout_if_any(keyword, args) else {
			return Reply::err("Unable to parse timeout for 'xread' command");
		};

		// if it's blocking skip the STREAMS keyword
		if timeout.is_some() {
			args.next();
		}

		if !args.len().is_multiple_of(2) {
			return Reply::err("Wrong number of argument for 'xread' command");
		}

		let Some(entries) = Self::get_query_entries(args)
			.into_iter()
			.map(|entry| Self::parse_entries(store, entry))
			.collect::<Option<Vec<(String, StreamId)>>>()
		else {
			return Reply::err("Failed to parse some of the given ids");
		};

		match timeout {
			Some(timeout) => {
				let replies: Vec<_> = entries
					.iter()
					.filter_map(|(key, id)| Self::handle_blocking_command(store, key, id, timeout))
					.collect();

				if replies.is_empty() {
					return Reply::NullArray;
				};

				Reply::Array(replies)
			}
			None => {
				let replies = entries
					.iter()
					.map(|(key, id)| Self::handle_command(store, key, id))
					.collect();

				Reply::Array(replies)
			}
		}
	}

	fn get_blocking_timeout_if_any(
		keyword: Option<String>,
		args: &mut IntoIter<String>,
	) -> Result<Option<u64>, ParseIntError> {
		if keyword.is_none() || keyword.is_some_and(|k| !k.eq_ignore_ascii_case("BLOCK")) {
			return Ok(None);
		}

		args
			.next()
			.map_or_else(|| Ok(Some(0)), |t| t.parse::<u64>().map(Some))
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

	fn handle_blocking_command(
		store: &Store,
		key: &str,
		id: &StreamId,
		timeout: u64,
	) -> Option<Reply> {
		let outcome = store.stream_or_wait(key, Some(timeout), |stream| {
			let replies: Vec<Reply> = stream
				.range((Excluded(id), Unbounded))
				.map(stream_reply)
				.collect();

			if replies.is_empty() {
				return None;
			}

			Some(Reply::Array(vec![
				Reply::Bulk(key.to_string()),
				Reply::Array(replies),
			]))
		});

		match outcome {
			StreamWaiterStatus::Ready(value) => Some(value),
			StreamWaiterStatus::TimeoutError => None,
			StreamWaiterStatus::WrongType => Some(Reply::Error(
				ErrKind::WrongType,
				"Wrong type for key stream".into(),
			)),
		}
	}

	fn get_query_entries(args: &mut IntoIter<String>) -> Vec<(String, String)> {
		let keys_count = args.len() / 2;
		let mut keys: Vec<String> = args.collect();
		let ids = keys.split_off(keys_count);

		keys.into_iter().zip(ids).collect()
	}

	fn parse_entries(store: &Store, (key, id): (String, String)) -> Option<(String, StreamId)> {
		let id = match id.parse::<StreamQueryIdSpec>().ok()? {
			StreamQueryIdSpec::Exact(id) => id,
			StreamQueryIdSpec::AutoSeq(t) => StreamId::new(t, 0),
			StreamQueryIdSpec::FromStart => StreamId::new(0, 0),
			StreamQueryIdSpec::Max => {
				let latest = store.stream(&key, |stream| stream.keys().next_back().copied());

				match latest {
					Some(Some(id)) => id,
					_ => StreamId::new(0, 0),
				}
			}
			StreamQueryIdSpec::TillEnd => return None,
		};

		Some((key, id))
	}
}
