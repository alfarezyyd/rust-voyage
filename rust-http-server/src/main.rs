mod connection;

use std::net::TcpListener;
use std::thread;
fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    println!("Server listening on port 8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let connection = connection::ConnectionHandler::new();
                thread::Builder::new()
                    .name(format!("worker"))
                    .stack_size(1024 * 1024)
                    .spawn(move || {
                        println!("Running thread",);
                        match connection.handle_stream(stream) {
                            Ok(()) => {
                                println!("Connection is handled, ended")
                            }
                            Err(e) => {
                                eprintln!("Failed to handle stream: {}", e);
                            }
                        }
                    })?;
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }

    Ok(())
}
