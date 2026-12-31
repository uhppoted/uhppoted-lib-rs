#![warn(missing_docs)]

use chrono::{NaiveDateTime, NaiveTime, Weekday};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Error types and error-handling utilities provided by the library.
#[path = "error.rs"]
pub mod error;

/// Request encoding functions.
#[path = "codec/encode.rs"]
pub(crate) mod encode;

/// Reply decode functions.
#[path = "codec/decode.rs"]
pub(crate) mod decode;

/// UDP and TCP/IP network transports common functions.
#[path = "net/net.rs"]
pub(crate) mod net;

/// UDP network transport.
#[path = "net/udp.rs"]
pub(crate) mod udp;

/// TCP/IP network transport.
#[path = "net/tcp.rs"]
pub(crate) mod tcp;

/// struct definitions.
#[path = "structs.rs"]
pub(crate) mod structs;

/// enum type coercions.
#[path = "enums.rs"]
pub(crate) mod enums;

/// controller type coercions.
#[path = "controller.rs"]
pub(crate) mod controller;

/// 64 byte message packet.
pub(crate) type Msg = [u8; 64];

/// Network configuration for an API function.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// IPv4 bind address:port (defaults to 0.0.0.0:0)
    pub bind: SocketAddrV4,
    /// IPv4 UDP broadcast address:port (defaults to 255.255.255.255.60000)
    pub broadcast: SocketAddrV4,
    /// IPv4 event listener address:port (defaults to 0.0.0.0:60001)
    pub listen: SocketAddrV4,
}

/// Container struct for a controller ID, IPv4 address and transport.
#[derive(Clone, Copy, Debug)]
pub struct Controller {
    /// Controller serial number
    pub controller: u32,
    /// Controller IPv4 address:port
    pub address: Option<std::net::SocketAddrV4>,
    /// UDP or TCP/IP network transport option (defaults to UDP)
    pub transport: Option<Transport>,
}

pub type Transport = controller::Transport;
pub type Result<T> = std::result::Result<T, error::Error>;
pub type Error = error::Error;

pub type ControllerRecord = structs::ControllerRecord;
pub type StatusRecord = structs::StatusRecord;
pub type DoorRecord = structs::DoorRecord;
pub type CardRecord = structs::CardRecord;
pub type EventRecord = structs::EventRecord;
pub type TimeProfile = structs::TimeProfile;
pub type Task = structs::Task;
pub type FirstCard = structs::FirstCard;
pub type ListenEvent = structs::ListenEvent;

pub type Doors = structs::Doors;
pub type Alarms = structs::Alarms;
pub type Event = structs::Event;
pub type Segment = structs::Segment;

/// Door control mode enum.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DoorMode {
    /// door is permanently unlocked
    NormallyOpen,
    /// door is permanently locked
    NormallyClosed,
    /// access is by card swipe/keypad/pushbutton
    Controlled,
    // requires a card with first-card privilege (set-firstcard API only)
    FirstCardOnly,
}

/// Task enum.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TaskType {
    /// set door control mode to controlled
    DoorControlled,
    /// set door control mode to normally-open
    DoorNormallyOpen,
    /// set door control mode to normally-closed
    DoorNormallyClosed,
    /// disable time profiles attached to door
    DisableTimeProfile,
    /// enabled time profiles attached to door
    EnableTimeProfile,
    /// allow card swipe without PIN
    CardNoPassword,
    /// require a PIN only when swiping in
    CardInPassword,
    /// require a PIN when swiping in or out
    CardInOutPassword,
    /// allow a card to grant access to the next N cards
    EnableMoreCards,
    /// disallow letting a card grant access to the next N cards
    DisableMoreCards,
    /// (absolutely no idea)
    TriggerOnce,
    /// disable door pushbutton
    DisablePushButton,
    /// enable door pushbutton
    EnablePushButton,
}

/// Interlock mode enum.
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Interlock {
    /// no door interlocks
    NoInterlock,
    /// doors 1 and 2 interlocked
    Doors1And2,
    /// doors 3 and 4 interlocked
    Doors3And4,
    /// doors 1 and 2 interlocked, doors 2 and 4 interlocked
    Doors1And2AndDoors3And4,
    /// doors 1,2 and 3 interlocked
    Doors1And2And3,
    /// doors 1,2,3 and 4 interlocked
    Doors1And2And3And4,
}

/// Anti-passback mode enum.
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum AntiPassback {
    /// no anti-passback check on card swipe
    NoAntiPassback,
    /// anti-passback check on readers 1 & 2 and also on readers 3 & 4
    Readers1And2AndReaders3And4,
    /// anti-passback check on readers 1 or 3 and 2 or 4
    Readers1Or3AndReaders2Or4,
    /// anti-passback check on readers 1 and 2 or 3
    Reader1AndReaders2Or3,
    /// anti-passback check on readers 1 and 2,3 or 4
    Reader1AndReaders2Or3Or4,
}

macro_rules! validate {
    ($controller:expr, $id: expr) => {
        if $controller != $id {
            return Err(error::ErrorKind::InvalidResponse.into());
        }
    };
}

