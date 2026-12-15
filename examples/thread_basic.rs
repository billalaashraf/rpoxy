use std::thread;

fn main() {
    let message = String::from("Worker owns this now");
    let worker = thread::spawn(move || {
        println!("worker: {message}");
    });

    println!("main: running");
    worker.join().expect("worker panicked");
}