## THIS IS PART OF REPO: https://github.com/altonen/emissary/tree/d537850a1b91addc2bf44ab5249ec1ca65ec4bd9

`Emissary` is a Rust implementation of the Invisible Internet Project (I2P) router protocol. It implements:
- Transport Protocols -> NTCP2 & SSUS2 for peer to peer communication
- Tunnel System -> Inbound, Outbound, and transit tunnels with encryption
- Network Database (NetDB) -> Lease Set Discovery
- SAM bridge -> Simple Anonymous Messaging Protocol for application integration


### Directory layout

* `emissary-core/` - Provides the implementation of an I2P (Invisible Internet Project) router
* `emissary-util/` - Provides the concrete infrastructure required to run the emissary-core router in a real-world environment
* `emissary-cli/` - Serves as the primary binary entry point for the Emissary I2P router