/// Searches the local network for UHPPOTE access controllers.
///
/// Returns a list of all controllers that responded to a broadcast `get-controller`
/// request with the time limit. Invalid responses are silently ignored.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to broadcast the request.
/// * `timeout` - Maximum time to wait for controller responses.
///
/// # Returns
///
/// Returns a vector of discovered [`ControllerRecord`]s on success, or an
/// error if the broadcast request fails.
///
/// # Examples
///
/// ```no_run
/// let controllers = find_controllers(&cfg, Duration::from_secs(2))?;
/// ```
pub fn find_controllers(cfg: &Config, timeout: Duration) -> Result<Vec<ControllerRecord>> {
    let request = encode::get_controller_request(0)?;

    match udp::broadcast(cfg, &request, timeout) {
        Ok(replies) => Ok(replies
            .iter()
            .map(decode::get_controller_response)
            .filter_map(|reply| reply.ok())
            .map(|response| ControllerRecord {
                controller: response.controller,
                ip_address: response.ip_address,
                subnet_mask: response.subnet_mask,
                gateway: response.gateway,
                MAC_address: response.MAC_address,
                version: response.version,
                date: response.date,
            })
            .collect::<Vec<_>>()),

        Err(e) => Err(e),
    }
}

/// Retrieves the network configuration and firmware version for an access controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose information is requested.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`ControllerRecord`] containing:
/// - controller IPv4 address, subnet mask and configured gateway IPv4 address
/// - controller MAC address
/// - firmware version and date
///
/// Returns an error if the request fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let record = get_controller(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn get_controller<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    timeout: Duration,
) -> Result<ControllerRecord> {
    let id = controller.id();
    let request = encode::get_controller_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_controller_response(&reply)?;

    validate!(response.controller, id);

    Ok(ControllerRecord {
        controller: response.controller,
        ip_address: response.ip_address,
        subnet_mask: response.subnet_mask,
        gateway: response.gateway,
        MAC_address: response.MAC_address,
        version: response.version,
        date: response.date,
    })
}

/// Configures a controller's IPv4 network settings.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose network settings are updated.
/// * `address` - IPv4 address to assign to the controller.
/// * `netmask` - Subnet mask to assign to the controller.
/// * `gateway` - Default gateway to assign to the controller.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true`.
///
/// # Examples
///
/// ```no_run
/// let ok = set_IPv4(
///     &cfg,
///     controller,
///     address,
///     netmask,
///     gateway,
///     Duration::from_secs(2),
/// )?;
/// ```
#[allow(non_snake_case)]
pub fn set_IPv4<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    address: Ipv4Addr,
    netmask: Ipv4Addr,
    gateway: Ipv4Addr,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::set_IPv4_request(id, address, netmask, gateway)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_IPv4_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Retrieves the current date and time from a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose date and time are requested.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns the controller's current date and time, or an error if the
/// request fails or the response is invalid..
///
/// # Examples
///
/// ```no_run
/// let datetime = get_time(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn get_time<T: controller::ControllerRef>(cfg: &Config, controller: T, timeout: Duration) -> Result<NaiveDateTime> {
    let id = controller.id();
    let request = encode::get_time_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_time_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.date_time)
}

/// Sets a controller date and time.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose clock is updated.
/// * `datetime` - Date and time to set on the controller.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns the controller date and time or an error if the command fails or the response
/// is invalid.
///
/// # Examples
///
/// ```no_run
/// let datetime = set_time(&cfg, controller, datetime, Duration::from_secs(2))?;
/// ```
pub fn set_time<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    datetime: NaiveDateTime,
    timeout: Duration,
) -> Result<NaiveDateTime> {
    let id = controller.id();
    let request = encode::set_time_request(id, datetime)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_time_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.date_time)
}

/// Retrieves the controller event listener address:port and auto-send interval.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose listener settings are requested.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a tuple containing the listener's IPv4 socket address:port and the
/// auto-send interval (seconds). Returns an error if the command fails or the
/// response is invalid.
///
/// # Examples
///
/// ```no_run
/// let (listener, interval) = get_listener(
///     &cfg,
///     controller,
///     Duration::from_secs(2),
/// )?;
/// ```
pub fn get_listener<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    timeout: Duration,
) -> Result<(SocketAddrV4, u8)> {
    let id = controller.id();
    let request = encode::get_listener_addr_port_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_listener_addr_port_response(&reply)?;

    validate!(response.controller, id);

    Ok((response.listener, response.interval))
}

