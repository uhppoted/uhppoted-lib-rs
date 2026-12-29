![build](https://github.com/uhppoted/uhppoted-lib-rs/workflows/build/badge.svg)

<div align="center">

_The primary repository for this project is hosted on codeberg: https://codeberg.org/uhppoted/uhppoted-lib-rs_

_The [github repository](https://github.com/uhppoted/uhppoted-lib-rs) will be kept up to date and maintained as a courtesy and for archival
releases but please use _codeberg_ for reporting issues, etc._
</div>


# uhppoted-lib-rs

Rust crate for interfacing to the UHPPOTE access controllers.

A basic example CLI illustrating the use of the library can be found in the
[examples](https://codeberg.org/uhppoted/uhppoted-lib-rs/tree/main/examples/cli) folder.


## Release Notes

_In Development_


## Installation


## Development

Requirements:
- rustc 1.99.1+
- cargo 1.99.1+
- clippy 0.0.302+


### Building from source

Assuming you have `rustc`, `cargo` and `make` installed:

```
git clone https://codeberg.org/uhppoted/uhppoted-lib-rs.git
cd uhppoted-lib-rs
make build-all
```

If you prefer building manually:
```
git clone https://codeberg.org/uhppoted/uhppoted-lib-rs.git
cd uhppoted-lib-rs
cd uhppoted && cargo build
cd ..
cd examples/cli && cargo build
```

## API

The API is documented in the [API.md](API.md) file - for convenience the available functions are listed below:

- [`find_controllers`](API.md#find_controllers)
- [`get_controller`](API.md#get_controller)
- [`set_ipv4`](API.md#set_ipv4)
- [`get_time`](API.md#get_time)
- [`set_time`](API.md#set_time)
- [`get_listener`](API.md#get_listener)
- [`set_listener_addr_port`](API.md#set_listener_addr_port)
- [`get_door`](API.md#get_door)
- [`set_door`](API.md#set_door)
- [`set_door_passcodes`](API.md#set_door_passcodes)
- [`open_door`](API.md#open_door)
- [`get_status`](API.md#get_status)
- [`get_cards`](API.md#get_cards)
- [`get_card`](API.md#get_card)
- [`get_card_at_index`](API.md#get_card_at_index)
- [`put_card`](API.md#put_card)
- [`delete_card`](API.md#delete_card)
- [`delete_all_cards`](API.md#delete_all_cards)
- [`get_event`](API.md#get_event)
- [`get_event_index`](API.md#get_event_index)
- [`set_event_index`](API.md#set_event_index)
- [`record_special_events`](API.md#record_special_events)
- [`get_time_profile`](API.md#get_time_profile)
- [`set_time_profile`](API.md#set_time_profile)
- [`clear_time_profiles`](API.md#clear_time_profiles)
- [`add_task`](API.md#add_task)
- [`refresh_task_list`](API.md#refresh_task_list)
- [`clear_task_list`](API.md#clear_task_list)
- [`set_pc_control`](API.md#set_pc_control)
- [`set_interlock`](API.md#set_interlock)
- [`activate_keypads`](API.md#activate_keypads)
- [`get_anti_passback`](API.md#get_anti_passback)
- [`set_anti_passback`](API.md#set_anti_passback)
- [`set_first_card`](API.md#set_first_card)
- [`restore_default_parameters`](API.md#restore_default_parameters)


## License

MIT License

Copyright (c) 2026 uhppoted

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

[MIT](https://codeberg.org/uhppoted/uhpoted-lib-rs/blob/master/LICENSE). 

