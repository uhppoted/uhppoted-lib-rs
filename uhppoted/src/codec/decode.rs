use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;
use std::net::Ipv4Addr;

pub mod codec;

use super::Msg;
use super::Result;
use super::error::Error;

use crate::decode::codec::Decode;

macro_rules! validate {
    ($packet:expr, $fn: expr) => {
        if $packet.len() != 64 {
            Err(format!("Invalid reply packet length ({})", $packet.len()))?
        }

        // Ref. v6.62 firmware event
        if $packet[0] != 0x17 && ($packet[0] != 0x19 || $packet[1] != 0x20) {
            Err(format!("Invalid reply start of message byte ({:02x})", $packet[0]))?
        }

        if $packet[1] != $fn {
            Err(format!("Invalid reply function code ({:02x})", $packet[1]))?
        }
    };
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetControllerResponse {
    pub controller: u32,
    pub ip_address: Ipv4Addr,
    pub subnet_mask: Ipv4Addr,
    pub gateway: Ipv4Addr,
    #[allow(non_snake_case)]
    pub MAC_address: String,
    pub version: String,
    pub date: NaiveDate,
}

impl codec::Decode for GetControllerResponse {
    fn decode(packet: &Msg) -> Result<GetControllerResponse> {
        validate!(packet, 0x94);

        let response = GetControllerResponse {
            controller: unpack_uint32(packet, 4)?,
            ip_address: unpack_IPv4(packet, 8)?,
            subnet_mask: unpack_IPv4(packet, 12)?,
            gateway: unpack_IPv4(packet, 16)?,
            MAC_address: unpack_MAC(packet, 20)?,
            version: unpack_version(packet, 26)?,
            date: unpack_date(packet, 28)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetIPv4Response {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for SetIPv4Response {
    fn decode(packet: &Msg) -> Result<SetIPv4Response> {
        validate!(packet, 0x96);

        let response = SetIPv4Response {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTimeResponse {
    pub controller: u32,
    pub date_time: NaiveDateTime,
}

impl codec::Decode for GetTimeResponse {
    fn decode(packet: &Msg) -> Result<GetTimeResponse> {
        validate!(packet, 0x32);

        let response = GetTimeResponse {
            controller: unpack_uint32(packet, 4)?,
            date_time: unpack_datetime(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetTimeResponse {
    pub controller: u32,
    pub date_time: NaiveDateTime,
}

impl codec::Decode for SetTimeResponse {
    fn decode(packet: &Msg) -> Result<SetTimeResponse> {
        validate!(packet, 0x30);

        let response = SetTimeResponse {
            controller: unpack_uint32(packet, 4)?,
            date_time: unpack_datetime(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetListenerResponse {
    pub controller: u32,
    pub address: Ipv4Addr,
    pub port: u16,
    pub interval: u8,
}

impl codec::Decode for GetListenerResponse {
    fn decode(packet: &Msg) -> Result<GetListenerResponse> {
        validate!(packet, 0x92);

        let response = GetListenerResponse {
            controller: unpack_uint32(packet, 4)?,
            address: unpack_IPv4(packet, 8)?,
            port: unpack_uint16(packet, 12)?,
            interval: unpack_uint8(packet, 14)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetListenerResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for SetListenerResponse {
    fn decode(packet: &Msg) -> Result<SetListenerResponse> {
        validate!(packet, 0x90);

        let response = SetListenerResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetDoorResponse {
    pub controller: u32,
    pub door: u8,
    pub mode: u8,
    pub delay: u8,
}

impl codec::Decode for GetDoorResponse {
    fn decode(packet: &Msg) -> Result<GetDoorResponse> {
        validate!(packet, 0x82);

        let response = GetDoorResponse {
            controller: unpack_uint32(packet, 4)?,
            door: unpack_uint8(packet, 8)?,
            mode: unpack_uint8(packet, 9)?,
            delay: unpack_uint8(packet, 10)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetDoorResponse {
    pub controller: u32,
    pub door: u8,
    pub mode: u8,
    pub delay: u8,
}

impl codec::Decode for SetDoorResponse {
    fn decode(packet: &Msg) -> Result<SetDoorResponse> {
        validate!(packet, 0x80);

        let response = SetDoorResponse {
            controller: unpack_uint32(packet, 4)?,
            door: unpack_uint8(packet, 8)?,
            mode: unpack_uint8(packet, 9)?,
            delay: unpack_uint8(packet, 10)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetDoorPasscodesResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for SetDoorPasscodesResponse {
    fn decode(packet: &Msg) -> Result<SetDoorPasscodesResponse> {
        validate!(packet, 0x8c);

        let response = SetDoorPasscodesResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenDoorResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for OpenDoorResponse {
    fn decode(packet: &Msg) -> Result<OpenDoorResponse> {
        validate!(packet, 0x40);

        let response = OpenDoorResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetStatusResponse {
    pub controller: u32,
    pub system_date: NaiveDate,
    pub system_time: NaiveTime,
    pub door_1_open: bool,
    pub door_2_open: bool,
    pub door_3_open: bool,
    pub door_4_open: bool,
    pub door_1_button: bool,
    pub door_2_button: bool,
    pub door_3_button: bool,
    pub door_4_button: bool,
    pub relays: u8,
    pub inputs: u8,
    pub system_error: u8,
    pub special_info: u8,
    pub event_index: u32,
    pub event_type: u8,
    pub event_access_granted: bool,
    pub event_door: u8,
    pub event_direction: u8,
    pub event_card: u32,
    pub event_timestamp: Option<NaiveDateTime>,
    pub event_reason: u8,
    pub sequence_no: u32,
}

impl codec::Decode for GetStatusResponse {
    fn decode(packet: &Msg) -> Result<GetStatusResponse> {
        validate!(packet, 0x20);

        let response = GetStatusResponse {
            controller: unpack_uint32(packet, 4)?,
            system_date: unpack_shortdate(packet, 51)?,
            system_time: unpack_time(packet, 37)?,
            door_1_open: unpack_bool(packet, 28)?,
            door_2_open: unpack_bool(packet, 29)?,
            door_3_open: unpack_bool(packet, 30)?,
            door_4_open: unpack_bool(packet, 31)?,
            door_1_button: unpack_bool(packet, 32)?,
            door_2_button: unpack_bool(packet, 33)?,
            door_3_button: unpack_bool(packet, 34)?,
            door_4_button: unpack_bool(packet, 35)?,
            relays: unpack_uint8(packet, 49)?,
            inputs: unpack_uint8(packet, 50)?,
            system_error: unpack_uint8(packet, 36)?,
            special_info: unpack_uint8(packet, 48)?,
            event_index: unpack_uint32(packet, 8)?,
            event_type: unpack_uint8(packet, 12)?,
            event_access_granted: unpack_bool(packet, 13)?,
            event_door: unpack_uint8(packet, 14)?,
            event_direction: unpack_uint8(packet, 15)?,
            event_card: unpack_uint32(packet, 16)?,
            event_timestamp: unpack_optional_datetime(packet, 20)?,
            event_reason: unpack_uint8(packet, 27)?,
            sequence_no: unpack_uint32(packet, 40)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCardsResponse {
    pub controller: u32,
    pub cards: u32,
}

impl codec::Decode for GetCardsResponse {
    fn decode(packet: &Msg) -> Result<GetCardsResponse> {
        validate!(packet, 0x58);

        let response = GetCardsResponse {
            controller: unpack_uint32(packet, 4)?,
            cards: unpack_uint32(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCardResponse {
    pub controller: u32,
    pub card: u32,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub door_1: u8,
    pub door_2: u8,
    pub door_3: u8,
    pub door_4: u8,
    #[allow(non_snake_case)]
    pub PIN: u32,
    pub first_card: u8,
}

impl codec::Decode for GetCardResponse {
    fn decode(packet: &Msg) -> Result<GetCardResponse> {
        validate!(packet, 0x5a);

        let response = GetCardResponse {
            controller: unpack_uint32(packet, 4)?,
            card: unpack_uint32(packet, 8)?,
            start_date: unpack_optional_date(packet, 12)?,
            end_date: unpack_optional_date(packet, 16)?,
            door_1: unpack_uint8(packet, 20)?,
            door_2: unpack_uint8(packet, 21)?,
            door_3: unpack_uint8(packet, 22)?,
            door_4: unpack_uint8(packet, 23)?,
            PIN: unpack_uint24(packet, 24)?,
            first_card: unpack_uint8(packet, 27)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCardAtIndexResponse {
    pub controller: u32,
    pub card: u32,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub door_1: u8,
    pub door_2: u8,
    pub door_3: u8,
    pub door_4: u8,
    #[allow(non_snake_case)]
    pub PIN: u32,
    pub first_card: u8,
}

impl codec::Decode for GetCardAtIndexResponse {
    fn decode(packet: &Msg) -> Result<GetCardAtIndexResponse> {
        validate!(packet, 0x5c);

        let response = GetCardAtIndexResponse {
            controller: unpack_uint32(packet, 4)?,
            card: unpack_uint32(packet, 8)?,
            start_date: unpack_optional_date(packet, 12)?,
            end_date: unpack_optional_date(packet, 16)?,
            door_1: unpack_uint8(packet, 20)?,
            door_2: unpack_uint8(packet, 21)?,
            door_3: unpack_uint8(packet, 22)?,
            door_4: unpack_uint8(packet, 23)?,
            PIN: unpack_uint24(packet, 24)?,
            first_card: unpack_uint8(packet, 27)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PutCardResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for PutCardResponse {
    fn decode(packet: &Msg) -> Result<PutCardResponse> {
        validate!(packet, 0x50);

        let response = PutCardResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteCardResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for DeleteCardResponse {
    fn decode(packet: &Msg) -> Result<DeleteCardResponse> {
        validate!(packet, 0x52);

        let response = DeleteCardResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteAllCardsResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for DeleteAllCardsResponse {
    fn decode(packet: &Msg) -> Result<DeleteAllCardsResponse> {
        validate!(packet, 0x54);

        let response = DeleteAllCardsResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEventResponse {
    pub controller: u32,
    pub index: u32,
    pub event_type: u8,
    pub access_granted: bool,
    pub door: u8,
    pub direction: u8,
    pub card: u32,
    pub timestamp: Option<NaiveDateTime>,
    pub reason: u8,
}

impl codec::Decode for GetEventResponse {
    fn decode(packet: &Msg) -> Result<GetEventResponse> {
        validate!(packet, 0xb0);

        let response = GetEventResponse {
            controller: unpack_uint32(packet, 4)?,
            index: unpack_uint32(packet, 8)?,
            event_type: unpack_uint8(packet, 12)?,
            access_granted: unpack_bool(packet, 13)?,
            door: unpack_uint8(packet, 14)?,
            direction: unpack_uint8(packet, 15)?,
            card: unpack_uint32(packet, 16)?,
            timestamp: unpack_optional_datetime(packet, 20)?,
            reason: unpack_uint8(packet, 27)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEventIndexResponse {
    pub controller: u32,
    pub index: u32,
}

impl codec::Decode for GetEventIndexResponse {
    fn decode(packet: &Msg) -> Result<GetEventIndexResponse> {
        validate!(packet, 0xb4);

        let response = GetEventIndexResponse {
            controller: unpack_uint32(packet, 4)?,
            index: unpack_uint32(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetEventIndexResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for SetEventIndexResponse {
    fn decode(packet: &Msg) -> Result<SetEventIndexResponse> {
        validate!(packet, 0xb2);

        let response = SetEventIndexResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecordSpecialEventsResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for RecordSpecialEventsResponse {
    fn decode(packet: &Msg) -> Result<RecordSpecialEventsResponse> {
        validate!(packet, 0x8e);

        let response = RecordSpecialEventsResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTimeProfileResponse {
    pub controller: u32,
    pub profile: u8,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub monday: bool,
    pub tuesday: bool,
    pub wednesday: bool,
    pub thursday: bool,
    pub friday: bool,
    pub saturday: bool,
    pub sunday: bool,
    pub segment_1_start: Option<NaiveTime>,
    pub segment_1_end: Option<NaiveTime>,
    pub segment_2_start: Option<NaiveTime>,
    pub segment_2_end: Option<NaiveTime>,
    pub segment_3_start: Option<NaiveTime>,
    pub segment_3_end: Option<NaiveTime>,
    pub linked_profile: u8,
}

impl codec::Decode for GetTimeProfileResponse {
    fn decode(packet: &Msg) -> Result<GetTimeProfileResponse> {
        validate!(packet, 0x98);

        let response = GetTimeProfileResponse {
            controller: unpack_uint32(packet, 4)?,
            profile: unpack_uint8(packet, 8)?,
            start_date: unpack_optional_date(packet, 9)?,
            end_date: unpack_optional_date(packet, 13)?,
            monday: unpack_bool(packet, 17)?,
            tuesday: unpack_bool(packet, 18)?,
            wednesday: unpack_bool(packet, 19)?,
            thursday: unpack_bool(packet, 20)?,
            friday: unpack_bool(packet, 21)?,
            saturday: unpack_bool(packet, 22)?,
            sunday: unpack_bool(packet, 23)?,
            segment_1_start: unpack_HHmm(packet, 24)?,
            segment_1_end: unpack_HHmm(packet, 26)?,
            segment_2_start: unpack_HHmm(packet, 28)?,
            segment_2_end: unpack_HHmm(packet, 30)?,
            segment_3_start: unpack_HHmm(packet, 32)?,
            segment_3_end: unpack_HHmm(packet, 34)?,
            linked_profile: unpack_uint8(packet, 36)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetTimeProfileResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for SetTimeProfileResponse {
    fn decode(packet: &Msg) -> Result<SetTimeProfileResponse> {
        validate!(packet, 0x88);

        let response = SetTimeProfileResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearTimeProfilesResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for ClearTimeProfilesResponse {
    fn decode(packet: &Msg) -> Result<ClearTimeProfilesResponse> {
        validate!(packet, 0x8a);

        let response = ClearTimeProfilesResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddTaskResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for AddTaskResponse {
    fn decode(packet: &Msg) -> Result<AddTaskResponse> {
        validate!(packet, 0xa8);

        let response = AddTaskResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RefreshTaskListResponse {
    pub controller: u32,
    pub ok: bool,
}

impl codec::Decode for RefreshTaskListResponse {
    fn decode(packet: &Msg) -> Result<RefreshTaskListResponse> {
        validate!(packet, 0xac);

        let response = RefreshTaskListResponse {
            controller: unpack_uint32(packet, 4)?,
            ok: unpack_bool(packet, 8)?,
        };

        Ok(response)
    }
}

pub fn get_controller_response(packet: &Msg) -> Result<GetControllerResponse> {
    GetControllerResponse::decode(packet)
}

#[allow(non_snake_case)]
pub fn set_IPv4_response(packet: &Msg) -> Result<SetIPv4Response> {
    SetIPv4Response::decode(packet)
}

pub fn get_time_response(packet: &Msg) -> Result<GetTimeResponse> {
    GetTimeResponse::decode(packet)
}

pub fn set_time_response(packet: &Msg) -> Result<SetTimeResponse> {
    SetTimeResponse::decode(packet)
}

pub fn get_listener_response(packet: &Msg) -> Result<GetListenerResponse> {
    GetListenerResponse::decode(packet)
}

pub fn set_listener_response(packet: &Msg) -> Result<SetListenerResponse> {
    SetListenerResponse::decode(packet)
}

pub fn get_door_response(packet: &Msg) -> Result<GetDoorResponse> {
    GetDoorResponse::decode(packet)
}

pub fn set_door_response(packet: &Msg) -> Result<SetDoorResponse> {
    SetDoorResponse::decode(packet)
}

pub fn set_door_passcodes_response(packet: &Msg) -> Result<SetDoorPasscodesResponse> {
    SetDoorPasscodesResponse::decode(packet)
}

pub fn open_door_response(packet: &Msg) -> Result<OpenDoorResponse> {
    OpenDoorResponse::decode(packet)
}

pub fn get_status_response(packet: &Msg) -> Result<GetStatusResponse> {
    GetStatusResponse::decode(packet)
}

pub fn get_cards_response(packet: &Msg) -> Result<GetCardsResponse> {
    GetCardsResponse::decode(packet)
}

pub fn get_card_response(packet: &Msg) -> Result<GetCardResponse> {
    GetCardResponse::decode(packet)
}

pub fn get_card_at_index_response(packet: &Msg) -> Result<GetCardAtIndexResponse> {
    GetCardAtIndexResponse::decode(packet)
}

pub fn put_card_response(packet: &Msg) -> Result<PutCardResponse> {
    PutCardResponse::decode(packet)
}

pub fn delete_card_response(packet: &Msg) -> Result<DeleteCardResponse> {
    DeleteCardResponse::decode(packet)
}

pub fn delete_all_cards_response(packet: &Msg) -> Result<DeleteAllCardsResponse> {
    DeleteAllCardsResponse::decode(packet)
}

pub fn get_event_response(packet: &Msg) -> Result<GetEventResponse> {
    GetEventResponse::decode(packet)
}

pub fn get_event_index_response(packet: &Msg) -> Result<GetEventIndexResponse> {
    GetEventIndexResponse::decode(packet)
}

pub fn set_event_index_response(packet: &Msg) -> Result<SetEventIndexResponse> {
    SetEventIndexResponse::decode(packet)
}

pub fn record_special_events_response(packet: &Msg) -> Result<RecordSpecialEventsResponse> {
    RecordSpecialEventsResponse::decode(packet)
}

pub fn get_time_profile_response(packet: &Msg) -> Result<GetTimeProfileResponse> {
    GetTimeProfileResponse::decode(packet)
}

pub fn set_time_profile_response(packet: &Msg) -> Result<SetTimeProfileResponse> {
    SetTimeProfileResponse::decode(packet)
}

pub fn clear_time_profiles_response(packet: &Msg) -> Result<ClearTimeProfilesResponse> {
    ClearTimeProfilesResponse::decode(packet)
}

pub fn add_task_response(packet: &Msg) -> Result<AddTaskResponse> {
    AddTaskResponse::decode(packet)
}

pub fn refresh_task_list_response(packet: &Msg) -> Result<RefreshTaskListResponse> {
    RefreshTaskListResponse::decode(packet)
}

#[macro_export]
macro_rules! bcd2string {
    ($slice:expr) => {{
        let s: String = $slice.iter().map(|b| format!("{:02x}", b)).collect();

        let v = if Regex::new(r"^[0-9]*$").unwrap().is_match(&s) {
            Ok(s)
        } else {
            Err(Error::from(format!("invalid BCD value {s}")))
        };

        v.unwrap()
    }};
}

fn unpack_uint8(packet: &Msg, offset: usize) -> Result<u8> {
    Ok(packet[offset])
}

fn unpack_uint16(packet: &Msg, offset: usize) -> Result<u16> {
    let mut bytes: [u8; 2] = [0; 2];

    bytes.clone_from_slice(&packet[offset..offset + 2]);

    Ok(u16::from_le_bytes(bytes))
}

fn unpack_uint24(packet: &Msg, offset: usize) -> Result<u32> {
    let mut bytes: [u8; 4] = [0; 4];

    bytes[0] = packet[offset];
    bytes[1] = packet[offset + 1];
    bytes[2] = packet[offset + 2];
    bytes[3] = 0;

    Ok(u32::from_le_bytes(bytes))
}

fn unpack_uint32(packet: &Msg, offset: usize) -> Result<u32> {
    let mut bytes: [u8; 4] = [0; 4];

    bytes.clone_from_slice(&packet[offset..offset + 4]);

    Ok(u32::from_le_bytes(bytes))
}

fn unpack_bool(packet: &Msg, offset: usize) -> Result<bool> {
    Ok(packet[offset] != 0x00)
}

#[allow(non_snake_case)]
fn unpack_IPv4(packet: &Msg, offset: usize) -> Result<Ipv4Addr> {
    let u0 = packet[offset];
    let u1 = packet[offset + 1];
    let u2 = packet[offset + 2];
    let u3 = packet[offset + 3];

    Ok(Ipv4Addr::new(u0, u1, u2, u3))
}

#[allow(non_snake_case)]
fn unpack_MAC(packet: &Msg, offset: usize) -> Result<String> {
    let mac = format!(
        "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
        packet[offset],
        packet[offset + 1],
        packet[offset + 2],
        packet[offset + 3],
        packet[offset + 4],
        packet[offset + 5]
    );

    Ok(mac)
}

fn unpack_version(packet: &Msg, offset: usize) -> Result<String> {
    let major = packet[offset];
    let minor = packet[offset + 1];

    Ok(format!("v{major:x}.{minor:02x}").to_string())
}

fn unpack_datetime(packet: &Msg, offset: usize) -> Result<NaiveDateTime> {
    let slice: &[u8; 7] = packet[offset..offset + 7].try_into().unwrap();
    let s: String = bcd2string!(slice);

    match NaiveDateTime::parse_from_str(&s, "%Y%m%d%H%M%S") {
        Ok(datetime) => Ok(datetime),
        Err(_) => Err(Error::from(format!("invalid date/time string {}", s))),
    }
}

fn unpack_optional_datetime(packet: &Msg, offset: usize) -> Result<Option<NaiveDateTime>> {
    let slice: &[u8; 7] = packet[offset..offset + 7].try_into().unwrap();
    let s: String = bcd2string!(slice);

    match NaiveDateTime::parse_from_str(&s, "%Y%m%d%H%M%S") {
        Ok(datetime) => Ok(Some(datetime)),
        Err(_) => Ok(None),
    }
}

fn unpack_date(packet: &Msg, offset: usize) -> Result<NaiveDate> {
    let slice: &[u8; 4] = packet[offset..offset + 4].try_into().unwrap();
    let s = bcd2string!(slice);

    match NaiveDate::parse_from_str(&s, "%Y%m%d") {
        Ok(date) => Ok(date),
        Err(_) => Err(Error::from(format!("invalid date string {}", s))),
    }
}

fn unpack_shortdate(packet: &Msg, offset: usize) -> Result<NaiveDate> {
    let slice: &[u8; 3] = packet[offset..offset + 3].try_into().unwrap();
    let s = format!("20{}", bcd2string!(slice));

    match NaiveDate::parse_from_str(&s, "%Y%m%d") {
        Ok(date) => Ok(date),
        Err(_) => Err(Error::from(format!("invalid date string {}", s))),
    }
}

fn unpack_optional_date(packet: &Msg, offset: usize) -> Result<Option<NaiveDate>> {
    let slice: &[u8; 4] = packet[offset..offset + 4].try_into().unwrap();
    let s: String = bcd2string!(slice);

    match NaiveDate::parse_from_str(&s, "%Y%m%d") {
        Ok(date) => Ok(Some(date)),
        Err(_) => Ok(None),
    }
}

fn unpack_time(packet: &Msg, offset: usize) -> Result<NaiveTime> {
    let slice: &[u8; 3] = packet[offset..offset + 3].try_into().unwrap();
    let s: String = bcd2string!(slice);

    match NaiveTime::parse_from_str(&s, "%H%M%S") {
        Ok(time) => Ok(time),
        Err(_) => Err(Error::from(format!("invalid time string {}", s))),
    }
}

#[allow(non_snake_case)]
fn unpack_HHmm(packet: &Msg, offset: usize) -> Result<Option<NaiveTime>> {
    let slice: &[u8; 2] = packet[offset..offset + 2].try_into().unwrap();
    let s: String = bcd2string!(slice);

    match NaiveTime::parse_from_str(&s, "%H%M") {
        Ok(time) => Ok(Some(time)),
        Err(_) => Err(Error::from(format!("invalid HH:mm string {}", s))),
    }
}

#[cfg(test)]
mod generated_tests {
    use super::*;

    include!("generated/decode_tests.rs");
    include!("generated/invalid_SOM_tests.rs");
    include!("generated/invalid_opcode_tests.rs");
}