/// Sets the controller event listener address:port and auto-send interval.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose listener settings are requested.
/// * `listener` - IPv4 address:port to which to send events.
/// * `interval` - Interval (seconds) at which the controller sends its current status to the
///   event listener (0 disables auto-send).
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if set or an error if the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = set_listener(
///     &cfg,
///     controller,
///     SocketAddrV4::from("192.168.1.100:60001"),
///     5,
///     Duration::from_secs(2),
/// )?;
/// ```
pub fn set_listener<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    address: SocketAddrV4,
    interval: Option<u8>,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::set_listener_addr_port_request(id, address, interval.unwrap_or(0))?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_listener_addr_port_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Retrieves the control mode and unlock delay for a controller manaaged door.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller from which the door configuration is requested.
/// * `door` - Door ID [1..4].
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`DoorRecord`] with the door ID, control mode and unlock delay. Returns an error if
/// the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let record = get_door(&cfg, controller, 1, Duration::from_secs(2))?;
/// ```
pub fn get_door<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    door: u8,
    timeout: Duration,
) -> Result<DoorRecord> {
    let id = controller.id();
    let request = encode::get_door_request(id, door)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_door_response(&reply)?;

    validate!(response.controller, id);

    if response.door != door {
        return Err(error::ErrorKind::InvalidResponse.into());
    }

    Ok(DoorRecord {
        door: response.door,
        mode: response.mode.try_into()?,
        delay: response.delay,
    })
}

/// Sets the control mode and unlock delay for a controller managed door.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose door configuration is updated.
/// * `door` - Number of the door to configure.
/// * `mode` - Door control mode.
/// * `delay` - Unlock delay (seconds).
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`DoorRecord`] with the door ID, control mode and unlock delay. Returns an error if
/// the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let record = set_door(
///     &cfg,
///     controller,
///     1,
///     DoorMode::NormallyClosed,
///     5,
///     Duration::from_secs(2),
/// )?;
/// ```
pub fn set_door<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    door: u8,
    mode: DoorMode,
    delay: u8,
    timeout: Duration,
) -> Result<DoorRecord> {
    let id = controller.id();
    let request = encode::set_door_request(id, door, mode, delay)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_door_response(&reply)?;

    validate!(response.controller, id);

    if response.door != door {
        return Err(error::ErrorKind::InvalidResponse.into());
    }

    Ok(DoorRecord {
        door: response.door,
        mode: response.mode.try_into()?,
        delay: response.delay,
    })
}

/// Sets the supervisor override passcodes for a controlled managed door.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose door passcodes are updated.
/// * `door` - Number of the door whose passcodes are configured.
/// * `passcodes` - List of overrides passcodes [1..9999999] (only the first four valid passcodes are used).
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the passcodes were updated or an error if the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = set_door_passcodes(
///     &cfg,
///     controller,
///     1,
///     vec![123456, 234567, 345678],
///     Duration::from_secs(2),
/// )?;
/// ```
pub fn set_door_passcodes<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    door: u8,
    passcodes: Vec<u32>,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();

    let mut it = passcodes.into_iter().filter(|p| (1..=999_999).contains(p));

    let passcode1 = it.next().unwrap_or(0);
    let passcode2 = it.next().unwrap_or(0);
    let passcode3 = it.next().unwrap_or(0);
    let passcode4 = it.next().unwrap_or(0);

    let request = encode::set_door_passcodes_request(id, door, passcode1, passcode2, passcode3, passcode4)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_door_passcodes_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Remotely unlocks a controller managed door.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller on which the door is opened.
/// * `door` - Door ID [1..4].
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` on unlocking the door, `false` if the door could not be unlocked. Returns an error if
/// the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = open_door(&cfg, controller, 1, Duration::from_secs(2))?;
/// ```
pub fn open_door<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    door: u8,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::open_door_request(id, door)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::open_door_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Retrieves the current status of a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose status is requested.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`StatusRecord`] containing the controller's current status.
/// Returns an error if the command fails or if the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let status = get_status(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn get_status<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    timeout: Duration,
) -> Result<StatusRecord> {
    let id = controller.id();
    let request = encode::get_status_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_status_response(&reply)?;

    validate!(response.controller, id);

    let event = if response.event_index > 0 {
        Some(Event {
            index: response.event_index,
            event: response.event_type.into(),
            access_granted: response.event_access_granted,
            door: response.event_door,
            direction: response.event_direction.into(),
            card: response.event_card,
            timestamp: response.event_timestamp,
            reason: response.event_reason.into(),
        })
    } else {
        None
    };

    Ok(StatusRecord {
        system_datetime: NaiveDateTime::new(response.system_date, response.system_time),
        system_error: response.system_error,
        system_special_info: response.special_info,

        doors: Doors {
            open: HashMap::from([
                (1, response.door_1_open),
                (2, response.door_2_open),
                (3, response.door_3_open),
                (4, response.door_4_open),
            ]),

            button: HashMap::from([
                (1, response.door_1_button),
                (2, response.door_2_button),
                (3, response.door_3_button),
                (4, response.door_4_button),
            ]),

            unlocked: HashMap::from([
                (1, (response.relays & 0x01) == 0x01),
                (2, (response.relays & 0x02) == 0x02),
                (3, (response.relays & 0x04) == 0x04),
                (4, (response.relays & 0x08) == 0x08),
            ]),
        },

        alarms: Alarms {
            flags: response.inputs,
            fire: (response.inputs & 0x01) == 0x01,
            lock_forced: (response.inputs & 0x02) == 0x02,
        },

        event,
    })
}

