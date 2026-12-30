use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use uhppoted::CardRecord;
use uhppoted::Controller;
use uhppoted::ControllerRecord;
use uhppoted::DoorRecord;
use uhppoted::FirstCard;
use uhppoted::StatusRecord;
use uhppoted::Task;
use uhppoted::TimeProfile;
use uhppoted::Transport;

use uhppoted::Alarms;
use uhppoted::Doors;
use uhppoted::Event;
use uhppoted::Segment;

use uhppoted::AntiPassback;
use uhppoted::DoorMode;
use uhppoted::Interlock;
use uhppoted::TaskType;

use crate::stub;

const TIMEOUT: Duration = Duration::from_millis(2500);
const DEST: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 60003);

#[test]
fn get_controller() {
    let stub = stub::tcp();

    let expected = ControllerRecord {
        controller: 405419896,
        ip_address: "192.168.1.100".parse().unwrap(),
        subnet_mask: "255.255.255.0".parse().unwrap(),
        gateway: "192.168.1.1".parse().unwrap(),
        MAC_address: "00:12:23:34:45:56".to_string(),
        version: "v8.92".to_string(),
        date: "2018-11-05".parse().unwrap(),
    };

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_controller(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
#[allow(non_snake_case)]
fn set_IPv4() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let address: Ipv4Addr = "192.168.1.125".parse().unwrap();
    let netmask: Ipv4Addr = "255.255.255.0".parse().unwrap();
    let gateway: Ipv4Addr = "192.168.1.1".parse().unwrap();

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_IPv4(&stub.cfg, c, address, netmask, gateway, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_time() {
    let stub = stub::tcp();

    let expected = NaiveDateTime::parse_from_str("2025-11-01 12:34:56", "%Y-%m-%d %H:%M:%S").unwrap();

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_time(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_time() {
    let stub = stub::tcp();

    let expected = NaiveDateTime::parse_from_str("2025-11-01 12:34:56", "%Y-%m-%d %H:%M:%S").unwrap();

    let controller: u32 = 405419896;
    let date_time: NaiveDateTime = "2025-11-04T12:34:56".parse().unwrap();

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_time(&stub.cfg, c, date_time, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_listener() {
    let stub = stub::tcp();

    let expected = ("192.168.1.100:60001".parse().unwrap(), 13);

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_listener(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_listener() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419897;
    let listener: SocketAddrV4 = "192.168.1.100:60001".parse().unwrap();
    let interval: Option<u8> = Some(17);

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_listener(&stub.cfg, c, listener, interval, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_door() {
    let stub = stub::tcp();

    let expected = DoorRecord {
        door: 4,
        mode: 3.try_into().unwrap(),
        delay: 7,
    };

    let controller: u32 = 405419896;
    let door: u8 = 4;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_door(&stub.cfg, c, door, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_door() {
    let stub = stub::tcp();

    let expected = DoorRecord {
        door: 4,
        mode: 2.try_into().unwrap(),
        delay: 17,
    };

    let controller: u32 = 405419896;
    let door: u8 = 4;
    let mode: DoorMode = 2.try_into().unwrap();
    let delay: u8 = 17;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_door(&stub.cfg, c, door, mode, delay, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_door_passcodes() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let door: u8 = 4;
    let passcodes: Vec<u32> = vec![12345, 54321, 999999, 0];

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_door_passcodes(&stub.cfg, c, door, passcodes, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn open_door() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let door: u8 = 4;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::open_door(&stub.cfg, c, door, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_status() {
    let stub = stub::tcp();

    let expected = StatusRecord {
        system_datetime: NaiveDateTime::parse_from_str("2022-08-23 09:49:39", "%Y-%m-%d %H:%M:%S").unwrap(),
        system_error: 3,
        system_special_info: 39,

        doors: Doors {
            open: HashMap::from([(1, false), (2, true), (3, false), (4, false)]),
            button: HashMap::from([(1, false), (2, false), (3, false), (4, true)]),
            unlocked: HashMap::from([(1, true), (2, true), (3, true), (4, false)]),
        },

        alarms: Alarms {
            flags: 9,
            fire: true,
            lock_forced: false,
        },

        event: Some(Event {
            index: 78,
            event: 2.into(),
            timestamp: Some(NaiveDateTime::parse_from_str("2022-08-23 09:47:06", "%Y-%m-%d %H:%M:%S").unwrap()),
            door: 3,
            direction: 1.into(),
            card: 8165537,
            access_granted: true,
            reason: 44.into(),
        }),
    };

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_status(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_status_no_event() {
    let stub = stub::tcp();

    let expected = StatusRecord {
        system_datetime: NaiveDateTime::parse_from_str("2025-11-23 14:37:53", "%Y-%m-%d %H:%M:%S").unwrap(),
        system_error: 27,
        system_special_info: 39,

        doors: Doors {
            open: HashMap::from([(1, true), (2, false), (3, true), (4, true)]),
            button: HashMap::from([(1, true), (2, true), (3, false), (4, true)]),
            unlocked: HashMap::from([(1, true), (2, true), (3, true), (4, false)]),
        },

        alarms: Alarms {
            flags: 9,
            fire: true,
            lock_forced: false,
        },

        event: None,
    };

    let controller: u32 = 405419897;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_status(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_cards() {
    let stub = stub::tcp();

    let expected = 13579;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_cards(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_card() {
    let stub = stub::tcp();

    let expected = CardRecord {
        card: 10058400,
        start_date: NaiveDate::parse_from_str("2025-01-01", "%Y-%m-%d").unwrap(),
        end_date: NaiveDate::parse_from_str("2025-12-31", "%Y-%m-%d").unwrap(),
        permissions: HashMap::from([(1, 1), (2, 0), (3, 17), (4, 1)]),
        PIN: Some(7531),
        first_card: HashMap::from([(1, false), (2, false), (3, true), (4, true)]),
    };

    let controller: u32 = 405419896;
    let card: u32 = 10058400;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_card(&stub.cfg, c, card, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_card_at_index() {
    let stub = stub::tcp();

    let expected = CardRecord {
        card: 10058400,
        start_date: NaiveDate::parse_from_str("2025-01-01", "%Y-%m-%d").unwrap(),
        end_date: NaiveDate::parse_from_str("2025-12-31", "%Y-%m-%d").unwrap(),
        permissions: HashMap::from([(1, 1), (2, 0), (3, 17), (4, 1)]),
        PIN: Some(7531),
        first_card: HashMap::from([(1, true), (2, true), (3, false), (4, true)]),
    };

    let controller: u32 = 405419896;
    let index: u32 = 135;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_card_at_index(&stub.cfg, c, index, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn put_card() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let card = CardRecord {
        card: 10058400,
        start_date: NaiveDate::parse_from_str("2025-01-01", "%Y-%m-%d").unwrap(),
        end_date: NaiveDate::parse_from_str("2025-12-31", "%Y-%m-%d").unwrap(),
        permissions: HashMap::from([(1, 1), (2, 0), (3, 17), (4, 1)]),
        PIN: Some(999999),
        first_card: HashMap::from([(1, false), (2, false), (3, true), (4, true)]),
    };

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::put_card(&stub.cfg, c, card, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn delete_card() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let card: u32 = 10058400;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::delete_card(&stub.cfg, c, card, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn delete_all_cards() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::delete_all_cards(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_event() {
    let stub = stub::tcp();

    let expected = Event {
        index: 13579,
        event: 2.into(),
        timestamp: Some(NaiveDateTime::parse_from_str("2025-11-17 12:34:56", "%Y-%m-%d %H:%M:%S").unwrap()),
        door: 4,
        direction: 2.into(),
        card: 10058400,
        access_granted: true,
        reason: 21.into(),
    };

    let controller: u32 = 405419896;
    let event_index: u32 = 13579;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_event(&stub.cfg, c, event_index, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_event_index() {
    let stub = stub::tcp();

    let expected = 13579;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_event_index(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_event_index() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let index: u32 = 13579;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_event_index(&stub.cfg, c, index, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn record_special_events() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let enabled = true;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::record_special_events(&stub.cfg, c, enabled, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_time_profile() {
    let stub = stub::tcp();

    let expected = TimeProfile {
        profile: 37,
        start_date: Some(NaiveDate::parse_from_str("2025-11-26", "%Y-%m-%d").unwrap()),
        end_date: Some(NaiveDate::parse_from_str("2025-12-29", "%Y-%m-%d").unwrap()),
        weekdays: HashMap::from([
            (Weekday::Mon, true),
            (Weekday::Tue, true),
            (Weekday::Wed, false),
            (Weekday::Thu, true),
            (Weekday::Fri, false),
            (Weekday::Sat, true),
            (Weekday::Sun, true),
        ]),
        segments: vec![
            Segment::from(NaiveTime::from_hms_opt(8, 30, 0), NaiveTime::from_hms_opt(9, 45, 0)).unwrap(),
            Segment::from(NaiveTime::from_hms_opt(11, 35, 0), NaiveTime::from_hms_opt(13, 15, 0)).unwrap(),
            Segment::from(NaiveTime::from_hms_opt(14, 1, 0), NaiveTime::from_hms_opt(17, 59, 0)).unwrap(),
        ],
        linked: Some(19),
    };

    let controller: u32 = 405419896;
    let profile: u8 = 37;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_time_profile(&stub.cfg, c, profile, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_time_profile() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let profile = TimeProfile {
        profile: 37,
        start_date: Some(NaiveDate::parse_from_str("2025-11-26", "%Y-%m-%d").unwrap()),
        end_date: Some(NaiveDate::parse_from_str("2025-12-29", "%Y-%m-%d").unwrap()),
        weekdays: HashMap::from([
            (Weekday::Mon, true),
            (Weekday::Tue, true),
            (Weekday::Wed, false),
            (Weekday::Thu, true),
            (Weekday::Fri, false),
            (Weekday::Sat, true),
            (Weekday::Sun, true),
        ]),
        segments: vec![
            Segment::from(NaiveTime::from_hms_opt(8, 30, 0), NaiveTime::from_hms_opt(9, 45, 0)).unwrap(),
            Segment::from(NaiveTime::from_hms_opt(11, 35, 0), NaiveTime::from_hms_opt(13, 15, 0)).unwrap(),
            Segment::from(NaiveTime::from_hms_opt(14, 1, 0), NaiveTime::from_hms_opt(17, 59, 0)).unwrap(),
        ],
        linked: Some(19),
    };

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_time_profile(&stub.cfg, c, profile, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn clear_time_profiles() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::clear_time_profiles(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn add_task() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let task = Task {
        task: TaskType::DoorNormallyClosed,
        door: 3,
        start_date: Some(NaiveDate::parse_from_str("2025-01-01", "%Y-%m-%d").unwrap()),
        end_date: Some(NaiveDate::parse_from_str("2025-12-31", "%Y-%m-%d").unwrap()),
        weekdays: HashMap::from([
            (Weekday::Mon, true),
            (Weekday::Tue, true),
            (Weekday::Wed, false),
            (Weekday::Thu, true),
            (Weekday::Fri, false),
            (Weekday::Sat, true),
            (Weekday::Sun, true),
        ]),
        start_time: Some(NaiveTime::parse_from_str("08:45", "%H:%M").unwrap()),
        more_cards: Some(7),
    };

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::add_task(&stub.cfg, c, task, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn refresh_task_list() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::refresh_tasklist(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn clear_task_list() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::clear_tasklist(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_pc_control() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let enabled = true;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_pc_control(&stub.cfg, c, enabled, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_interlock() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let interlock: Interlock = 8.try_into().unwrap();

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_interlock(&stub.cfg, c, interlock, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn activate_keypads() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let readers = HashMap::from([(1, true), (2, true), (3, false), (4, true)]);

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::activate_keypads(&stub.cfg, c, readers, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_antipassback() {
    let stub = stub::tcp();

    let expected = AntiPassback::try_from(2).unwrap();

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::get_antipassback(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_antipassback() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let antipassback: AntiPassback = 2.try_into().unwrap();

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_antipassback(&stub.cfg, c, antipassback, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn set_first_card() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;
    let door = 3;
    let firstcard = FirstCard {
        start_time: Some(NaiveTime::parse_from_str("08:30", "%H:%M").unwrap()),
        end_time: Some(NaiveTime::parse_from_str("17:45", "%H:%M").unwrap()),
        active_mode: Some(DoorMode::Controlled),
        inactive_mode: Some(DoorMode::FirstCardOnly),
        weekdays: HashMap::from([
            (Weekday::Mon, true),
            (Weekday::Tue, true),
            (Weekday::Wed, false),
            (Weekday::Thu, true),
            (Weekday::Fri, false),
            (Weekday::Sat, true),
            (Weekday::Sun, true),
        ]),
    };

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::set_firstcard(&stub.cfg, c, door, firstcard, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn restore_default_parameters() {
    let stub = stub::tcp();

    let expected = true;

    let controller: u32 = 405419896;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);
    let result = uhppoted::restore_default_parameters(&stub.cfg, c, TIMEOUT).unwrap();

    assert_eq!(result, expected);
}

#[test]
fn get_card_not_found() {
    let stub = stub::tcp();
    let controller: u32 = 405419896;
    let card: u32 = 10058401;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);

    let result = uhppoted::get_card(&stub.cfg, c, card, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Card not found"));
}

#[test]
fn get_card_at_index_not_found() {
    let stub = stub::udp();
    let controller: u32 = 405419896;
    let index: u32 = 136;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);

    let result = uhppoted::get_card_at_index(&stub.cfg, c, index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Card not found"));
}

#[test]
fn get_card_at_index_deleted() {
    let stub = stub::udp();
    let controller: u32 = 405419896;
    let index: u32 = 137;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);

    let result = uhppoted::get_card_at_index(&stub.cfg, c, index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Card deleted"));
}

#[test]
fn get_event_not_found() {
    let stub = stub::udp();
    let controller: u32 = 405419896;
    let index: u32 = 24680;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);

    let result = uhppoted::get_event(&stub.cfg, c, index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Event not found"));
}

#[test]
fn get_event_overwritten() {
    let stub = stub::udp();
    let controller: u32 = 405419896;
    let event_index: u32 = 98765;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);

    let result = uhppoted::get_event(&stub.cfg, c, event_index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Event overwritten"));
}

#[test]
fn get_time_profile_not_found() {
    let stub = stub::udp();
    let controller: u32 = 405419896;
    let profile: u8 = 99;

    let c = Controller::new(controller)
        .with_address(DEST)
        .with_transport(Transport::Tcp);

    let result = uhppoted::get_time_profile(&stub.cfg, c, profile, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Time profile not found"));
}
