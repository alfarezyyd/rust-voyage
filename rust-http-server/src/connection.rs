use std::io::{self, Read};
use std::net::{TcpListener, TcpStream};
pub struct ConnectionHandler {}

impl ConnectionHandler {
    pub fn new() -> ConnectionHandler {
        return ConnectionHandler {};
    }

    pub fn handle_stream(&self, mut tcp_stream: TcpStream) -> std::io::Result<()> {
        let mut buffer = [0u8; 1024];

        let bytes_read = tcp_stream.read(&mut buffer)?;

        if bytes_read == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "Connection closed",
            ));
        }
        println!("Bytes received: {}", bytes_read);
        println!("Raw bytes: {:?}", &buffer[..bytes_read]);
        Ok(())
    }
}