/// Retrieves the number of cards stored on a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose card count is requested.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns the number of cards stored on the controller. Returns an error if
/// the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let cards = get_cards(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn get_cards<T: controller::ControllerRef>(cfg: &Config, controller: T, timeout: Duration) -> Result<u32> {
    let id = controller.id();
    let request = encode::get_cards_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_cards_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.cards)
}

/// Retrieves the card record for an access card from a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller from which the card is requested.
/// * `card` - Card number.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`CardRecord`] with the start and end dates, access permissions,
/// PIN and first-card privileges. Returns a ['CardNotFound`] error if there is
/// no corresponding card record on the controller, or an error if the command fails
/// or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let record = get_card(&cfg, controller, 123456, Duration::from_secs(2))?;
/// ```
pub fn get_card<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    card: u32,
    timeout: Duration,
) -> Result<CardRecord> {
    let id = controller.id();
    let request = encode::get_card_request(id, card)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_card_response(&reply)?;

    validate!(response.controller, id);

    if response.card != card && response.card != 0 {
        return Err(error::ErrorKind::InvalidResponse.into());
    }

    if response.card == 0 {
        return Err(error::ErrorKind::CardNotFound.into());
    }

    let start_date = response.start_date.ok_or(error::ErrorKind::InvalidStartDate)?;
    let end_date = response.end_date.ok_or(error::ErrorKind::InvalidEndDate)?;
    let pin: Option<u32> = (response.PIN != 0).then_some(response.PIN);

    Ok(CardRecord {
        card: response.card,
        start_date,
        end_date,
        permissions: HashMap::from([
            (1, response.door_1),
            (2, response.door_2),
            (3, response.door_3),
            (4, response.door_4),
        ]),
        PIN: pin,
        first_card: HashMap::from([
            (1, response.first_card & 0x01 == 0x01),
            (2, response.first_card & 0x02 == 0x02),
            (3, response.first_card & 0x04 == 0x04),
            (4, response.first_card & 0x08 == 0x08),
        ]),
    })
}

/// Retrieves the access card record stored at an index in a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller from which the card is requested.
/// * `index` - Index into controller card list.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`CardRecord`] with the start and end dates, access permissions,
/// PIN and first-card privileges. Returns a ['CardNotFound`] error if there is
/// no card record at the index on the controller, a [`CardDeleted`] error if the
/// card at the index has been deleted or an error if the command fails or the
/// response is invalid.
///
/// # Examples
///
/// ```no_run
/// let record = get_card_at_index(&cfg, controller, 1275, Duration::from_secs(2))?;
/// ```
pub fn get_card_at_index<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    index: u32,
    timeout: Duration,
) -> Result<CardRecord> {
    let id = controller.id();
    let request = encode::get_card_at_index_request(id, index)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_card_at_index_response(&reply)?;

    validate!(response.controller, id);

    if response.card == 0 {
        return Err(error::ErrorKind::CardNotFound.into());
    }

    if response.card == 0xffffffff {
        return Err(error::ErrorKind::CardDeleted.into());
    }

    let start_date = response.start_date.ok_or(error::ErrorKind::InvalidStartDate)?;
    let end_date = response.end_date.ok_or(error::ErrorKind::InvalidEndDate)?;
    let pin: Option<u32> = (response.PIN != 0).then_some(response.PIN);

    Ok(CardRecord {
        card: response.card,
        start_date,
        end_date,
        permissions: HashMap::from([
            (1, response.door_1),
            (2, response.door_2),
            (3, response.door_3),
            (4, response.door_4),
        ]),
        PIN: pin,
        first_card: HashMap::from([
            (1, response.first_card & 0x01 == 0x01),
            (2, response.first_card & 0x02 == 0x02),
            (3, response.first_card & 0x04 == 0x04),
            (4, response.first_card & 0x08 == 0x08),
        ]),
    })
}

/// Adds or updates an access card stored on a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose card database is updated.
/// * `card` - Card to add or update.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller successfully adds or updates the card,
/// `false` if the card was not added or updated. Returns an error if the
/// command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = put_card(&cfg, controller, card, Duration::from_secs(2))?;
/// ```
pub fn put_card<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    card: CardRecord,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let mut firstcard: u8 = 0;

    if card.first_card(1) {
        firstcard |= 0x01;
    }

    if card.first_card(2) {
        firstcard |= 0x02;
    }

    if card.first_card(3) {
        firstcard |= 0x04;
    }

    if card.first_card(4) {
        firstcard |= 0x08;
    }

    let request = encode::put_card_request(
        id,
        card.card,
        card.start_date,
        card.end_date,
        card.permission(1),
        card.permission(2),
        card.permission(3),
        card.permission(4),
        card.PIN.unwrap_or(0),
        firstcard,
    )?;

    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::put_card_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Deletes an access card from a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller from which the card is deleted.
