# TODO

## In Progress

cf. https://codeberg.org/uhppoted/uhppoted/issues/12

- [x] udp::broadcast send-to-self
- [x] decode trait
- [x] decode validate macro
- [x] config builder
- [x] codegen - just use Go
- [x] copy _remaining_ lambda to udp.rs
- [x] copy _loop_ from _tcp.rs_
- [x] CHANGELOG
- [x] io::ErrorKind::ConnectionReset for TCP/UDP sendto
- [x] door mode enum
- [x] event type enum
- [x] event direction enum
- [x] event reason enum

- [ ] README API summary
- [ ] API.md
- [ ] docstrings

- [ ] CLI
    - [x] clean up/restructure
    - [ ] --debug: set log level
    - (?) only log if debug

- [ ] integration tests
    - [x] broadcast
    - [x] connected UDP
    - [x] TCP
    - [x] timeouts
    - [x] invalid SOM
    - [x] invalid opcode
    - [x] incorrect controller
    - [x] set TIMEOUT to 500
    - [ ] listen

- [ ] codegen
    - [x] decode: invalid SOM unit tests
    - [ ] decode: invalid opcode unit tests
    - [ ] get-listener-address:port
    - [ ] replace args.comma with 'join'

- (?) move decode interface to decode.rs
- (?) decode functions to codec.rs

- [x] find-controllers
- [x] get-controller
- [x] set-IPv4
- [x] get-time
- [x] set-time
- [x] get-listener
- [x] set-listener
- [x] get-door
- [x] set-door
- [x] set-door-passcodes
- [x] open-door
- [x] get-status
- [x] get-cards
- [x] get-card
- [x] get-card-at-index
- [x] put-card
- [x] delete-card
- [x] delete-all-cards
- [x] get-event
- [x] get-event-index
- [x] set-event-index
- [ ] record-special-events
- [ ] get-time-profile
- [ ] set-time-profile
- [ ] clear-time-profiles
- [ ] add-task
- [ ] refresh-tasklist
- [ ] clear-tasklist
- [ ] set-pc-control
- [ ] set-interlock
- [ ] activate-keypads
- [ ] get-antipassback
- [ ] set-antipassback
- [ ] set-firstcard
- [ ] restore-default-parameters


## To Be Done

