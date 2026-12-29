<p align="center">
  <img src="docs/assets/banner.svg" alt="rustyI2P: HTTP client to bridge :8790 to router :4444 to .i2p hidden service" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.85%2B-f74c00?logo=rust&logoColor=white" alt="Rust 1.85 or newer">
  <img src="https://img.shields.io/badge/bridge-edition%202024-6e5bff" alt="Bridge uses Rust edition 2024">
  <img src="https://img.shields.io/badge/router-emissary%200.3.0-3628b0" alt="Router: emissary 0.3.0">
  <img src="https://img.shields.io/badge/network-I2P-4682b4" alt="Network: I2P">
  <img src="https://img.shields.io/badge/runtime-tokio-2ea44f" alt="Runtime: tokio">
</p>

**rustyI2P** is a small HTTP bridge with a complete I2P router built in. Start one binary, point it at a `.i2p` hidden service, and that service becomes available at `http://127.0.0.1:8790` to any HTTP client. You don't need to install a separate router or configure a proxy.

<p align="center">
  <img src="docs/assets/bridge-demo.gif" alt="The bridge starting its embedded router, building tunnels, becoming active, and serving a file from an I2P site through curl" width="820">
</p>
<p align="center"><sub>Rendered from the log of a real session. Waiting time is shortened: startup took 72 seconds.</sub></p>

## Contents