/// * `card` - Number of the card to delete.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller deleted the card. Returns an error
/// if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = delete_card(&cfg, controller, 123456, Duration::from_secs(2))?;
/// ```
pub fn delete_card<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    card: u32,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::delete_card_request(id, card)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::delete_card_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Deletes all access cards from a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose card database is cleared.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller successfully deleted all cards. Returns an
/// error if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = delete_all_cards(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn delete_all_cards<T: controller::ControllerRef>(cfg: &Config, controller: T, timeout: Duration) -> Result<bool> {
    let id = controller.id();
    let request = encode::delete_cards_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::delete_all_cards_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Retrieves an event from a controller event log.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller from which the event is requested.
/// * `index` - Index of the event in the controller event log.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns an [`Event`] containing the requested event record. Returns [`EventNotFound`] if the
/// is not in range or [`EventOverwritten`] if the event record has been overwritten by a more recent
/// event. Returns an error if the command fails or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let event = get_event(&cfg, controller, 100, Duration::from_secs(2))?;
/// ```
pub fn get_event<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    index: u32,
    timeout: Duration,
) -> Result<Event> {
    let id = controller.id();
    let request = encode::get_event_request(id, index)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_event_response(&reply)?;

    validate!(response.controller, id);

    if response.event_type == 0 {
        return Err(error::ErrorKind::EventNotFound.into());
    }

    if response.event_type == 0xff {
        return Err(error::ErrorKind::EventOverwritten.into());
    }

    if response.index != index {
        return Err(error::ErrorKind::InvalidResponse.into());
    }

    Ok(Event {
        index: response.index,
        event: response.event_type.into(),
        timestamp: response.timestamp,
        door: response.door,
        direction: response.direction.into(),
        card: response.card,
        access_granted: response.access_granted,
        reason: response.reason.into(),
    })
}

/// Retrieves the downloaded event index from a controller.
///
/// The downloaded event index is maintained externally to the controller, to allow
/// applications to manage event downloads with continuity.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose event log index is requested.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns the current downloaded event index. Returns an error if the command failed,
/// or the response is invalid.
///
/// # Examples
///
/// ```no_run
/// let index = get_event_index(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn get_event_index<T: controller::ControllerRef>(cfg: &Config, controller: T, timeout: Duration) -> Result<u32> {
    let id = controller.id();
    let request = encode::get_event_index_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_event_index_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.index)
}

/// Sets the downloaded event index on a controller.
///
/// Paired with `get_event_index` it allows external applications to manage the
/// continuity of retrieved events.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose event log index is updated.
/// * `index` - Event log index to set.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the downloaded event index was updated. Returns an error if
/// the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = set_event_index(&cfg, controller, 100, Duration::from_secs(2))?;
/// ```
pub fn set_event_index<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    index: u32,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::set_event_index_request(id, index)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_event_index_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Enables or disables the logging of door open/close, door lock/unlock, etc events.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose special event recording is configured.
/// * `enable` - `true` to enable recording of special events, or `false` to disable it.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller enabled/disabled logging of special events. Returns an
/// error if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = record_special_events(
///     &cfg,
///     controller,
///     true,
///     Duration::from_secs(2),
/// )?;
/// ```
pub fn record_special_events<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    enable: bool,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::record_special_events_request(id, enable)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::record_special_events_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Retrieves a time profile from a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller from which the time profile is requested.
/// * `profile` - profile ID.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns a [`TimeProfile`] containing the requested time profile or [`ProfileNotFound`]
/// if there is no profile configured for the ID. Returns an error if the command failed or
/// the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let profile = get_time_profile(&cfg, controller, 17, Duration::from_secs(2))?;
/// ```
pub fn get_time_profile<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    profile: u8,
    timeout: Duration,
) -> Result<TimeProfile> {
    let id = controller.id();
    let request = encode::get_time_profile_request(id, profile)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_time_profile_response(&reply)?;

    validate!(response.controller, id);

    if response.profile == 0 {
        return Err(error::ErrorKind::ProfileNotFound.into());
    }

    if response.profile != profile {
        return Err(error::ErrorKind::InvalidResponse.into());
    }

    let weekdays: HashMap<Weekday, bool> = HashMap::from([
        (Weekday::Mon, response.monday),
        (Weekday::Tue, response.tuesday),
        (Weekday::Wed, response.wednesday),
        (Weekday::Thu, response.thursday),
        (Weekday::Fri, response.friday),
        (Weekday::Sat, response.saturday),
        (Weekday::Sun, response.sunday),
    ]);

    let mut segments: Vec<Segment> = vec![];

    if let Some(segment) = Segment::from(response.segment_1_start, response.segment_1_end) {
        segments.push(segment);
    }

    if let Some(segment) = Segment::from(response.segment_2_start, response.segment_2_end) {
        segments.push(segment);
    }

    if let Some(segment) = Segment::from(response.segment_3_start, response.segment_3_end) {
        segments.push(segment);
    }

    let linked = match response.linked_profile {
        0 => None,
        1 => None,
        _ => Some(response.linked_profile),
    };

    Ok(TimeProfile {
        profile: response.profile,
        start_date: response.start_date,
        end_date: response.end_date,
        weekdays,
        segments,
        linked,
    })
}

