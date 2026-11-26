use std::{
	time::{Duration, Instant},
	vec::IntoIter,
};

use crate::{resp::encoder::Reply, store::Store};

pub struct Set;

impl Set {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let (Some(key), Some(value)) = (args.next(), args.next()) else {
			return Reply::Error("wrong number of arguments for 'set' command".into());
		};

		let expiry = match Set::get_expiry_time(args) {
			Ok(expiry) => expiry,
			Err(e) => return e,
		};

		store.set(key, value, expiry);
		Reply::Simple("OK".into())
	}

	fn get_expiry_time(args: &mut IntoIter<String>) -> Result<Option<Instant>, Reply> {
		match (args.next(), args.next()) {
			(None, _) => Ok(None),
			(Some(unit), Some(time)) => {
				let expiry_cmd = unit.to_lowercase();

				let Ok(expiry_time) = time.parse::<u64>() else {
					return Err(Reply::Error("invalid expire time in 'set' command ".into()));
				};

				match expiry_cmd.as_str() {
					"px" => Ok(Some(Instant::now() + Duration::from_millis(expiry_time))),
					"ex" => Ok(Some(Instant::now() + Duration::from_secs(expiry_time))),
					_ => Err(Reply::Error("invalid time format for set command".into())),
				}
			}
			(Some(_), None) => Err(Reply::Error(
				"wrong number of arguments for 'set' command".into(),
			)),
		}
	}
}
