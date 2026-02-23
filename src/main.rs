mod store;
mod resp;
mod command;

use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use bytes::BytesMut;
use store::Store;
use resp::parse_resp;
use command::handle_command;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();
    let store = Arc::new(Mutex::new(Store::new()));
    println!("Listening on port 6379...");

    loop {
        let (mut socket, addr) = listener.accept().await.unwrap();
        println!("Client connected: {}", addr);
        let store = Arc::clone(&store);

        tokio::spawn(async move {
            let mut buf = BytesMut::with_capacity(1024);

            loop {
                let n = socket.read_buf(&mut buf).await.unwrap_or(0);
                if n == 0 { break; } // client disconnected

                match parse_resp(&mut buf) {
                    Some(args) => {
                        let response = handle_command(args, &store);
                        socket.write_all(response.as_bytes()).await.unwrap();
                    }
                    None => {} // incomplete data, wait for more
                }
            }
        });
    }
}