/// Creates or updates a time profile on a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose time profile is updated.
/// * `profile` - Time profile configuration to create or update.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller accepts the time profile. Returns an error if
/// the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = set_time_profile(&cfg, controller, profile, Duration::from_secs(2))?;
/// ```
pub fn set_time_profile<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    profile: TimeProfile,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let profile_id = profile.profile;

    let start_date = match profile.start_date {
        Some(date) => date,
        None => return Err(error::ErrorKind::InvalidStartDate.into()),
    };

    let end_date = match profile.end_date {
        Some(date) => date,
        None => return Err(error::ErrorKind::InvalidEndDate.into()),
    };

    let monday = profile.weekdays.get(&Weekday::Mon).copied().unwrap_or(false);
    let tuesday = profile.weekdays.get(&Weekday::Tue).copied().unwrap_or(false);
    let wednesday = profile.weekdays.get(&Weekday::Wed).copied().unwrap_or(false);
    let thursday = profile.weekdays.get(&Weekday::Thu).copied().unwrap_or(false);
    let friday = profile.weekdays.get(&Weekday::Fri).copied().unwrap_or(false);
    let saturday = profile.weekdays.get(&Weekday::Sat).copied().unwrap_or(false);
    let sunday = profile.weekdays.get(&Weekday::Sun).copied().unwrap_or(false);

    #[allow(clippy::get_first)]
    let segment1_start = profile.segments.get(0).map(|s| s.start).unwrap_or(NaiveTime::MIN);
    #[allow(clippy::get_first)]
    let segment1_end = profile.segments.get(0).map(|s| s.end).unwrap_or(NaiveTime::MIN);
    let segment2_start = profile.segments.get(1).map(|s| s.start).unwrap_or(NaiveTime::MIN);
    let segment2_end = profile.segments.get(1).map(|s| s.end).unwrap_or(NaiveTime::MIN);
    let segment3_start = profile.segments.get(2).map(|s| s.start).unwrap_or(NaiveTime::MIN);
    let segment3_end = profile.segments.get(2).map(|s| s.end).unwrap_or(NaiveTime::MIN);

    let linked = profile.linked.unwrap_or(0);

    let request = encode::set_time_profile_request(
        id,
        profile_id,
        start_date,
        end_date,
        monday,
        tuesday,
        wednesday,
        thursday,
        friday,
        saturday,
        sunday,
        segment1_start,
        segment1_end,
        segment2_start,
        segment2_end,
        segment3_start,
        segment3_end,
        linked,
    )?;

    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_time_profile_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Clears all time profiles configured on a controller.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose time profiles are cleared.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller cleared all time profiles. Returns an error
/// if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = clear_time_profiles(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn clear_time_profiles<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::clear_time_profiles_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::clear_time_profiles_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Adds a scheduled task to a controller. The task is 'pending' until
/// activated by a subsequent `refresh_tasklist` command.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller to which the task is added.
/// * `task` - Scheduled task configuration to add.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller add the task to the pending list of
/// tasks. Returns an error if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = add_task(&cfg, controller, task, Duration::from_secs(2))?;
/// ```
pub fn add_task<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    task: Task,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let task_id: u8 = task.task.into();
    let door = task.door;

    let start_date = match task.start_date {
        Some(date) => date,
        None => return Err(error::ErrorKind::InvalidStartDate.into()),
    };

    let end_date = match task.end_date {
        Some(date) => date,
        None => return Err(error::ErrorKind::InvalidEndDate.into()),
    };

    let monday = task.weekdays.get(&Weekday::Mon).copied().unwrap_or(false);
    let tuesday = task.weekdays.get(&Weekday::Tue).copied().unwrap_or(false);
    let wednesday = task.weekdays.get(&Weekday::Wed).copied().unwrap_or(false);
    let thursday = task.weekdays.get(&Weekday::Thu).copied().unwrap_or(false);
    let friday = task.weekdays.get(&Weekday::Fri).copied().unwrap_or(false);
    let saturday = task.weekdays.get(&Weekday::Sat).copied().unwrap_or(false);
    let sunday = task.weekdays.get(&Weekday::Sun).copied().unwrap_or(false);

    let start_time = match task.start_time {
        Some(time) => time,
        None => NaiveTime::MIN,
    };

    let more_cards = task.more_cards.unwrap_or(0);

    let request = encode::add_task_request(
        id, task_id, start_date, end_date, monday, tuesday, wednesday, thursday, friday, saturday, sunday, start_time,
        door, more_cards,
    )?;

    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::add_task_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Updates the active task list to include any pending scheduled tasks added with
/// `add_task`.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose task list is refreshed.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller refreshed the active task list. Returns
/// an error of the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = refresh_tasklist(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn refresh_tasklist<T: controller::ControllerRef>(cfg: &Config, controller: T, timeout: Duration) -> Result<bool> {
    let id = controller.id();
    let request = encode::refresh_task_list_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::refresh_task_list_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Clears the active task list as well as any pending tasks not yet added to the active
