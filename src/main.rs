use std::io;

use codecrafters_redis::server::Server;

fn main() -> io::Result<()> {
	Server::run("127.0.0.1", "6379")
}
