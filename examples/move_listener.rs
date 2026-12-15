use std::net::TcpListener;

fn show_address(socket: &TcpListener) {
    let address = socket
        .local_addr()
        .expect("could not get local address");
    println!("Listening on {address}");
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080")
        .expect("could not bind");

    show_address(&listener);

    println!("Still available to accept a connection");
    let (_stream, peer) = listener
        .accept()
        .expect("could not accept");

    println!("Accepted {peer}");
}