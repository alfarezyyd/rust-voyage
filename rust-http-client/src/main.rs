use std::io::Write;
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;

    stream.write_all(b"Hello Rust Server")?;

    println!("Message sent!");

    Ok(())
}