/// task list.
///
/// # Arguments
///
/// * `cfg` - Network configuration used to communicate with the controller.
/// * `controller` - Reference to the controller whose task list is refreshed.
/// * `timeout` - Maximum time to wait for the controller's response.
///
/// # Returns
///
/// Returns `true` if the controller clear the active and pending task lists. Returns
/// an error of the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = clear_tasklist(&cfg, controller, Duration::from_secs(2))?;
/// ```
pub fn clear_tasklist<T: controller::ControllerRef>(cfg: &Config, controller: T, timeout: Duration) -> Result<bool> {
    let id = controller.id();
    let request = encode::clear_task_list_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::clear_task_list_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Enables or disables remote access control. The controller will revert to local
/// access control if it does not receive a command (any command) from the host
/// for more than 30 seconds.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose PC control setting is to be changed.
/// * `enable` - `true` to enable PC control, or `false` to disable it.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns `true` on enabling/disabling remote access control. Returns an error
/// if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let ok = set_pc_control(&cfg, controller, true, timeout)?;
/// ```
pub fn set_pc_control<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    enable: bool,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::set_pc_control_request(id, enable)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_pc_control_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Sets the door interlock mode or a controller.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose interlock configuration is to be
///   updated.
/// * `interlock` - The interlock configuration to apply.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns `true` if the interlock mode was set. Returns an error if the
/// command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let configured = set_interlock(&cfg, controller, interlock, timeout)?;
/// # Ok::<(), YourErrorType>(())
/// ```
pub fn set_interlock<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    interlock: Interlock,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::set_interlock_request(id, interlock.into())?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_interlock_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Activates/deactivates the keypads on the readers attached to a controller.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose keypads are to be configured.
/// * `keypads` - List of readers to be activated. Any readers not in the list are deactivated.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns `true` if the readers were activated/deactivated. Returns an error
/// if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let keypads = Vec::from([1, 2, 4]);
///
/// let configured = activate_keypads(&cfg, controller, keypads, timeout)?;
/// # Ok::<(), YourErrorType>(())
/// ```
pub fn activate_keypads<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    keypads: Vec<u8>,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let reader1 = keypads.contains(&1);
    let reader2 = keypads.contains(&2);
    let reader3 = keypads.contains(&3);
    let reader4 = keypads.contains(&4);

    let request = encode::activate_keypads_request(id, reader1, reader2, reader3, reader4)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::activate_keypads_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Fetches the anti-passback mode from a controller.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose anti-passback configuration is to be
///   retrieved.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns the configured anti-passback mode. Returns an error if the command
/// failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let antipassback = get_antipassback(&cfg, controller, timeout)?;
/// ```
pub fn get_antipassback<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    timeout: Duration,
) -> Result<AntiPassback> {
    let id = controller.id();
    let request = encode::get_antipassback_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::get_antipassback_response(&reply)?;

    validate!(response.controller, id);

    let antipassback = response.antipassback.try_into()?;

    Ok(antipassback)
}

/// Sets a controller anti-passback mode.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose anti-passback configuration is to be
///   updated.
/// * `antipassback` - Anti-passback mode.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns `true` if the anti-passback mode was updated. Returns an error if the
/// command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let configured = set_antipassback(&cfg, controller, antipassback, timeout)?;
/// # Ok::<(), YourErrorType>(())
/// ```
pub fn set_antipassback<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    antipassback: AntiPassback,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::set_antipassback_request(id, antipassback.into())?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_antipassback_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Sets the first-card configuration for a controller managed door.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose door is to be configured.
/// * `door` - The door number to configure.
/// * `firstcard` - The first-card configuration to apply.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns `true` if the first-card configuration was updated. Returns an error if
/// if the command failed or the response was invalid.
///
/// # Examples
///
/// ```no_run
/// let configured = set_firstcard(&cfg, controller, 1, firstcard, timeout)?;
/// # Ok::<(), YourErrorType>(())
/// ```
pub fn set_firstcard<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    door: u8,
    firstcard: FirstCard,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();

    let start_time = match firstcard.start_time {
        Some(time) => time,
        None => NaiveTime::MIN,
    };

    let end_time = match firstcard.end_time {
        Some(time) => time,
        None => NaiveTime::from_hms_opt(23, 59, 59).unwrap(),
    };

    let active_mode = match firstcard.active_mode {
        Some(DoorMode::Controlled) => DoorMode::Controlled,
        Some(DoorMode::NormallyOpen) => DoorMode::NormallyOpen,
        Some(DoorMode::NormallyClosed) => DoorMode::NormallyClosed,
        Some(_) => return Err(error::ErrorKind::InvalidDoorMode.into()),
        None => DoorMode::Controlled,
    };

    let inactive_mode = match firstcard.inactive_mode {
        Some(mode) => mode,
        None => DoorMode::Controlled,
    };

    let monday = firstcard.weekdays.get(&Weekday::Mon).copied().unwrap_or(false);
    let tuesday = firstcard.weekdays.get(&Weekday::Tue).copied().unwrap_or(false);
    let wednesday = firstcard.weekdays.get(&Weekday::Wed).copied().unwrap_or(false);
    let thursday = firstcard.weekdays.get(&Weekday::Thu).copied().unwrap_or(false);
    let friday = firstcard.weekdays.get(&Weekday::Fri).copied().unwrap_or(false);
    let saturday = firstcard.weekdays.get(&Weekday::Sat).copied().unwrap_or(false);
    let sunday = firstcard.weekdays.get(&Weekday::Sun).copied().unwrap_or(false);

    let request = encode::set_firstcard_request(
        id,
        door,
        start_time,
        end_time,
        active_mode,
        inactive_mode,
        monday,
        tuesday,
        wednesday,
        thursday,
        friday,
        saturday,
        sunday,
    )?;

    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::set_firstcard_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Reverts a controller to the manufacturer default settings.
