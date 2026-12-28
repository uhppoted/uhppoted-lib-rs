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

{{ range $test := .Tests }}
{{- range .Annotations}}
#[{{ . }}]{{ end }}
fn {{ .Name }}() {
    let stub = stub::tcp();

    let expected = {{ .Expected  }};
{{ range $arg := .Args }}
    let {{ $arg.Name }}{{ $arg.Type }} = {{ $arg.Value }};{{ end }}

    let c = Controller::new(controller).with_address(DEST).with_transport(Transport::Tcp);
    let result = uhppoted::{{ .Function }}({{ template "params" .Args }}).unwrap();

    assert_eq!(result, expected);
}
{{ end }}
{{- define "params"}}&stub.cfg, c{{ range $param := (slice . 1) }}, {{ .Name }}{{ end }}, TIMEOUT{{end}}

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
