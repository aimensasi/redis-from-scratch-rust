use std::{time::Duration, vec::IntoIter};

use crate::{
	resp::encoder::Reply,
	store::{ListWaiterStatus, Store},
};

pub struct BlPop;

impl BlPop {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'blpop' command");
		};

		let Ok(timeout) = args
			.next()
			.map_or_else(|| Ok(0.0), |val| val.parse::<f64>())
		else {
			return Reply::err("wrong type for timeout splited to 'blpop' command");
		};

		let reply = match store.pop_front_or_wait(key.clone()) {
			ListWaiterStatus::Ready(value) => Some(value),
			ListWaiterStatus::Waiting(receiver) => {
				if timeout > 0.0 {
					receiver.recv_timeout(Duration::from_secs_f64(timeout)).ok()
				} else {
					receiver.recv().ok()
				}
			}
			_ => None,
		};

		match reply {
			Some(value) => Reply::Array(vec![Reply::Bulk(key), Reply::Bulk(value)]),
			None => Reply::NullArray,
		}
	}
}
