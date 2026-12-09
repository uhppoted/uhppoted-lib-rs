# API
{{ range $function := .Functions }}
- [`{{ .Name }}`](#{{ .Name }}){{ end }}


---
## Overview

### Configuration

Invoking an API function requires a `uhppoted::Config` struct initialised with the required network information:
to access a controller:
```
pub struct Config {
    pub bind: SocketAddrV4,
    pub broadcast: SocketAddrV4,
    pub listen: SocketAddrV4,
}

where:

bind        IPv4 address to which to bind the UDP/TCP socket
broadcast   IPv4 address:port for broadcast UDP packets
listen      IPv4 address:port for events from controller
```

The `uhppoted::Config` struct can be initialised directly, or more conveniently with a _builder_:
```
    let mut cfg = uhppoted::Config::new();

    if let Some(addr) = args.bind {
        cfg = cfg.with_bind_addr(addr.parse().unwrap());
    }

    if let Some(addr) = args.broadcast {
        cfg = cfg.with_broadcast_addr(addr.parse().unwrap());
    }

    if let Some(addr) = args.listen {
        cfg = cfg.with_listen_addr(addr.parse().unwrap());
    }
```

For example:
```
const TIMEOUT: Duration = Duration::from_millis(1250);

pub fn find_controllers(cfg: uhppoted::Config) {
    match uhppoted::find_controllers(&cfg, TIMEOUT) {
        Ok(list) => {
            for response in list {
                println!("{:#?}\n", response)
            }
        }
        Err(e) => error(e),
    };
}
```

### Controller

Other than `find_controllers`, all API functions require a _controller_ parameter, which may be provided as:

- `id: u32`, e.g.
```
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_millis(1250);

let controller = 405419896u;
let result = uhppoted::get_controller(&cfg, controller, TIMEOUT);
```

- `uhppoted::Controller{id: u32, address: SocketV4Addr, transport: tcp|udp}`, e.g.:
```
use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;
use uhppoted::Transport;

const TIMEOUT: Duration = Duration::from_millis(1250);

let controller = uhppoted::Controller::new(405419896)
                 .with_address(SocketAddrV4::new(Ipv4Addr::new(192, 168,1,100), 6000))
                 .with_transport(Transport::Udp);

let result = uhppoted::get_controller(&cfg, controller, TIMEOUT);
```

**Notes:**
1. The _u32_ form uses UDP broadcast to connect to the controllers and is restricted to the local LAN.
2. The _uhppoted::Controller_ form uses:
- UDP broadcast if the _address_ is not provided
- connected UDP if the _address_ is provided and the transport is  `udp` (not provided)
- TCP if the _address_ is provided and the transport is `tcp`.


### Logging

The network request/response packets are logged to the standard Rust _debug_ logger and can be displayed by setting the `RUST_LOG` environment 
variable, e.g.:
```
RUST_LOG=debug cargo run cli -- find-controllers
```

Or more selectively:
```
    let args = Args::parse();

    if args.debug {
        env_logger::init();
    } else {
        env_logger::Builder::new()
            .filter_level(log::LevelFilter::Debug)
            .filter_module("uhppoted", log::LevelFilter::Off)
            .init();
    }
```

## API
{{ range $function := .Functions }}
### `{{ .Name }}`
{{ range .Description}}
{{ . }}{{ end }}

```
pub fn {{ .Name }}(cfg: &Config{{ range .Args }}, {{ .Name }}: {{ .Type }}{{ end }}, timeout: Duration) -> Result<Vec<ControllerRecord>>

where:
- {{ pad 10 "cfg"     }}  network configuration
{{- range .Args }}
- {{ pad 10 .Name     }}  {{ .Description }}{{end}}
- {{ pad 10 "timeout" }}  time limit to wait for a response
```
Returns `Ok({{ .Returns.Type }})` or `Error`.
{{ if gt (len .Errors) 0 }}
Raises:
{{ range .Errors }}
- {{ .Type }}{{end}}
{{ end }}
{{ end }}

