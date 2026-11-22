use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use codecrafters_redis::parser::{ParseError, parse_command};

fn main() {
	let listener = TcpListener::bind("127.0.0.1:6379").expect("failed to bind 127.0.0.1:6379");

	for stream in listener.incoming() {
		match stream {
			Ok(stream) => {
				println!("accepted new connection");

				thread::spawn(move || {
					if let Err(e) = handle_connection(stream) {
						eprintln!("Connection Handler Failed {}", e);
					}
				});
			}
			Err(e) => {
				eprintln!("connection refused: {}", e);
			}
		}
	}
}

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
	let mut scoop = [0u8; 512];
	let mut bag: Vec<u8> = Vec::new();

	loop {
		let count = stream.read(&mut scoop)?;
		if count == 0 {
			println!("Client Disconnected");
			break Ok(());
		}

		bag.extend_from_slice(&scoop[..count]);

		match parse_command(&bag) {
			Ok((list, content_end)) => {
				let command = list[0].to_uppercase();

				match command.as_str() {
					"PING" => stream.write_all(b"+PONG\r\n")?,
					"ECHO" => match list.get(1) {
						Some(arg) => {
							let len = arg.len();
							stream.write_all(format!("${}\r\n{}\r\n", len, arg).as_bytes())?
						}
						None => {
							stream.write_all(
								format!(
									"-ERR {}\r\n",
									"wrong number of arguments for 'echo' command"
								)
								.as_bytes(),
							)?;
						}
					},
					_ => stream.write_all(format!("-ERR {}\r\n", "Invalid Command").as_bytes())?,
				}

				bag.drain(..content_end);
			}
			Err(ParseError::Invalid(e)) => {
				stream.write_all(format!("-ERR {}\r\n", e).as_bytes())?;
				return Ok(());
			}
			Err(ParseError::InComplete) => {}
		}
	}
}
