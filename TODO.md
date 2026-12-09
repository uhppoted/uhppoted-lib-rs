# TODO

## In Progress

cf. https://codeberg.org/uhppoted/uhppoted/issues/12

- [ ] docstrings

- [x] CLI
    - [x] --debug: set log level
    - [x] rename enums to e.g. CmdFindControllers
    - [x] rename e.g. FindControllersArgs to FindControllers
    - [x] ~~main::cmd.handle()~~

- [ ] integration tests
    - [ ] listen
    - [ ] get-time-profile::ProfileNotFound

- [ ] codegen
    - [x] decode: invalid SOM unit tests
    - [x] decode: invalid opcode unit tests
    - [x] README
    - [ ] API.md
    - [ ] get-listener-address:port
    - [ ] replace args.comma with 'join'

- (?) move decode interface to decode.rs
- (?) decode functions to codec.rs
- (?) rework pack_xxx as trait
- (?) rework unpack_xxx as trait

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
- [x] record-special-events
- [x] get-time-profile
- [x] set-time-profile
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
- [ ] listen


## To Be Done

