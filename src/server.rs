use std::io::{self};
use std::net::TcpListener;
use std::thread;

use crate::cmd::Command;
use crate::connection::{Connection, ConnectionError};
use crate::resp::encoder::Reply;
use crate::store::Store;

pub struct Server;

impl Server {
	pub fn run(host: &str, port: &str) -> io::Result<()> {
		let store = Store::new();
		let listener = TcpListener::bind(format!("{}:{}", host, port))?;

		for stream in listener.incoming() {
			match stream {
				Ok(stream) => {
					println!("accepted new connection");
					let store = store.clone();
					let connection = Connection::new(stream);

					thread::spawn(move || {
						if let Err(e) = handle_connection(connection, store) {
							eprintln!("Connection Handler Failed {}", e);
						}
					});
				}
				Err(e) => {
					eprintln!("connection refused: {}", e);
				}
			}
		}
		Ok(())
	}
}

fn handle_connection(mut connection: Connection, store: Store) -> io::Result<()> {
	loop {
		match connection.read_command() {
			Ok(None) => break Ok(()), // client disconnected
			Ok(Some(args)) => {
				let reply = Command::run(&store, args);
				connection.reply(&reply)?;
			}
			Err(e) => {
				match e {
					ConnectionError::Invalid(e) => {
						connection.reply(&Reply::Error(format!("Invalid command {}", e)))?
					}
					ConnectionError::Io(e) => {
						return Err(e);
					}
				};
				return Ok(());
			}
		}
	}
}
