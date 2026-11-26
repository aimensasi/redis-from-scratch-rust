use crate::resp::encoder::Reply;

pub struct Ping;

impl Ping {
	pub fn run() -> Reply {
		Reply::Simple("PONG".into())
	}
}
