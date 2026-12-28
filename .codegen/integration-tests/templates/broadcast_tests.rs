use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use uhppoted::CardRecord;
use uhppoted::ControllerRecord;
use uhppoted::DoorRecord;
use uhppoted::FirstCard;
use uhppoted::StatusRecord;
use uhppoted::Task;
use uhppoted::TimeProfile;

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
{{ range $test := .Tests }}
{{- range .Annotations}}
#[{{ . }}]{{ end }}
fn {{ .Name }}() {
    let stub = stub::broadcast();

    let expected = {{ .Expected  }};
{{ range $arg := .Args }}
    let {{ $arg.Name }}{{ $arg.Type }} = {{ $arg.Value }};{{ end }}

    let result = uhppoted::{{ .Function }}({{ template "params" .Args }}).unwrap();

    assert_eq!(result, expected);
}
{{ end }}
{{- define "params"}}&stub.cfg{{ range $param := . }}, {{ .Name }}{{ end }}, TIMEOUT{{end}}

#[test]
fn get_card_not_found() {
    let stub = stub::broadcast();
    let controller: u32 = 405419896;
    let card: u32 = 10058401;

    let result = uhppoted::get_card(&stub.cfg, controller, card, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Card not found"));
}

#[test]
fn get_card_at_index_not_found() {
    let stub = stub::broadcast();
    let controller: u32 = 405419896;
    let index: u32 = 136;

    let result = uhppoted::get_card_at_index(&stub.cfg, controller, index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Card not found"));
}

#[test]
fn get_card_at_index_deleted() {
    let stub = stub::broadcast();
    let controller: u32 = 405419896;
    let index: u32 = 137;

    let result = uhppoted::get_card_at_index(&stub.cfg, controller, index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Card deleted"));
}

#[test]
fn get_event_not_found() {
    let stub = stub::broadcast();
    let controller: u32 = 405419896;
    let index: u32 = 24680;

    let result = uhppoted::get_event(&stub.cfg, controller, index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Event not found"));
}

#[test]
fn get_event_overwritten() {
    let stub = stub::broadcast();
    let controller: u32 = 405419896;
    let event_index: u32 = 98765;

    let result = uhppoted::get_event(&stub.cfg, controller, event_index, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Event overwritten"));
}

#[test]
fn get_time_profile_not_found() {
    let stub = stub::broadcast();
    let controller: u32 = 405419896;
    let profile: u8 = 99;

    let result = uhppoted::get_time_profile(&stub.cfg, controller, profile, TIMEOUT);
    let err = result.as_ref().unwrap_err();

    assert!(err.to_string().contains("Time profile not found"));
}
