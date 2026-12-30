use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;
use std::net::{Ipv4Addr, SocketAddrV4};

use super::Msg;
use super::Result;
use super::error::Error;

pub trait Decode: Sized {
    fn decode(packet: &Msg) -> Result<Self>;
}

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

#[allow(non_camel_case_types)]
struct u24(u32);
struct HHmm(NaiveTime);
#[allow(clippy::upper_case_acronyms)]
struct MAC(String);
struct Version(String);
struct ShortDate(NaiveDate);

#[allow(non_camel_case_types)]
trait unpack<T> {
    fn unpack(packet: &Msg, offset: usize) -> Result<T>;
}

fn unpack<T>(packet: &Msg, offset: usize) -> Result<T>
where
    T: unpack<T>,
{
    <T as unpack<T>>::unpack(packet, offset)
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

impl Decode for GetControllerResponse {
    fn decode(packet: &Msg) -> Result<GetControllerResponse> {
        validate!(packet, 0x94);

        let mac: MAC = unpack(packet, 20)?;
        let version: Version = unpack(packet, 26)?;

        let response = GetControllerResponse {
            controller: unpack(packet, 4)?,
            ip_address: unpack(packet, 8)?,
            subnet_mask: unpack(packet, 12)?,
            gateway: unpack(packet, 16)?,
            MAC_address: mac.0,
            version: version.0,
            date: unpack(packet, 28)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetIPv4Response {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetIPv4Response {
    fn decode(packet: &Msg) -> Result<SetIPv4Response> {
        validate!(packet, 0x96);

        let response = SetIPv4Response {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetTimeResponse {
    pub controller: u32,
    pub date_time: NaiveDateTime,
}

impl Decode for GetTimeResponse {
    fn decode(packet: &Msg) -> Result<GetTimeResponse> {
        validate!(packet, 0x32);

        let response = GetTimeResponse {
            controller: unpack(packet, 4)?,
            date_time: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetTimeResponse {
    pub controller: u32,
    pub date_time: NaiveDateTime,
}

impl Decode for SetTimeResponse {
    fn decode(packet: &Msg) -> Result<SetTimeResponse> {
        validate!(packet, 0x30);

        let response = SetTimeResponse {
            controller: unpack(packet, 4)?,
            date_time: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetListenerAddrPortResponse {
    pub controller: u32,
    pub listener: SocketAddrV4,
    pub interval: u8,
}

impl Decode for GetListenerAddrPortResponse {
    fn decode(packet: &Msg) -> Result<GetListenerAddrPortResponse> {
        validate!(packet, 0x92);

        let response = GetListenerAddrPortResponse {
            controller: unpack(packet, 4)?,
            listener: unpack(packet, 8)?,
            interval: unpack(packet, 14)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetListenerAddrPortResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetListenerAddrPortResponse {
    fn decode(packet: &Msg) -> Result<SetListenerAddrPortResponse> {
        validate!(packet, 0x90);

        let response = SetListenerAddrPortResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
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

impl Decode for GetDoorResponse {
    fn decode(packet: &Msg) -> Result<GetDoorResponse> {
        validate!(packet, 0x82);

        let response = GetDoorResponse {
            controller: unpack(packet, 4)?,
            door: unpack(packet, 8)?,
            mode: unpack(packet, 9)?,
            delay: unpack(packet, 10)?,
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

impl Decode for SetDoorResponse {
    fn decode(packet: &Msg) -> Result<SetDoorResponse> {
        validate!(packet, 0x80);

        let response = SetDoorResponse {
            controller: unpack(packet, 4)?,
            door: unpack(packet, 8)?,
            mode: unpack(packet, 9)?,
            delay: unpack(packet, 10)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetDoorPasscodesResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetDoorPasscodesResponse {
    fn decode(packet: &Msg) -> Result<SetDoorPasscodesResponse> {
        validate!(packet, 0x8c);

        let response = SetDoorPasscodesResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenDoorResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for OpenDoorResponse {
    fn decode(packet: &Msg) -> Result<OpenDoorResponse> {
        validate!(packet, 0x40);

        let response = OpenDoorResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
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

impl Decode for GetStatusResponse {
    fn decode(packet: &Msg) -> Result<GetStatusResponse> {
        validate!(packet, 0x20);

        let date: ShortDate = unpack(packet, 51)?;

        let response = GetStatusResponse {
            controller: unpack(packet, 4)?,
            system_date: date.0,
            system_time: unpack(packet, 37)?,
            door_1_open: unpack(packet, 28)?,
            door_2_open: unpack(packet, 29)?,
            door_3_open: unpack(packet, 30)?,
            door_4_open: unpack(packet, 31)?,
            door_1_button: unpack(packet, 32)?,
            door_2_button: unpack(packet, 33)?,
            door_3_button: unpack(packet, 34)?,
            door_4_button: unpack(packet, 35)?,
            relays: unpack(packet, 49)?,
            inputs: unpack(packet, 50)?,
            system_error: unpack(packet, 36)?,
            special_info: unpack(packet, 48)?,
            event_index: unpack(packet, 8)?,
            event_type: unpack(packet, 12)?,
            event_access_granted: unpack(packet, 13)?,
            event_door: unpack(packet, 14)?,
            event_direction: unpack(packet, 15)?,
            event_card: unpack(packet, 16)?,
            event_timestamp: unpack(packet, 20)?,
            event_reason: unpack(packet, 27)?,
            sequence_no: unpack(packet, 40)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetCardsResponse {
    pub controller: u32,
    pub cards: u32,
}

impl Decode for GetCardsResponse {
    fn decode(packet: &Msg) -> Result<GetCardsResponse> {
        validate!(packet, 0x58);

        let response = GetCardsResponse {
            controller: unpack(packet, 4)?,
            cards: unpack(packet, 8)?,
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

impl Decode for GetCardResponse {
    fn decode(packet: &Msg) -> Result<GetCardResponse> {
        validate!(packet, 0x5a);

        let pin: u24 = unpack(packet, 24)?;

        let response = GetCardResponse {
            controller: unpack(packet, 4)?,
            card: unpack(packet, 8)?,
            start_date: unpack(packet, 12)?,
            end_date: unpack(packet, 16)?,
            door_1: unpack(packet, 20)?,
            door_2: unpack(packet, 21)?,
            door_3: unpack(packet, 22)?,
            door_4: unpack(packet, 23)?,
            PIN: pin.0,
            first_card: unpack(packet, 27)?,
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

impl Decode for GetCardAtIndexResponse {
    fn decode(packet: &Msg) -> Result<GetCardAtIndexResponse> {
        validate!(packet, 0x5c);

        let pin: u24 = unpack(packet, 24)?;

        let response = GetCardAtIndexResponse {
            controller: unpack(packet, 4)?,
            card: unpack(packet, 8)?,
            start_date: unpack(packet, 12)?,
            end_date: unpack(packet, 16)?,
            door_1: unpack(packet, 20)?,
            door_2: unpack(packet, 21)?,
            door_3: unpack(packet, 22)?,
            door_4: unpack(packet, 23)?,
            PIN: pin.0,
            first_card: unpack(packet, 27)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PutCardResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for PutCardResponse {
    fn decode(packet: &Msg) -> Result<PutCardResponse> {
        validate!(packet, 0x50);

        let response = PutCardResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteCardResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for DeleteCardResponse {
    fn decode(packet: &Msg) -> Result<DeleteCardResponse> {
        validate!(packet, 0x52);

        let response = DeleteCardResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeleteAllCardsResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for DeleteAllCardsResponse {
    fn decode(packet: &Msg) -> Result<DeleteAllCardsResponse> {
        validate!(packet, 0x54);

        let response = DeleteAllCardsResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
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

impl Decode for GetEventResponse {
    fn decode(packet: &Msg) -> Result<GetEventResponse> {
        validate!(packet, 0xb0);

        let response = GetEventResponse {
            controller: unpack(packet, 4)?,
            index: unpack(packet, 8)?,
            event_type: unpack(packet, 12)?,
            access_granted: unpack(packet, 13)?,
            door: unpack(packet, 14)?,
            direction: unpack(packet, 15)?,
            card: unpack(packet, 16)?,
            timestamp: unpack(packet, 20)?,
            reason: unpack(packet, 27)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetEventIndexResponse {
    pub controller: u32,
    pub index: u32,
}

impl Decode for GetEventIndexResponse {
    fn decode(packet: &Msg) -> Result<GetEventIndexResponse> {
        validate!(packet, 0xb4);

        let response = GetEventIndexResponse {
            controller: unpack(packet, 4)?,
            index: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetEventIndexResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetEventIndexResponse {
    fn decode(packet: &Msg) -> Result<SetEventIndexResponse> {
        validate!(packet, 0xb2);

        let response = SetEventIndexResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecordSpecialEventsResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for RecordSpecialEventsResponse {
    fn decode(packet: &Msg) -> Result<RecordSpecialEventsResponse> {
        validate!(packet, 0x8e);

        let response = RecordSpecialEventsResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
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

impl Decode for GetTimeProfileResponse {
    fn decode(packet: &Msg) -> Result<GetTimeProfileResponse> {
        validate!(packet, 0x98);

        let segment_1_start: Option<HHmm> = unpack(packet, 24)?;
        let segment_1_end: Option<HHmm> = unpack(packet, 26)?;
        let segment_2_start: Option<HHmm> = unpack(packet, 28)?;
        let segment_2_end: Option<HHmm> = unpack(packet, 30)?;
        let segment_3_start: Option<HHmm> = unpack(packet, 32)?;
        let segment_3_end: Option<HHmm> = unpack(packet, 34)?;

        let response = GetTimeProfileResponse {
            controller: unpack(packet, 4)?,
            profile: unpack(packet, 8)?,
            start_date: unpack(packet, 9)?,
            end_date: unpack(packet, 13)?,
            monday: unpack(packet, 17)?,
            tuesday: unpack(packet, 18)?,
            wednesday: unpack(packet, 19)?,
            thursday: unpack(packet, 20)?,
            friday: unpack(packet, 21)?,
            saturday: unpack(packet, 22)?,
            sunday: unpack(packet, 23)?,
            segment_1_start: segment_1_start.map(|t| t.0),
            segment_1_end: segment_1_end.map(|t| t.0),
            segment_2_start: segment_2_start.map(|t| t.0),
            segment_2_end: segment_2_end.map(|t| t.0),
            segment_3_start: segment_3_start.map(|t| t.0),
            segment_3_end: segment_3_end.map(|t| t.0),
            linked_profile: unpack(packet, 36)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetTimeProfileResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetTimeProfileResponse {
    fn decode(packet: &Msg) -> Result<SetTimeProfileResponse> {
        validate!(packet, 0x88);

        let response = SetTimeProfileResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearTimeProfilesResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for ClearTimeProfilesResponse {
    fn decode(packet: &Msg) -> Result<ClearTimeProfilesResponse> {
        validate!(packet, 0x8a);

        let response = ClearTimeProfilesResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddTaskResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for AddTaskResponse {
    fn decode(packet: &Msg) -> Result<AddTaskResponse> {
        validate!(packet, 0xa8);

        let response = AddTaskResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RefreshTaskListResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for RefreshTaskListResponse {
    fn decode(packet: &Msg) -> Result<RefreshTaskListResponse> {
        validate!(packet, 0xac);

        let response = RefreshTaskListResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClearTaskListResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for ClearTaskListResponse {
    fn decode(packet: &Msg) -> Result<ClearTaskListResponse> {
        validate!(packet, 0xa6);

        let response = ClearTaskListResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetPCControlResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetPCControlResponse {
    fn decode(packet: &Msg) -> Result<SetPCControlResponse> {
        validate!(packet, 0xa0);

        let response = SetPCControlResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetInterlockResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetInterlockResponse {
    fn decode(packet: &Msg) -> Result<SetInterlockResponse> {
        validate!(packet, 0xa2);

        let response = SetInterlockResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActivateKeypadsResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for ActivateKeypadsResponse {
    fn decode(packet: &Msg) -> Result<ActivateKeypadsResponse> {
        validate!(packet, 0xa4);

        let response = ActivateKeypadsResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GetAntiPassbackResponse {
    pub controller: u32,
    pub antipassback: u8,
}

impl Decode for GetAntiPassbackResponse {
    fn decode(packet: &Msg) -> Result<GetAntiPassbackResponse> {
        validate!(packet, 0x86);

        let response = GetAntiPassbackResponse {
            controller: unpack(packet, 4)?,
            antipassback: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetAntiPassbackResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetAntiPassbackResponse {
    fn decode(packet: &Msg) -> Result<SetAntiPassbackResponse> {
        validate!(packet, 0x84);

        let response = SetAntiPassbackResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SetFirstCardResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for SetFirstCardResponse {
    fn decode(packet: &Msg) -> Result<SetFirstCardResponse> {
        validate!(packet, 0xaa);

        let response = SetFirstCardResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RestoreDefaultParametersResponse {
    pub controller: u32,
    pub ok: bool,
}

impl Decode for RestoreDefaultParametersResponse {
    fn decode(packet: &Msg) -> Result<RestoreDefaultParametersResponse> {
        validate!(packet, 0xc8);

        let response = RestoreDefaultParametersResponse {
            controller: unpack(packet, 4)?,
            ok: unpack(packet, 8)?,
        };

        Ok(response)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListenEvent {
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

impl Decode for ListenEvent {
    fn decode(packet: &Msg) -> Result<ListenEvent> {
        validate!(packet, 0x20);

        let date: ShortDate = unpack(packet, 51)?;

        let response = ListenEvent {
            controller: unpack(packet, 4)?,
            system_date: date.0,
            system_time: unpack(packet, 37)?,
            door_1_open: unpack(packet, 28)?,
            door_2_open: unpack(packet, 29)?,
            door_3_open: unpack(packet, 30)?,
            door_4_open: unpack(packet, 31)?,
            door_1_button: unpack(packet, 32)?,
            door_2_button: unpack(packet, 33)?,
            door_3_button: unpack(packet, 34)?,
            door_4_button: unpack(packet, 35)?,
            relays: unpack(packet, 49)?,
            inputs: unpack(packet, 50)?,
            system_error: unpack(packet, 36)?,
            special_info: unpack(packet, 48)?,
            event_index: unpack(packet, 8)?,
            event_type: unpack(packet, 12)?,
            event_access_granted: unpack(packet, 13)?,
            event_door: unpack(packet, 14)?,
            event_direction: unpack(packet, 15)?,
            event_card: unpack(packet, 16)?,
            event_timestamp: unpack(packet, 20)?,
            event_reason: unpack(packet, 27)?,
            sequence_no: unpack(packet, 40)?,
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

pub fn get_listener_addr_port_response(packet: &Msg) -> Result<GetListenerAddrPortResponse> {
    GetListenerAddrPortResponse::decode(packet)
}

pub fn set_listener_addr_port_response(packet: &Msg) -> Result<SetListenerAddrPortResponse> {
    SetListenerAddrPortResponse::decode(packet)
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

pub fn clear_task_list_response(packet: &Msg) -> Result<ClearTaskListResponse> {
    ClearTaskListResponse::decode(packet)
}

pub fn set_pc_control_response(packet: &Msg) -> Result<SetPCControlResponse> {
    SetPCControlResponse::decode(packet)
}

pub fn set_interlock_response(packet: &Msg) -> Result<SetInterlockResponse> {
    SetInterlockResponse::decode(packet)
}

pub fn activate_keypads_response(packet: &Msg) -> Result<ActivateKeypadsResponse> {
    ActivateKeypadsResponse::decode(packet)
}

pub fn get_antipassback_response(packet: &Msg) -> Result<GetAntiPassbackResponse> {
    GetAntiPassbackResponse::decode(packet)
}

pub fn set_antipassback_response(packet: &Msg) -> Result<SetAntiPassbackResponse> {
    SetAntiPassbackResponse::decode(packet)
}

pub fn set_firstcard_response(packet: &Msg) -> Result<SetFirstCardResponse> {
    SetFirstCardResponse::decode(packet)
}

pub fn restore_default_parameters_response(packet: &Msg) -> Result<RestoreDefaultParametersResponse> {
    RestoreDefaultParametersResponse::decode(packet)
}

pub fn listen_event(packet: &Msg) -> Result<ListenEvent> {
    ListenEvent::decode(packet)
}

/// Converts a slice of BCD-encoded bytes into a decimal string.
///
/// Each byte is formatted as two hexadecimal digits, and the resulting string
/// is checked to ensure that it contains only decimal digits. If the value
/// contains any non-decimal digits (i.e. invalid BCD), the macro panics.
///
/// # Arguments
///
/// * `$slice` - An expression that evaluates to a slice or collection of bytes.
///
/// # Returns
///
/// A `String` containing the decimal representation of the BCD value. Returns an
//  error if the string contains characters other than decimal digits.
///
/// # Examples
///
/// ```
/// let bytes = [0x12, 0x34, 0x56];
/// let value = bcd2string!(&bytes);
///
/// assert_eq!(value, "123456");
/// ```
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

impl unpack<u8> for u8 {
    fn unpack(packet: &Msg, offset: usize) -> Result<u8> {
        Ok(packet[offset])
    }
}

impl unpack<u16> for u16 {
    fn unpack(packet: &Msg, offset: usize) -> Result<u16> {
        let mut bytes: [u8; 2] = [0; 2];

        bytes.clone_from_slice(&packet[offset..offset + 2]);

        Ok(u16::from_le_bytes(bytes))
    }
}

impl unpack<u24> for u24 {
    fn unpack(packet: &Msg, offset: usize) -> Result<u24> {
        let mut bytes: [u8; 4] = [0; 4];

        bytes[0] = packet[offset];
        bytes[1] = packet[offset + 1];
        bytes[2] = packet[offset + 2];
        bytes[3] = 0;

        Ok(u24(u32::from_le_bytes(bytes)))
    }
}

impl unpack<u32> for u32 {
    fn unpack(packet: &Msg, offset: usize) -> Result<u32> {
        let mut bytes: [u8; 4] = [0; 4];

        bytes.clone_from_slice(&packet[offset..offset + 4]);

        Ok(u32::from_le_bytes(bytes))
    }
}

impl unpack<bool> for bool {
    fn unpack(packet: &Msg, offset: usize) -> Result<bool> {
        Ok(packet[offset] != 0x00)
    }
}

#[allow(non_snake_case)]
impl unpack<Ipv4Addr> for Ipv4Addr {
    fn unpack(packet: &Msg, offset: usize) -> Result<Ipv4Addr> {
        let u0 = packet[offset];
        let u1 = packet[offset + 1];
        let u2 = packet[offset + 2];
        let u3 = packet[offset + 3];

        Ok(Ipv4Addr::new(u0, u1, u2, u3))
    }
}

#[allow(non_snake_case)]
impl unpack<SocketAddrV4> for SocketAddrV4 {
    fn unpack(packet: &Msg, offset: usize) -> Result<SocketAddrV4> {
        let u0 = packet[offset];
        let u1 = packet[offset + 1];
        let u2 = packet[offset + 2];
        let u3 = packet[offset + 3];

        let bytes: [u8; 2] = [packet[offset + 4], packet[offset + 5]];

        let addr = Ipv4Addr::new(u0, u1, u2, u3);
        let port = u16::from_le_bytes(bytes);

        Ok(SocketAddrV4::new(addr, port))
    }
}

#[allow(non_snake_case)]
impl unpack<MAC> for MAC {
    fn unpack(packet: &Msg, offset: usize) -> Result<MAC> {
        let mac = format!(
            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            packet[offset],
            packet[offset + 1],
            packet[offset + 2],
            packet[offset + 3],
            packet[offset + 4],
            packet[offset + 5]
        );

        Ok(MAC(mac))
    }
}

impl unpack<Version> for Version {
    fn unpack(packet: &Msg, offset: usize) -> Result<Version> {
        let major = packet[offset];
        let minor = packet[offset + 1];

        Ok(Version(format!("v{major:x}.{minor:02x}").to_string()))
    }
}

impl unpack<NaiveDateTime> for NaiveDateTime {
    fn unpack(packet: &Msg, offset: usize) -> Result<NaiveDateTime> {
        let slice: &[u8; 7] = packet[offset..offset + 7].try_into().unwrap();
        let s: String = bcd2string!(slice);

        match NaiveDateTime::parse_from_str(&s, "%Y%m%d%H%M%S") {
            Ok(datetime) => Ok(datetime),
            Err(_) => Err(Error::from(format!("invalid date/time string {}", s))),
        }
    }
}

impl unpack<Option<NaiveDateTime>> for Option<NaiveDateTime> {
    fn unpack(packet: &Msg, offset: usize) -> Result<Option<NaiveDateTime>> {
        let slice: &[u8; 7] = packet[offset..offset + 7].try_into().unwrap();
        let s: String = bcd2string!(slice);

        match NaiveDateTime::parse_from_str(&s, "%Y%m%d%H%M%S") {
            Ok(datetime) => Ok(Some(datetime)),
            Err(_) => Ok(None),
        }
    }
}

impl unpack<NaiveDate> for NaiveDate {
    fn unpack(packet: &Msg, offset: usize) -> Result<NaiveDate> {
        let slice: &[u8; 4] = packet[offset..offset + 4].try_into().unwrap();
        let s = bcd2string!(slice);

        match NaiveDate::parse_from_str(&s, "%Y%m%d") {
            Ok(date) => Ok(date),
            Err(_) => Err(Error::from(format!("invalid date string {}", s))),
        }
    }
}

impl unpack<ShortDate> for ShortDate {
    fn unpack(packet: &Msg, offset: usize) -> Result<ShortDate> {
        let slice: &[u8; 3] = packet[offset..offset + 3].try_into().unwrap();
        let s = format!("20{}", bcd2string!(slice));

        match NaiveDate::parse_from_str(&s, "%Y%m%d") {
            Ok(date) => Ok(ShortDate(date)),
            Err(_) => Err(Error::from(format!("invalid date string {}", s))),
        }
    }
}

impl unpack<Option<NaiveDate>> for Option<NaiveDate> {
    fn unpack(packet: &Msg, offset: usize) -> Result<Option<NaiveDate>> {
        let slice: &[u8; 4] = packet[offset..offset + 4].try_into().unwrap();
        let s: String = bcd2string!(slice);

        match NaiveDate::parse_from_str(&s, "%Y%m%d") {
            Ok(date) => Ok(Some(date)),
            Err(_) => Ok(None),
        }
    }
}

impl unpack<NaiveTime> for NaiveTime {
    fn unpack(packet: &Msg, offset: usize) -> Result<NaiveTime> {
        let slice: &[u8; 3] = packet[offset..offset + 3].try_into().unwrap();
        let s: String = bcd2string!(slice);

        match NaiveTime::parse_from_str(&s, "%H%M%S") {
            Ok(time) => Ok(time),
            Err(_) => Err(Error::from(format!("invalid time string {}", s))),
        }
    }
}

#[allow(non_snake_case)]
impl unpack<Option<HHmm>> for Option<HHmm> {
    fn unpack(packet: &Msg, offset: usize) -> Result<Option<HHmm>> {
        let slice: &[u8; 2] = packet[offset..offset + 2].try_into().unwrap();
        let s: String = bcd2string!(slice);

        match NaiveTime::parse_from_str(&s, "%H%M") {
            Ok(time) => Ok(Some(HHmm(time))),
            Err(_) => Err(Error::from(format!("invalid HH:mm string {}", s))),
        }
    }
}

#[cfg(test)]
mod generated_tests {
    use super::*;

    include!("generated/decode_tests.rs");
    include!("generated/invalid_SOM_tests.rs");
    include!("generated/invalid_opcode_tests.rs");
}
