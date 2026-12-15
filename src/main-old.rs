use std::{io::{Read, Write}, net::TcpListener};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080")
        .expect("could not bind with 127.0.0.1:8080");

    println!("Listening on 127.0.0.1:8080");

    let (mut stream, peer_address) = listener.accept().expect("could not accept a connection.");

    println!("Accepted a connection from {peer_address}");
    println!("Press Enter to stop.");

    let mut buffer = [0u8; 1024];

    loop {
        let bytes_read = stream
            .read(&mut buffer)
            .expect("could not read from clinet");
        if bytes_read ==0 {
            println!("clinet finished sending...");
            break;
        }

        stream
            .write_all(&buffer[..bytes_read])
            .expect("could not write to client");

        println!("Encoded {bytes_read} bytes")
        // println!("Read {bytes_read}");
        // println!("Bytes: {:?}", &buffer[..bytes_read]);
    }
    // let mut input = String::new();
    // std::io::stdin().read_line(&mut input).expect("could not read from stdin");
    // drop(listener);
    // drop(stream);
    
}
