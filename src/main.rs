use std::io;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, stdin},
    net::{TcpListener, TcpStream},
    sync::broadcast,
};
use std::sync::Arc;



#[tokio::main]
async fn main() {
    let mut guess = String::new();
    let ipaddr = String::from("127.0.0.1");
    io::stdin().read_line(&mut guess).expect("Failed to read line");

    tokio::net::TcpListener::bind(ipaddr).await.expect("Failed to bind");


    tokio::sync::Mutex::new(guess.trim().to_string());
    println!("Hello, world! \n {} tratata {}",guess,guess);
}