///
/// # Arguments
///
/// * `cfg` - The configuration used to communicate with the controller.
/// * `controller` - The controller whose parameters are to be restored.
/// * `timeout` - The maximum time to wait for a response.
///
/// # Returns
///
/// Returns `true` if the controller was reverted to manufacturer defaults.
/// Returns an error if the command failed or the response was invalid,
///
/// # Examples
///
/// ```no_run
/// let restored = restore_default_parameters(&cfg, controller, timeout)?;
/// # Ok::<(), YourErrorType>(())
/// ```
pub fn restore_default_parameters<T: controller::ControllerRef>(
    cfg: &Config,
    controller: T,
    timeout: Duration,
) -> Result<bool> {
    let id = controller.id();
    let request = encode::restore_default_parameters_request(id)?;
    let reply = exec(cfg, controller, request, timeout)?;
    let response = decode::restore_default_parameters_response(&reply)?;

    validate!(response.controller, id);

    Ok(response.ok)
}

/// Forwards received controller events and errors to a callback function.
///
/// # Arguments
///
/// * `cfg` - The configuration used to set up the UDP listener.
/// * `callback` - Handler function invoked for received events.
/// * `onerror` - Handler function for non-fatal errors.
///
/// # Returns
///
/// Returns an error if the underlying UDP listener failed.
///
/// # Examples
///
/// ```no_run
/// listen(
///     &cfg,
///     |event| println!("{:?}", event),
///     |err| eprintln!("Error decoding event: {}", err),
/// )?;
/// # Ok::<(), YourErrorType>(())
/// ```
pub fn listen<F, E>(cfg: &Config, callback: F, onerror: E, stop: Arc<AtomicBool>) -> Result<()>
where
    F: Fn(ListenEvent),
    E: Fn(Error),
{
    let dispatch = |msg: Msg| match decode::listen_event(&msg) {
        Ok(event) => callback(ListenEvent {
            controller: event.controller,
            datetime: NaiveDateTime::new(event.system_date, event.system_time),

            doors: Doors {
                open: HashMap::from([
                    (1, event.door_1_open),
                    (2, event.door_2_open),
                    (3, event.door_3_open),
                    (4, event.door_4_open),
                ]),

                button: HashMap::from([
                    (1, event.door_1_button),
                    (2, event.door_2_button),
                    (3, event.door_3_button),
                    (4, event.door_4_button),
                ]),

                unlocked: HashMap::from([
                    (1, (event.relays & 0x01) == 0x01),
                    (2, (event.relays & 0x02) == 0x02),
                    (3, (event.relays & 0x04) == 0x04),
                    (4, (event.relays & 0x08) == 0x08),
                ]),
            },

            event: if event.event_index > 0 {
                Some(Event {
                    index: event.event_index,
                    event: event.event_type.into(),
                    access_granted: event.event_access_granted,
                    door: event.event_door,
                    direction: event.event_direction.into(),
                    card: event.event_card,
                    timestamp: event.event_timestamp,
                    reason: event.event_reason.into(),
                })
            } else {
                None
            },

            alarms: if event.inputs != 0x00 {
                Some(Alarms {
                    flags: event.inputs,
                    fire: (event.inputs & 0x01) == 0x01,
                    lock_forced: (event.inputs & 0x02) == 0x02,
                })
            } else {
                None
            },

            error: event.system_error,
            other: event.special_info,
        }),

        Err(err) => onerror(err),
    };

    udp::listen(cfg, dispatch, stop)
}

fn exec<T: controller::ControllerRef>(cfg: &Config, controller: T, request: Msg, timeout: Duration) -> Result<Msg> {
    let dest = controller.dest();
    let transport = controller.transport();

    match (dest, transport) {
        (Some(addr), Some(controller::Transport::Tcp)) => tcp::send_to(cfg, addr, &request, timeout),
        (Some(addr), _) => udp::send_to(cfg, addr, &request, timeout),
        (None, _) => udp::broadcast_to(cfg, &request, timeout),
    }
}