- [What is in this repository](#what-is-in-this-repository)
- [Features](#features)
- [Quick start](#quick-start)
- [Using the bridge](#using-the-bridge)
- [Running the router on its own](#running-the-router-on-its-own)
- [Configuration](#configuration)
- [Architecture](#architecture)
- [Project structure](#project-structure)
- [Tech stack](#tech-stack)
- [Development](#development)
- [Known issues](#known-issues)
- [Troubleshooting](#troubleshooting)
- [Security and privacy](#security-and-privacy)
- [Credits and license](#credits-and-license)

## What is in this repository

Two independent Cargo projects sit side by side. There is no `Cargo.toml` at the repository root, so run Cargo from inside one of them.

| Project | Produces | Purpose |
|---|---|---|
| [`bridge/`](bridge) | `bridged` | The HTTP bridge. Embeds the router as a library. |
| [`emissary/`](emissary) | `emissary-cli` | The I2P router. Also runs on its own, with a web or desktop UI. |

`emissary/` is a vendored copy of [altonen/emissary](https://github.com/altonen/emissary) at commit [`d537850`](https://github.com/altonen/emissary/tree/d537850a1b91addc2bf44ab5249ec1ca65ec4bd9). Its main local change is that `emissary-cli` is also exposed as a library, which is what lets the bridge start a router in its own process.

## Features

**Bridge**

- Forwards any HTTP method and path to one configured I2P site
- Streams request and response bodies, and passes the upstream status code through
- Returns `502 Bad Gateway` if the request to the local I2P proxy fails
- Listens on `127.0.0.1` only

**Router**

- NTCP2 and SSU2 transports, with NAT-PMP and UPnP port mapping
- Inbound, outbound, exploratory and transit tunnels
- NetDB, with an optional floodfill mode
- Local HTTP and SOCKS proxies
- SAMv3 and I2CP interfaces for other I2P applications
- Client tunnels, and server tunnels for hosting hidden services
- Address book with `hosts.txt` subscriptions
- Automatic reseeding over HTTPS on first start
- Web console, or a native desktop UI

## Quick start

**You need** [Rust](https://rustup.rs) 1.85 or newer and an internet connection. On Linux you also need the OpenSSL development package and `pkg-config`.

**1. Clone**

```bash
git clone https://github.com/ninjakedari/rustyI2P.git
cd rustyI2P
```

**2. Build and run**

```bash
cd bridge
cargo run --release
```

The first build compiles the whole router and takes several minutes.

**3. Send a request** once you see `[SUCCESS] Bridge is active`:

```bash
curl http://127.0.0.1:8790/
```

Startup can take a minute or more, because the router has to join the network and build tunnels first. If it ends with `[FATAL] Could not connect to I2P Router`, run it again; see [troubleshooting](#troubleshooting).

## Using the bridge

```text
Usage: bridged [OPTIONS]
```

| Option | Default | Description |
|---|---|---|
| `-t`, `--target <URL>` | `http://i2p-projekt.i2p` | I2P site to expose. Include `http://` and leave off the trailing slash. |
| `-p`, `--port <PORT>` | `8790` | Local port the bridge listens on. |
| `--upstream <PORT>` | `4444` | Port where the bridge looks for the router's HTTP proxy. |
| `-h`, `--help` | | Print help. |

Expose a different site on a different port:

```bash
cargo run --release -- --target http://example.i2p --port 8080
```

A `.b32.i2p` address also works as a target, and doesn't depend on the address book.

> [!NOTE]
> `--upstream` does not move the router's proxy. If you change it, set the same port under `[http-proxy]` in [`router.toml`](#configuration).

### What gets forwarded

| Part | Forwarded? |
|---|---|
| Method, path, request body | Yes |
| Response status and body | Yes |
| Query string (`?a=b`) | **No** |
| Request headers | **No** |
| Response headers | **No**, every response is sent as `text/html; charset=utf-8` |

The bridge therefore suits scripts that fetch pages or raw data by path. In a browser, content arrives, but stylesheets and some images are not applied because their content type is lost:

<p align="center">
  <img src="docs/assets/bridge-browser.png" alt="The I2P documentation page loaded through the bridge in a browser, mostly unstyled" width="720">
</p>

To browse I2P sites normally, [run the router](#running-the-router-on-its-own) and set your browser's HTTP proxy to `127.0.0.1:4444`.

### Stopping

Press <kbd>Ctrl</kbd>+<kbd>C</kbd> **twice**. The first press shuts down the embedded router, and the second ends the bridge.

## Running the router on its own

`emissary-cli` has two interfaces, chosen at build time. Only one can be enabled.

### Web console

```bash
cd emissary
cargo run --release --no-default-features --features web-ui
```

Open <http://127.0.0.1:7657> to see uptime, bandwidth, connected routers, tunnel success rate and active destinations, or to shut the router down.

<p align="center">
  <img src="docs/assets/web-console.gif" alt="Web console updating live, switching to dark mode and opening the Destination tab" width="720">
</p>

<details>
<summary><b>Web console screenshots</b></summary>

| Light | Dark |
|---|---|
| ![Web console, light theme](docs/assets/web-console-light.png) | ![Web console, dark theme](docs/assets/web-console-dark.png) |

</details>

### Desktop UI

This is the default build.

```bash
cd emissary
cargo run --release
```

<p align="center">
  <img src="docs/assets/native-ui.gif" alt="Desktop UI moving through the Dashboard, Bandwidth, Hidden services, Address book and Settings pages" width="720">
</p>

<details>
<summary><b>Desktop UI screenshots</b></summary>

| Dashboard | Bandwidth |
|---|---|
| ![Dashboard](docs/assets/native-dashboard.png) | ![Bandwidth](docs/assets/native-bandwidth.png) |

| Hidden services | Address book |
|---|---|
| ![Hidden services](docs/assets/native-hidden-services.png) | ![Address book](docs/assets/native-address-book.png) |

| Settings |
|---|
| ![Settings](docs/assets/native-settings.png) |

</details>

### Command-line tools

The examples below assume the web console build. Run them from `emissary/`.

```bash
# Encode and decode with the I2P Base64 alphabet
cargo run --release --no-default-features --features web-ui -- base64-encode -s "hello i2p"
cargo run --release --no-default-features --features web-ui -- base64-decode -s "aGVsbG8gaTJw"

# Start an isolated local I2P network: 3 floodfills and 3 regular routers
cargo run --release --no-default-features --features web-ui -- devnet -f 3 -r 3
```

Replace the command with `--help` to list every router option.

## Configuration

The bridge and the standalone router share one directory: `.emissary` in your home folder. It is created on first start. The standalone router accepts a different location with `--base-path`; the bridge does not.

| Path | Contents |
|---|---|
| `router.toml` | Configuration |
| `*.key`, `*.keys` | Private keys. Keep these secret. |
| `router.info` | This router's public record |
| `netDb/`, `peerProfiles/` | Known routers and their performance history |
| `addressbook/` | Hostnames and addresses |

### `router.toml`

These are the generated defaults. The NTCP2 port is chosen at random on first start.

```toml
allow_local = false
caps = "XR"
floodfill = false
insecure_tunnels = false

[address-book]
default = "http://udhdrtrcetjm5sxzskjyr5ztpeszydbh4dpl3pl4utgqqw2v4jna.b32.i2p/hosts.txt"

[http-proxy]
port = 4444
host = "127.0.0.1"

[i2cp]
port = 7654

[metrics]
port = 7788

[ntcp2]
port = 29673
publish = true

[port-forwarding]
nat_pmp = true
upnp = true
name = "emissary"

[reseed]
reseed_threshold = 25

[sam]
tcp_port = 7656
udp_port = 7655

[transit]
max_tunnels = 1000

[router-ui]
theme = "Dark"
refresh_interval = 5
```

Optional sections, all off by default:

```toml
[socks-proxy]
port = 4447
host = "127.0.0.1"

[ssu2]
port = 25515
publish = true

# Host a hidden service that forwards to a local port.
# The key file is created in the .emissary directory if it doesn't exist.
[[server-tunnels]]
name = "my-site"
port = 8080
destination_path = "my-site.key"

# Reach one I2P destination through a local port.
[[client-tunnels]]
name = "example"
address = "127.0.0.1"
port = 8081
destination = "example.i2p"
destination_port = 80
```

Tunnel names and ports must be unique within each list.

### Default ports

| Port | Service | Started by |
|---|---|---|
| 8790 | Bridge | `bridged` |
| 4444 | HTTP proxy | Both |
| 7654 | I2CP | Both |
| 7655 (UDP), 7656 (TCP) | SAMv3 | Both |
| 7657 | Web console | `emissary-cli` built with `web-ui` |
| 7788 | Metrics | `emissary-cli` built with the `metrics` feature |
| 4447 | SOCKS proxy | Either, if configured |

The bridge and the standalone router use the same ports and files, so run only one at a time.

## Architecture

The bridge and the router run in one process and talk over the router's local HTTP proxy.

```mermaid
flowchart LR
    client["HTTP client"]
    subgraph process["bridged process"]
        direction LR
        bridge["Bridge<br/>warp + reqwest<br/>:8790"]
        proxy["HTTP proxy<br/>:4444"]
        book["Address book"]
        sam["SAMv3 server<br/>:7656"]
        core["Router core<br/>tunnels, NetDB"]
        transport["NTCP2 / SSU2"]
    end
    net(("I2P network"))
    site[".i2p hidden service"]

    client --> bridge --> proxy --> sam --> core --> transport --> net --> site
    proxy -. "resolves hostnames" .-> book
```

### Life of a request

```mermaid
sequenceDiagram
    participant C as HTTP client
    participant B as Bridge
    participant P as Router HTTP proxy
    participant S as Hidden service

    C->>B: GET /en/docs
    B->>P: GET http://i2p-projekt.i2p/en/docs
    P->>P: Resolve .i2p name to .b32.i2p
    P->>S: Open stream through I2P tunnels
    S-->>P: Response
    P-->>B: Response
    B-->>C: Status and body, as text/html
    Note over B,C: 502 if the request to the proxy fails
```

### Startup

```mermaid
flowchart TD
    start(["bridged starts"]) --> router["Start embedded router"]
    router --> known{"At least 25<br/>known routers?"}
    known -- No --> reseed["Reseed over HTTPS"] --> join
    known -- Yes --> join["Join network and build tunnels"]
    join --> open["HTTP proxy opens on :4444"]
    start --> poll["Bridge checks the proxy port"]
    poll --> ready{"Open within<br/>60 attempts?"}
    open -.-> ready
    ready -- Yes --> active(["Bridge active on :8790"])
    ready -- No --> fatal(["FATAL, exit"])
```

### Crates

```mermaid
flowchart LR
    bridged["bridged"] -- "web-ui feature" --> cli["emissary-cli<br/>proxies, tunnels, UI, config"]
    cli --> util["emissary-util<br/>runtimes, storage, reseeding, port mapping"]
    cli --> core["emissary-core<br/>I2P protocol stack"]
    util --> core
```

`emissary-core` doesn't depend on a particular async runtime. `emissary-util` supplies the tokio and smol implementations.

## Project structure

```text
rustyI2P/
├── bridge/
│   └── src/main.rs            # The whole bridge: CLI, router launch, request forwarding
├── emissary/
│   ├── emissary-cli/
│   │   ├── assets/            # Web console page and UI icons
│   │   └── src/
│   │       ├── lib.rs         # Router setup and run(), called by the bridge
│   │       ├── cli.rs         # Command-line options
│   │       ├── config.rs      # router.toml parsing and defaults
│   │       ├── address_book.rs
│   │       ├── proxy/         # HTTP and SOCKS proxies
│   │       ├── tunnel/        # Client and server tunnels
│   │       ├── tools/         # base64 and devnet commands
│   │       └── ui/            # web/ and native/ interfaces
│   ├── emissary-core/
│   │   ├── fuzz/              # Fuzz targets
│   │   ├── tests/             # Integration tests
│   │   └── src/
│   │       ├── crypto/        # Cryptographic primitives
│   │       ├── transport/     # NTCP2 and SSU2
│   │       ├── tunnel/        # Tunnel building, pools and transit
│   │       ├── netdb/         # Network database
│   │       ├── destination/   # Destinations and encrypted sessions
│   │       ├── i2np/          # Router-to-router messages
│   │       ├── sam/           # SAMv3 server
│   │       └── i2cp/          # I2CP server
│   └── emissary-util/         # Runtimes, storage, reseeding, port mapping
└── docs/assets/               # Images used in this README
```

## Tech stack

| Area | Libraries |
|---|---|
| Async runtime | tokio, with smol as an alternative in `emissary-util` |
| Bridge | warp, reqwest, clap, colored |
| Web console | axum with WebSockets, plain HTML and JavaScript |
| Desktop UI | iced, plotters |
| Cryptography | x25519-dalek, ed25519-dalek, chacha20poly1305, aes, sha2, p256 |
| SAMv3 client | yosemite |
| Port mapping | igd-next (UPnP), natpmp |
| Configuration | serde, toml |

## Development

```bash
# Bridge, from the repository root
cd bridge
cargo build
```

```bash
# Router tests, from the repository root
cd emissary
cargo test -p emissary-core
cargo test -p emissary-util
cargo test -p emissary-cli --no-default-features --features web-ui
```

`emissary-cli` features:

| Feature | Default | Effect |
|---|---|---|
| `native-ui` | Yes | Desktop UI |
| `web-ui` | No | Web console. Cannot be combined with `native-ui`. |
| `metrics` | No | Metrics server in Prometheus format |

Change log detail with `--log` on the router, or `log` in `router.toml`:

```bash
cargo run --release --no-default-features --features web-ui -- -l emissary::tunnel=debug,emissary::ntcp2=off
```

## Known issues

| Issue | Effect | Fix |
|---|---|---|
| The bridge makes 60 startup attempts, then gives up | A slow tunnel build can end in `[FATAL]` | Run it again |
| Query strings and headers are not forwarded | Many APIs and web pages will not work fully | See [what gets forwarded](#what-gets-forwarded) |

## Troubleshooting

**`[FATAL] Could not connect to I2P Router`**<br>
The router didn't build its tunnels in time. Run it again.

**`502` with "Upstream I2P connection failed"**<br>
The bridge couldn't complete the request to the router's proxy. Check that `--upstream` matches the `[http-proxy]` port.

**`400` for a valid `.i2p` hostname**<br>
The address book may not have downloaded yet, or may not list that name. Wait a minute and retry, or use the site's `.b32.i2p` address.

**`504 Gateway Timeout`**<br>
The router couldn't reach the hidden service. It may be offline, so try again later.

**A port is already in use**<br>
Another I2P router is probably running. Stop it, or change the ports in `router.toml`.

**`invalid router config`**<br>
Fix `router.toml`, or run the standalone router with `--overwrite-config` to replace it with defaults. This discards your settings.

## Security and privacy

- **Your IP address is visible to other I2P routers.** Like any I2P router, this one connects to peers directly. I2P hides which services you use, not that you use I2P.
- **By default the router relays traffic for others** and asks your home router to open a port. To turn this off, remove the `[transit]` section and set `nat_pmp` and `upnp` to `false`.
- **The bridge has no authentication.** It listens on `127.0.0.1`, so any program on your computer can use it. Don't expose it to a network.
- **Keep the `.emissary` directory private.** It holds your router's keys and the keys of any hidden service you host.

## Credits and license

The router is [emissary](https://github.com/altonen/emissary) by altonen, released under the [MIT license](https://github.com/altonen/emissary/blob/master/LICENSE). Its interface icons are Google Material Icons, under Apache 2.0.

This repository doesn't include a license file for the bridge yet.
