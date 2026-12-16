# rproxy

A minimal TCP proxy written in Rust using only the standard library. It accepts a client on one port, connects to an upstream server on another, and forwards bytes in both directions.

This is a learning project, not a production proxy. It has no dependencies and no configuration.

## How it works

1. The proxy listens on `127.0.0.1:8080` and waits for one client.
2. When a client connects, the proxy opens a connection to the upstream server at `127.0.0.1:9000`.
3. Two threads copy data, one for each direction:
   - a spawned worker thread forwards client → upstream
   - the main thread forwards upstream → client
4. Each direction stops when its source closes the connection. The proxy exits once both have finished.

Each socket is duplicated with `TcpStream::try_clone` so that one thread can read from it while the other writes to it.

## Requirements

- Rust 1.85 or later (the crate uses the 2024 edition)
- `nc` (netcat) or a similar tool, to try it out

## Usage

You need three terminals. Start the upstream server before the client connects, because the proxy only dials upstream after it accepts a client.

Start an upstream server on port 9000:

```sh
nc -l 9000
```

Run the proxy:

```sh
cargo run
```

Connect a client to the proxy:

```sh
nc 127.0.0.1 8080
```

Anything you type in the client terminal appears in the upstream terminal, and the other way round. The proxy prints the number of bytes it forwards each time.

## Limitations

- It handles one client, then exits.
- The listen address (`127.0.0.1:8080`) and upstream address (`127.0.0.1:9000`) are hardcoded in `src/main.rs`.
- Any I/O error makes the proxy panic.
- When one side closes, the proxy does not shut down the other side's connection, so it keeps running until both sides have closed.

## Project layout

| Path | Description |
| --- | --- |
| `src/main.rs` | The two-way proxy |
| `src/main-old.rs` | An earlier single-connection echo server, kept for reference. Cargo does not build it. |
| `examples/move_listener.rs` | Borrowing a `TcpListener` in a function and then accepting a connection |
| `examples/thread_basic.rs` | Moving an owned value into a spawned thread |

Run an example with:

```sh
cargo run --example thread_basic
```

## License

Licensed under the [Apache License 2.0](LICENSE).
