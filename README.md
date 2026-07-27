**I2P-to-API** **bridge:** a thin HTTP proxy that embeds a full I2P router, and exposes `.i2p` hidden services as they were ordinary local HTTP endpoints. A client hits `localhost:8790`, and the bridge tunnels that request through the I2P network transparently.

The repo contains two independent projects living side by side:
1. The bridge binary
2. A full Rust I2P router implementation (the engine)

## Steps

### 1. Clone the repository

```bash
git clone https://github.com/Arvinreza/i2a.git
cd i2a
```

### 2. Build the project

Navigate to the `i2a` directory and build the project:

```bash
cargo build --release
```

This compiles both the `i2a` bridge and the `emissary-cli` dependency.

### 3. Run the binary

Using Cargo:

```bash
cargo run --release -- --help
```

Or run the compiled binary directly:

```bash
./target/release/i2a --help
```

## Running with Custom Arguments

The `i2a` binary accepts CLI arguments for configuration.

Example:

```bash
cargo run --release -- \
    --target http://example.i2p \
    --port 8080
```

| Flag | Long Flag | Default | Description |
|------|-----------|---------|-------------|
| `-t` | `--target` | `http://i2p-projekt.i2p` | The destination I2P URL to bridge. |
| `-p` | `--port` | `8790` | The local port where the API/Proxy will be hosted. |
| — | `--upstream` | `4444` | The port for the internal I2P HTTP Proxy. |
