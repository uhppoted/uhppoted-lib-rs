# API
{{ range $function := .Functions }}
- [`{{ .Name }}`](#{{ .Name }}){{ end }}


---
## Overview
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
{{ end }}
