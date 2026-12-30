# API

- [`find_controllers`](#find_controllers)
- [`get_controller`](#get_controller)
- [`set_ipv4`](#set_ipv4)
- [`get_time`](#get_time)
- [`set_time`](#set_time)
- [`get_listener`](#get_listener)
- [`set_listener`](#set_listener)
- [`get_door`](#get_door)
- [`set_door`](#set_door)
- [`set_door_passcodes`](#set_door_passcodes)
- [`open_door`](#open_door)
- [`get_status`](#get_status)
- [`get_cards`](#get_cards)
- [`get_card`](#get_card)
- [`get_card_by_index`](#get_card_by_index)
- [`put_card`](#put_card)
- [`delete_card`](#delete_card)
- [`delete_all_cards`](#delete_all_cards)
- [`get_event`](#get_event)
- [`get_event_index`](#get_event_index)
- [`set_event_index`](#set_event_index)
- [`record_special_events`](#record_special_events)
- [`get_time_profile`](#get_time_profile)
- [`set_time_profile`](#set_time_profile)
- [`clear_time_profiles`](#clear_time_profiles)
- [`add_task`](#add_task)
- [`refresh_tasklist`](#refresh_tasklist)
- [`clear_tasklist`](#clear_tasklist)
- [`set_pc_control`](#set_pc_control)
- [`set_interlock`](#set_interlock)
- [`activate_keypads`](#activate_keypads)
- [`get_anti_passback`](#get_anti_passback)
- [`set_anti_passback`](#set_anti_passback)
- [`set_firstcard`](#set_firstcard)
- [`restore_default_parameters`](#restore_default_parameters)


- [`ControllerRecord`](#controllerrecord)
- [`DoorRecord`](#doorrecord)
- [`StatusRecord`](#statusrecord)
- [`Door`](#door)
- [`Alarms`](#alarms)
- [`CardRecord`](#cardrecord)
- [`EventRecord`](#eventrecord)
- [`TimeProfile`](#timeprofile)
- [`TimeSegment`](#timesegment)
- [`Task`](#task)
- [`Firstcard`](#firstcard)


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

### `find_controllers`

Retrieves a list of all UHPPOTE controllers accessible via UDP broadcast on the local LAN. The returned list contains all 
controllers that replied within the time limit and may be empty.

```
pub fn find_controllers(cfg: &Config, timeout: Duration) -> Result<Vec<ControllerRecord>>

where:
- cfg           network configuration
- timeout       time limit on waiting for a response
```
Returns `Ok(Vec<ControllerRecord>)` or `Error`.


### `get_controller`

Retrieves the controller network configuration and firmware version for a controller.

```
pub fn get_controller(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<ControllerRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(ControllerRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_ipv4`

Sets the controller IPv4 address, netmask and gateway.

```
pub fn set_ipv4(cfg: &Config, controller: controller::ControllerRef, address: Ipv4Addr, netmask: Ipv4Addr, gateway: Ipv4Addr, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- address       controller IPv4 address
- netmask       controller IPv4 subnet mask
- gateway       network gateway IPv4 address
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_time`

Retrieves the controller date and time.

```
pub fn get_time(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<NaiveDateTime>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(NaiveDateTime)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_time`

Sets the controller date and time.

```
pub fn set_time(cfg: &Config, controller: controller::ControllerRef, datetime: NaiveDateTime, timeout: Duration) -> Result<NaiveDateTime>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- datetime      date/time (yyyy-mm-dd HH:MM)
- timeout       time limit on waiting for a response
```
Returns `Ok(NaiveDateTime)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_listener`

Retrieves the controller event listener IPv4 address:port and the auto-update interval.

```
pub fn get_listener(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<(SocketAddrV4, u8)>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok((SocketAddrV4, u8))` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_listener`

Sets the controller event listener IPv4 address:port and the auto-update interval.

```
pub fn set_listener(cfg: &Config, controller: controller::ControllerRef, listener: SocketAddrV4, interval: u8, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- listener      event listener IPv4 address:port
- interval      auto-send interval (seconds, 0 for no auto-send)
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_door`

Retrieves a controller door control mode and open delay.

```
pub fn get_door(cfg: &Config, controller: controller::ControllerRef, door: u8, timeout: Duration) -> Result<DoorRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- door          door ID [1..4]
- timeout       time limit on waiting for a response
```
Returns `Ok(DoorRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_door`

Sets a controller door control mode and open delay.

```
pub fn set_door(cfg: &Config, controller: controller::ControllerRef, door: u8, mode: DoorMode, delay: u8, timeout: Duration) -> Result<DoorRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- door          door ID [1..4]
- mode          door control mode (controlled, normally open or normally closed)
- delay         door open delay (seconds)
- timeout       time limit on waiting for a response
```
Returns `Ok(DoorRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse
- InvalidDoorMode


### `set_door_passcodes`

Sets the supervisor override codes for a controller door. Configures the door to use the first four valid passcodes (i.e. 
in the range [1..999999]) in the list of passcodes.

```
pub fn set_door_passcodes(cfg: &Config, controller: controller::ControllerRef, door: u8, passcodes: Vec<u32>, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- door          door ID [1..4]
- passcodes     list of passcodes, where a valid passcode is [0..999999]
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `open_door`

Remotely unlocks a controller door.

```
pub fn open_door(cfg: &Config, controller: controller::ControllerRef, door: u8, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- door          door ID [1..4]
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_status`

Retrieves the current controller state and most recent event (if any) from a controller.

```
pub fn get_status(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<StatusRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(StatusRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_cards`

Retrieves the number of cards stored on a controller.

```
pub fn get_cards(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<u32>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(u32)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_card`

Retrieves the stored record for a card number from a controller.

```
pub fn get_card(cfg: &Config, controller: controller::ControllerRef, card_number: u32, timeout: Duration) -> Result<CardRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- card_number   card number
- timeout       time limit on waiting for a response
```
Returns `Ok(CardRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse
- CardNotFound


### `get_card_by_index`

Retrieves the stored card record at a given index from a controller.

```
pub fn get_card_by_index(cfg: &Config, controller: controller::ControllerRef, card_index: u32, timeout: Duration) -> Result<CardRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- card_index    index of card record
- timeout       time limit on waiting for a response
```
Returns `Ok(CardRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse
- CardNotFound
- CardDeleted


### `put_card`

Adds or updates a card record on a controller.

```
pub fn put_card(cfg: &Config, controller: controller::ControllerRef, card: CardRecord, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- card          card start/end dates, access permissions, PIN and first-card privileges
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `delete_card`

Deletes the card record for the corresponding card number from a controller.

```
pub fn delete_card(cfg: &Config, controller: controller::ControllerRef, card_number: u32, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- card_number   card number
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `delete_all_cards`

Deletes all card records from a controller.

```
pub fn delete_all_cards(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_event`

Retrieves the controller event at the requested index.

```
pub fn get_event(cfg: &Config, controller: controller::ControllerRef, event_index: u32, timeout: Duration) -> Result<CardRecord>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- event_index   index of event
- timeout       time limit on waiting for a response
```
Returns `Ok(CardRecord)` or `Error`.

Errors:
- Timeout
- InvalidResponse
- EventNotFound
- EventOverwritten


### `get_event_index`

Retrieves the 'downloaded event' index from the controller.

```
pub fn get_event_index(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<u32>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(u32)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_event_index`

Sets the 'downloaded event' index for the controller.

```
pub fn set_event_index(cfg: &Config, controller: controller::ControllerRef, event_index: u32, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- event_index   index of event
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `record_special_events`

Enables/disables additional events i.e. door locked/unlocked, warnings, etc.

```
pub fn record_special_events(cfg: &Config, controller: controller::ControllerRef, enable: bool, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- enable        enables/disables logging of additional events
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_time_profile`

Retrieves the requested time profile from a controller.

```
pub fn get_time_profile(cfg: &Config, controller: controller::ControllerRef, time_profile_id_[2_254]: u8, timeout: Duration) -> Result<TimeProfile>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- time_profile_id_[2_254]  ID of time profile [2..254] (0 is reserved for 'no access', 1 is reserved for '24/7 access', 255 is reserved for system use)
- timeout       time limit on waiting for a response
```
Returns `Ok(TimeProfile)` or `Error`.

Errors:
- Timeout
- InvalidResponse
- TimeProfileNotFound


### `set_time_profile`

Adds or updates a time profile on a controller.

```
pub fn set_time_profile(cfg: &Config, controller: controller::ControllerRef, time_profile: TimeProfile, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- time_profile  time profile start/end dates, weekdays and time segments
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `clear_time_profiles`

Deletes all time profiles from a controller.

```
pub fn clear_time_profiles(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<TimeProfile>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(TimeProfile)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `add_task`

Creates or updates a scheduled task on a controller. The task is pending until activated by the refresh-tasklist command.

```
pub fn add_task(cfg: &Config, controller: controller::ControllerRef, task: Task, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- task          scheduled task type, door, start/end dates, weekdays and scheduled time
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `refresh_tasklist`

Moves all pending scheduled tasks to the active tasks list.

```
pub fn refresh_tasklist(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `clear_tasklist`

Deletes all pending and active scheduled tasks.

```
pub fn clear_tasklist(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_pc_control`

Enables/disables remote access control. If enabled, the access controller will revert to local access control management 
if no message is received from the host for 30 seconds.

```
pub fn set_pc_control(cfg: &Config, controller: controller::ControllerRef, interlock: bool, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- interlock     enables/disables remote access control.
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_interlock`

Configures a controller door interlock mode.

```
pub fn set_interlock(cfg: &Config, controller: controller::ControllerRef, interlock: Interlock, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- interlock     interlock mode (no interlock, doors 1&2, doors 3&4, doors 1&2 and doors 3&4, doors 1&2&3 or doors 1&2&3&4).
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `activate_keypads`

Enables/disables the keypads associated with a card reader.

```
pub fn activate_keypads(cfg: &Config, controller: controller::ControllerRef, keypads: Vec<u8>, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- keypads       list of doors [1..4] for which keypads should be activated. Any keypads not listed are deactivated.
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `get_anti_passback`

Retrieves a controller's anti-passback mode.

```
pub fn get_anti_passback(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<AntiPassback>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(AntiPassback)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_anti_passback`

Sets a controller anti-passback mode.

```
pub fn set_anti_passback(cfg: &Config, controller: controller::ControllerRef, antipassback: AntiPassback, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- antipassback  anti-passback mode (none, readers 1&2;3&4, readers (1,3)&(2,4), readers 1&(2,3), readers 1&(2,3,4).
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `set_firstcard`

Configures the firstcard mode for a controller door.

```
pub fn set_firstcard(cfg: &Config, controller: controller::ControllerRef, door: u8, firstcard: FirstCard, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- door          door ID [1..4]
- firstcard     first-card configuration for a door (start/end time, active/inactive modes and weekdays).
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### `restore_default_parameters`

Resets the controller to the manufacturer defaults.

```
pub fn restore_default_parameters(cfg: &Config, controller: controller::ControllerRef, timeout: Duration) -> Result<bool>

where:
- cfg           network configuration
- controller    controller serial number or Controller struct
- timeout       time limit on waiting for a response
```
Returns `Ok(bool)` or `Error`.

Errors:
- Timeout
- InvalidResponse


### structs

#### `ControllerRecord`
```
controller       u32                  controller serial number
address          Ipv4Addr             controller IPv4 network address
subnet_mask      Ipv4Addr             controller IPv4 subnet mask
gateway          Ipv4Addr             network gateway IPv4 address
MAC              string               controller MAC address (e.g. 52:fd:fc:07:21:82)
version          string               firmware version (e.g. v6.62)
date             NaiveDate            firmware release date (e.g. 2020-03-12)
```

#### `DoorRecord`
```
door             u8                   door ID [1..4]
mode             DoorMode             'controlled', 'normally open' or 'normally closed'
delay            u8                   delay (seconds) door remains unlocked
```

#### `StatusRecord`
```
system_datetime  NaiveDateTime        current controller date/time
system_error     u8                   controller system error code (0 if none)
system_info      u8                   (no idea)
doors            HashMap<u8>{Door}    door states (open/closed, locked/unlocked, button pressed)
alarms           AlarmRecord          active alarms
event            Option<Event>        most recent event (if any)
```

#### `Door`
```
open             bool                 true if the door is open
unlocked         bool                 true if the door is unlocked
button           bool                 true if the pushbutton for the door is pressed
```

#### `Alarms`
```
flags            u8                   bitset of active alarms
fire             bool                 true if the fire alarm is active
lock_forced      bool                 true if a door lock has been forced
```

#### `CardRecord`
```
card_number      u32                  card number
start_date       NaiveDate            date from which the card is active (inclusive)
end_date         NaiveDate            date after which the card is no longer active
permissions      Permissions          access permissions
PIN              u32                  reader PIN code [0..999999] (0 is 'none')
firstcard        FirstCardPrivileges  doors for which the card has first-card privileges
```

#### `EventRecord`
```
controller       u32                  controller serial number
index            u32                  event ID
event            EventType            event type
timestamp        NaiveDateTime        time of occurrence
door             u8                   door ID [1..4]
direction        Direction            IN or OUT (for 'swipe' and 'access' events)
card             u32                  card number (for 'swipe' and 'access' events)
granted          bool                 access granted (for 'swipe' and 'access' events)
reason           EventReason          extended event type
```

#### `TimeProfile`
```
profile_id       u8                   time profile ID [2..254]
start_date       NaiveDate            date from which the profile is active (inclusive)
end_date         NaiveDate            date after which the profile is no longer active
weekdays         Weekdays             list of weekdays on which the profile is active
segments         Vec<Segment>         up to 3 time segments during which the profile is active
linked_profile   u8                   profile ID of profile used to extend the list of time segments (0 for none)
```

#### `TimeSegment`
```
start_time       NaiveTime            start time from which segment is valid (inclusive)
end_time         NaiveTime            time after which the segment is no longer valid
```

#### `Task`
```
task             TaskType             predefined task type
door             u8                   door ID [1..4] for the task action
start_date       NaiveDate            date from which the task is enabled (inclusive)
end_date         NaiveDate            date after which the task is no longer enabled
weekdays         Weekdays             list of weekdays on which the profile is active
start_time       NaiveTime            time at which task is scheduled
more_cards       u8                   number of additional cards allowed for the MORE CARDS task
```

#### `Firstcard`
```
start_time       NaiveTime            time from which a first-card swipe is valid
end_time         NaiveTime            time after which a first-card swipe is no longer valid
active_mode      DoorMode             door control mode after first-card swipe
inactive_mode    DoorMode             door control mode when waiting for a first-card swipe
weekdays         Weekdays             list of weekdays on which the profile is active
```

