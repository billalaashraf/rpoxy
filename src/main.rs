use std::{io::{Read, Write}, net::{TcpListener, TcpStream}, thread};

fn forward(source: &mut TcpStream, destination: &mut TcpStream) {
    let mut buffer = [0u8; 1024];

    loop {
        let bytes_read = source
            .read(&mut buffer)
            .expect("could not read from client");
        if bytes_read == 0 {
            break;
        }

        destination
          .write_all(&buffer[..bytes_read])
          .expect("could not write to upstream");

        println!("Forward {bytes_read} bytes");
    }
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080")
        .expect("could not bind to 127.0.0.1:8080");

    println!("Waiting for a client on port 8080 ....");

    let (mut client, client_address) = listener
        .accept()
        .expect("could not accept a client");
    
    let mut client_reader = client
        .try_clone()
        .expect("could not clone client handle");

    println!("Client connected: {client_address}");

    let mut upstream = TcpStream::connect("127.0.0.1:9000")
        .expect("could not connect to upstream");

    let mut upstream_write = upstream
        .try_clone()
        .expect("could not clone upstream handle");
    
    let worker = thread::spawn(move || {
        forward(&mut client_reader, &mut upstream_write);
    });

    println!("Connected to upstream on port 9000");

    forward(&mut upstream, &mut client);
    print!("Client-to-upstream forwarding finished.");

    worker.join().expect("forwarding worker panicked");

}
