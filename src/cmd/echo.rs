use std::vec::IntoIter;

use crate::resp::encoder::Reply;

pub struct Echo;

impl Echo {
	pub fn run(args: &mut IntoIter<String>) -> Reply {
		let Some(arg) = args.next() else {
			return Reply::Error("wrong number of arguments for 'echo' command".into());
		};

		Reply::Bulk(arg)
	}
}
