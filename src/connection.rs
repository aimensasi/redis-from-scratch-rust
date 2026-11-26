use std::{
	io::{self, Read, Write},
	net::TcpStream,
};

use crate::resp::{
	encoder::Reply,
	parser::{ParseError, parse_command},
};

pub type Arg = Vec<String>;

pub enum ConnectionError {
	Io(io::Error),
	Invalid(String),
}

pub struct Connection {
	stream: TcpStream,
	bag: Vec<u8>,
}

impl Connection {
	pub fn new(stream: TcpStream) -> Self {
		Connection {
			bag: Vec::new(),
			stream,
		}
	}

	pub fn read_command(&mut self) -> Result<Option<Arg>, ConnectionError> {
		let mut buffer = [0u8; 512];

		loop {
			let command = parse_command(&self.bag);

			match command {
				Ok(command) => {
					let result = command.args.iter().map(|arg| arg.to_string()).collect();

					self.bag.drain(..command.used);
					return Ok(Some(result));
				}
				Err(ParseError::Invalid(e)) => return Err(ConnectionError::Invalid(e)),
				_ => {}
			};

			let count = match self.stream.read(&mut buffer) {
				Ok(0) => return Ok(None),
				Ok(count) => count,
				Err(e) => return Err(ConnectionError::Io(e)),
			};

			self.bag.extend_from_slice(&buffer[..count]);
		}
	}

	pub fn reply(&mut self, reply: &Reply) -> io::Result<()> {
		let formatted = reply.encode();

		self.stream.write_all(&formatted)?;

		Ok(())
	}
}
