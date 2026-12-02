use std::{time::Duration, vec::IntoIter};

use crate::{
	resp::encoder::Reply,
	store::{QueueStatus, Store},
};

pub struct BlPop;

impl BlPop {
	pub fn run(store: &Store, args: &mut IntoIter<String>) -> Reply {
		let Some(key) = args.next() else {
			return Reply::err("wrong number of arguments for 'blpop' command");
		};

		let Ok(timeout) = args.next().map(|val| val.parse::<f64>()).transpose() else {
			return Reply::err("wrong type for timeout splited to 'blpop' command");
		};

		match store.pop_front_or_wait(key.clone()) {
			QueueStatus::Ready(value) => Reply::Array(vec![Reply::Bulk(key), Reply::Bulk(value)]),
			QueueStatus::Waiting(receiver) => match timeout {
				Some(timeout) => match receiver.recv_timeout(Duration::from_secs_f64(timeout)) {
					Ok(value) => Reply::Array(vec![Reply::Bulk(key), Reply::Bulk(value)]),
					Err(_) => Reply::NullArray,
				},
				None => match receiver.recv() {
					Ok(value) => Reply::Array(vec![Reply::Bulk(key), Reply::Bulk(value)]),
					Err(_) => Reply::NullArray,
				},
			},
			_ => Reply::NullArray,
		}
	}
}
