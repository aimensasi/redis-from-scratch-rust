use std::{
	time::{Duration, Instant},
	vec::IntoIter,
};

use crate::{
	resp::encoder::Reply,
	store::{Store, Value},
};

pub struct Set;

impl Set {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(value)) = (args.next(), args.next()) else {
			return Reply::err("wrong number of arguments for 'set' command");
		};

		let expiry = match Set::get_expiry_time(args) {
			Ok(expiry) => expiry,
			Err(e) => return e,
		};

		store.set(key, Value::String(value), expiry);
		Reply::Simple("OK".into())
	}

	fn get_expiry_time(args: &mut IntoIter<String>) -> Result<Option<Instant>, Reply> {
		match (args.next(), args.next()) {
			(None, _) => Ok(None),
			(Some(unit), Some(time)) => {
				let expiry_cmd = unit.to_lowercase();

				let Ok(expiry_time) = time.parse::<u64>() else {
					return Err(Reply::err("invalid expire time in 'set' command "));
				};

				match expiry_cmd.as_str() {
					"px" => Ok(Some(Instant::now() + Duration::from_millis(expiry_time))),
					"ex" => Ok(Some(Instant::now() + Duration::from_secs(expiry_time))),
					_ => Err(Reply::err("invalid time format for set command")),
				}
			}
			(Some(_), None) => Err(Reply::err("wrong number of arguments for 'set' command")),
		}
	}
}
