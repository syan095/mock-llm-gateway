use anyhow::Result;
use futures::future::join_all;
use std::net::SocketAddr;
use tokio::{
    net::{
        tcp::{OwnedReadHalf, OwnedWriteHalf},
        TcpListener,
    },
    sync::{mpsc, watch},
};

const SERVER_ADDRESS: &str = "127.0.0.1:8080";

async fn listen_task(
    addr: SocketAddr,
    stream: OwnedReadHalf,
    received_tx: mpsc::Sender<Vec<u8>>,
    mut shutdown: watch::Receiver<()>,
) -> Result<()> {
    loop {
        tokio::select! {
            _ = shutdown.changed() => {
                println!("Shutdown triggered. Closing: {}", addr);
                return Ok(());
            }
            //Wait for the socket to be readable
            _ = stream.readable() => {
                let mut buf = [0; 4096];
                match stream.try_read(&mut buf) {
                    Ok(0) => {
                        println!("Client disconnected: {}", addr);
                        return Ok(());
                    },
                    Ok(n) => {
                        let message = String::from_utf8_lossy(&buf[..n]).to_string();
                        let reply = format!("Echo from server: {}", message);
                        received_tx.send(reply.as_bytes().to_vec()).await?;
                        process_message(addr, message)?;
                    },
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                    Err(e) => {
                        println!("Client {} stream error: {:?}", addr, e);
                        return Err(e.into());
                    }
                }
            }
        }
    }
}

async fn send_task(
    addr: SocketAddr,
    stream: OwnedWriteHalf,
    mut send_rx: mpsc::Receiver<Vec<u8>>,
    mut shutdown: watch::Receiver<()>,
) -> Result<()> {
    loop {
        tokio::select! {
            _ = shutdown.changed() => {
                println!("Shutdown triggered. Closing: {}", addr);
                return Ok(());
            }
            res = send_rx.recv() => {
                match res {
                    Some(message) => {
                        let _ = stream.try_write(&message);
                    }
                    None => {
                        println!("Send channel closed. Closing: {}", addr);
                        return Ok(());
                    }
                }
            }
        }
    }
}

async fn cli_task(shutdown_tx: watch::Sender<()>) -> Result<()> {
    let mut line = String::new();
    while let Ok(_) = std::io::stdin().read_line(&mut line) {
        if line.trim() == "exit".to_string() {
            let _ = shutdown_tx.send(());
            break;
        }
    }
    Ok(())
}

fn process_message(addr: SocketAddr, message: String) -> Result<()> {
    println!("Received message from {}: {}", addr, message);
    Ok(())
}

#[allow(dead_code)]
pub async fn start_tcp_server() -> Result<()> {
    println!("Starting server. Address is : {}...", SERVER_ADDRESS);
    let listener = TcpListener::bind(SERVER_ADDRESS).await?;
    let mut handles = Vec::new();

    let (shutdown_tx, mut shutdown_rx) = watch::channel(());
    handles.push(tokio::spawn(cli_task(shutdown_tx)));

    let mut senders = Vec::new();

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                println!("Shutdown triggered. Closing: {}", SERVER_ADDRESS);
                break;
            }
            res = listener.accept() => {
                match res {
                    Ok((socket, addr)) => {
                        println!("new client: {:?}", addr);
                        let (send_tx, send_rx) = mpsc::channel(1000);
                        senders.push(send_tx.clone());
                        let (read_half, write_half) = socket.into_split();
                        handles.push(tokio::spawn(listen_task(addr.clone(), read_half, send_tx.clone(), shutdown_rx.clone()),));
                        handles.push(tokio::spawn(send_task(addr.clone(), write_half, send_rx, shutdown_rx.clone())));

                        // Greet the new connection
                        send_tx.send(Vec::from("Hello, world!")).await?;
                    }
                    Err(e) => println!("couldn't get client: {:?}", e),
                }
            }
        }
    }

    let _ = join_all(handles).await;

    Ok(())
}
