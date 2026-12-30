use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use std::net::{Ipv4Addr, SocketAddrV4};

use super::Msg;
use super::Result;
use super::enums::DoorMode;
use super::error::Error;

const MAGIC: u32 = 0x55aaaa55;

#[allow(non_camel_case_types)]
struct u24(u32);
struct HHmm(NaiveTime);

/// Converts a decimal string into a fixed-size array of BCD-encoded bytes.
///
/// # Arguments
///
/// * `$bcd` - An expression evaluating to a string containing decimal digits.
/// * `$size` - The number of bytes in the resulting array.
///
/// # Returns
///
/// A fixed-size `[u8; $size]` array containing the BCD-encoded value.
/// Unused leading nibbles are zero-filled.
///
/// # Examples
///
/// ```
/// let bytes = string2bcd!("12345", 3)?;
///
/// assert_eq!(bytes, [0x01, 0x23, 0x45]);
/// ```
#[macro_export]
macro_rules! string2bcd {
    ($bcd:expr, $size:expr) => {{
        let mut nibbles: [u8; 2 * $size] = [0; 2 * $size];
        let mut bytes: [u8; $size] = [0; $size];
        let mut ix = 0;

        if $bcd.len() % 2 != 0 {
            ix = 1;
        }

        for ch in $bcd.chars() {
            nibbles[ix] = bcd(ch)?;
            ix += 1;
        }

        for (i, pair) in nibbles.chunks(2).enumerate() {
            bytes[i] = (pair[0] << 4) | pair[1];
        }

        bytes
    }};
}

#[allow(non_camel_case_types)]
trait pack {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()>;
}

fn pack<T: pack + ?Sized>(v: &T, packet: &mut Msg, offset: usize) -> Result<()> {
    v.pack(packet, offset)
}

fn bcd(ch: char) -> Result<u8> {
    match ch {
        '0' => Ok(0),
        '1' => Ok(1),
        '2' => Ok(2),
        '3' => Ok(3),
        '4' => Ok(4),
        '5' => Ok(5),
        '6' => Ok(6),
        '7' => Ok(7),
        '8' => Ok(8),
        '9' => Ok(9),
        _ => Err(Error::from(format!("invalid BCD digit {ch}"))),
    }
}

pub fn get_controller_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x94;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

#[allow(non_snake_case)]
pub fn set_IPv4_request(controller: u32, address: Ipv4Addr, netmask: Ipv4Addr, gateway: Ipv4Addr) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x96;

    pack(&controller, &mut packet, 4)?;
    pack(&address, &mut packet, 8)?;
    pack(&netmask, &mut packet, 12)?;
    pack(&gateway, &mut packet, 16)?;
    pack(&MAGIC, &mut packet, 20)?;

    Ok(packet)
}

pub fn get_time_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x32;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

pub fn set_time_request(controller: u32, datetime: NaiveDateTime) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x30;

    pack(&controller, &mut packet, 4)?;
    pack(&datetime, &mut packet, 8)?;

    Ok(packet)
}

pub fn get_listener_addr_port_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x92;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

pub fn set_listener_addr_port_request(controller: u32, address: SocketAddrV4, interval: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x90;

    pack(&controller, &mut packet, 4)?;
    pack(address.ip(), &mut packet, 8)?;
    pack(&address.port(), &mut packet, 12)?;
    pack(&interval, &mut packet, 14)?;

    Ok(packet)
}

pub fn get_door_request(controller: u32, door: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x82;

    pack(&controller, &mut packet, 4)?;
    pack(&door, &mut packet, 8)?;

    Ok(packet)
}

pub fn set_door_request(controller: u32, door: u8, mode: DoorMode, delay: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x80;

    pack(&controller, &mut packet, 4)?;
    pack(&door, &mut packet, 8)?;

    match mode {
        DoorMode::NormallyOpen => pack(&1u8, &mut packet, 9)?,
        DoorMode::NormallyClosed => pack(&2u8, &mut packet, 9)?,
        DoorMode::Controlled => pack(&3u8, &mut packet, 9)?,
        _ => return Err(Error::from("invalid door control mode".to_string())),
    }

    pack(&delay, &mut packet, 10)?;

    Ok(packet)
}

pub fn set_door_passcodes_request(
    controller: u32,
    door: u8,
    passcode1: u32,
    passcode2: u32,
    passcode3: u32,
    passcode4: u32,
) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x8c;

    pack(&controller, &mut packet, 4)?;
    pack(&door, &mut packet, 8)?;

    if passcode1 <= 999999 {
        pack(&passcode1, &mut packet, 12)?;
    }

    if passcode2 <= 999999 {
        pack(&passcode2, &mut packet, 16)?;
    }

    if passcode3 <= 999999 {
        pack(&passcode3, &mut packet, 20)?;
    }

    if passcode4 < 999999 {
        pack(&passcode4, &mut packet, 24)?;
    }

    Ok(packet)
}

pub fn open_door_request(controller: u32, door: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x40;

    pack(&controller, &mut packet, 4)?;
    pack(&door, &mut packet, 8)?;

    Ok(packet)
}

pub fn get_status_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x20;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

pub fn get_cards_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x58;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

pub fn get_card_request(controller: u32, card: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x5a;

    pack(&controller, &mut packet, 4)?;
    pack(&card, &mut packet, 8)?;

    Ok(packet)
}

pub fn get_card_at_index_request(controller: u32, index: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x5c;

    pack(&controller, &mut packet, 4)?;
    pack(&index, &mut packet, 8)?;

    Ok(packet)
}

#[allow(non_snake_case)]
#[allow(clippy::too_many_arguments)]
pub fn put_card_request(
    controller: u32,
    card: u32,
    start_date: NaiveDate,
    end_date: NaiveDate,
    door1: u8,
    door2: u8,
    door3: u8,
    door4: u8,
    PIN: u32,
    firstcard: u8,
) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x50;

    pack(&controller, &mut packet, 4)?;
    pack(&card, &mut packet, 8)?;
    pack(&start_date, &mut packet, 12)?;
    pack(&end_date, &mut packet, 16)?;
    pack(&door1, &mut packet, 20)?;
    pack(&door2, &mut packet, 21)?;
    pack(&door3, &mut packet, 22)?;
    pack(&door4, &mut packet, 23)?;
    pack(&u24(PIN), &mut packet, 24)?;
    pack(&firstcard, &mut packet, 27)?;

    Ok(packet)
}

pub fn delete_card_request(controller: u32, card: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x52;

    pack(&controller, &mut packet, 4)?;
    pack(&card, &mut packet, 8)?;

    Ok(packet)
}

pub fn delete_cards_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x54;

    pack(&controller, &mut packet, 4)?;
    pack(&MAGIC, &mut packet, 8)?;

    Ok(packet)
}

pub fn get_event_request(controller: u32, index: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xb0;

    pack(&controller, &mut packet, 4)?;
    pack(&index, &mut packet, 8)?;

    Ok(packet)
}

pub fn get_event_index_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xb4;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

pub fn set_event_index_request(controller: u32, index: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xb2;

    pack(&controller, &mut packet, 4)?;
    pack(&index, &mut packet, 8)?;
    pack(&MAGIC, &mut packet, 12)?;

    Ok(packet)
}

pub fn record_special_events_request(controller: u32, enabled: bool) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x8e;

    pack(&controller, &mut packet, 4)?;
    pack(&enabled, &mut packet, 8)?;

    Ok(packet)
}

pub fn get_time_profile_request(controller: u32, profile: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x98;

    pack(&controller, &mut packet, 4)?;
    pack(&profile, &mut packet, 8)?;

    Ok(packet)
}

pub fn clear_time_profiles_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x8a;

    pack(&controller, &mut packet, 4)?;
    pack(&MAGIC, &mut packet, 8)?;

    Ok(packet)
}

#[allow(clippy::too_many_arguments)]
pub fn set_time_profile_request(
    controller: u32,
    profile: u8,
    start_date: NaiveDate,
    end_date: NaiveDate,
    monday: bool,
    tuesday: bool,
    wednesday: bool,
    thursday: bool,
    friday: bool,
    saturday: bool,
    sunday: bool,
    segment1_start: NaiveTime,
    segment1_end: NaiveTime,
    segment2_start: NaiveTime,
    segment2_end: NaiveTime,
    segment3_start: NaiveTime,
    segment3_end: NaiveTime,
    linked: u8,
) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x88;

    pack(&controller, &mut packet, 4)?;
    pack(&profile, &mut packet, 8)?;
    pack(&start_date, &mut packet, 9)?;
    pack(&end_date, &mut packet, 13)?;
    pack(&monday, &mut packet, 17)?;
    pack(&tuesday, &mut packet, 18)?;
    pack(&wednesday, &mut packet, 19)?;
    pack(&thursday, &mut packet, 20)?;
    pack(&friday, &mut packet, 21)?;
    pack(&saturday, &mut packet, 22)?;
    pack(&sunday, &mut packet, 23)?;
    pack(&HHmm(segment1_start), &mut packet, 24)?;
    pack(&HHmm(segment1_end), &mut packet, 26)?;
    pack(&HHmm(segment2_start), &mut packet, 28)?;
    pack(&HHmm(segment2_end), &mut packet, 30)?;
    pack(&HHmm(segment3_start), &mut packet, 32)?;
    pack(&HHmm(segment3_end), &mut packet, 34)?;
    pack(&linked, &mut packet, 36)?;

    Ok(packet)
}

#[allow(clippy::too_many_arguments)]
pub fn add_task_request(
    controller: u32,
    task: u8,
    start_date: NaiveDate,
    end_date: NaiveDate,
    monday: bool,
    tuesday: bool,
    wednesday: bool,
    thursday: bool,
    friday: bool,
    saturday: bool,
    sunday: bool,
    start_time: NaiveTime,
    door: u8,
    more_cards: u8,
) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xa8;

    pack(&controller, &mut packet, 4)?;
    pack(&start_date, &mut packet, 8)?;
    pack(&end_date, &mut packet, 12)?;
    pack(&monday, &mut packet, 16)?;
    pack(&tuesday, &mut packet, 17)?;
    pack(&wednesday, &mut packet, 18)?;
    pack(&thursday, &mut packet, 19)?;
    pack(&friday, &mut packet, 20)?;
    pack(&saturday, &mut packet, 21)?;
    pack(&sunday, &mut packet, 22)?;
    pack(&HHmm(start_time), &mut packet, 23)?;
    pack(&door, &mut packet, 25)?;
    pack(&task, &mut packet, 26)?;
    pack(&more_cards, &mut packet, 27)?;

    Ok(packet)
}

pub fn refresh_task_list_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xac;

    pack(&controller, &mut packet, 4)?;
    pack(&MAGIC, &mut packet, 8)?;

    Ok(packet)
}

pub fn clear_task_list_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xa6;

    pack(&controller, &mut packet, 4)?;
    pack(&MAGIC, &mut packet, 8)?;

    Ok(packet)
}

pub fn set_pc_control_request(controller: u32, enable: bool) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xa0;

    pack(&controller, &mut packet, 4)?;
    pack(&MAGIC, &mut packet, 8)?;
    pack(&enable, &mut packet, 12)?;

    Ok(packet)
}

pub fn set_interlock_request(controller: u32, interlocks: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xa2;

    pack(&controller, &mut packet, 4)?;
    pack(&interlocks, &mut packet, 8)?;

    Ok(packet)
}

pub fn activate_keypads_request(
    controller: u32,
    reader1: bool,
    reader2: bool,
    reader3: bool,
    reader4: bool,
) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xa4;

    pack(&controller, &mut packet, 4)?;
    pack(&reader1, &mut packet, 8)?;
    pack(&reader2, &mut packet, 9)?;
    pack(&reader3, &mut packet, 10)?;
    pack(&reader4, &mut packet, 11)?;

    Ok(packet)
}

pub fn get_antipassback_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x86;

    pack(&controller, &mut packet, 4)?;

    Ok(packet)
}

pub fn set_antipassback_request(controller: u32, antipassback: u8) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0x84;

    pack(&controller, &mut packet, 4)?;
    pack(&antipassback, &mut packet, 8)?;

    Ok(packet)
}

#[allow(clippy::too_many_arguments)]
pub fn set_firstcard_request(
    controller: u32,
    door: u8,
    start_time: NaiveTime,
    end_time: NaiveTime,
    active_mode: DoorMode,
    inactive_mode: DoorMode,
    monday: bool,
    tuesday: bool,
    wednesday: bool,
    thursday: bool,
    friday: bool,
    saturday: bool,
    sunday: bool,
) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xaa;

    pack(&controller, &mut packet, 4)?;
    pack(&door, &mut packet, 8)?;
    pack(&HHmm(start_time), &mut packet, 9)?;

    match active_mode {
        DoorMode::Controlled => pack(&0u8, &mut packet, 11)?,
        DoorMode::NormallyOpen => pack(&1u8, &mut packet, 11)?,
        DoorMode::NormallyClosed => pack(&2u8, &mut packet, 11)?,
        _ => return Err(Error::from("invalid active door control mode".to_string())),
    }

    pack(&HHmm(end_time), &mut packet, 12)?;

    match inactive_mode {
        DoorMode::Controlled => pack(&0u8, &mut packet, 14)?,
        DoorMode::NormallyOpen => pack(&1u8, &mut packet, 14)?,
        DoorMode::NormallyClosed => pack(&2u8, &mut packet, 14)?,
        DoorMode::FirstCardOnly => pack(&3u8, &mut packet, 14)?,
    }

    pack(&monday, &mut packet, 15)?;
    pack(&tuesday, &mut packet, 16)?;
    pack(&wednesday, &mut packet, 17)?;
    pack(&thursday, &mut packet, 18)?;
    pack(&friday, &mut packet, 19)?;
    pack(&saturday, &mut packet, 20)?;
    pack(&sunday, &mut packet, 21)?;

    Ok(packet)
}

pub fn restore_default_parameters_request(controller: u32) -> Result<Msg> {
    let mut packet = [0x00; 64];

    packet[0] = 0x17;
    packet[1] = 0xc8;

    pack(&controller, &mut packet, 4)?;
    pack(&MAGIC, &mut packet, 8)?;

    Ok(packet)
}

impl pack for u8 {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        packet[offset] = *self;
        Ok(())
    }
}

impl pack for u16 {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let bytes = self.to_le_bytes();

        packet[offset..offset + 2].clone_from_slice(&bytes);
        Ok(())
    }
}

impl pack for u24 {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let bytes = self.0.to_le_bytes();

        packet[offset] = bytes[0];
        packet[offset + 1] = bytes[1];
        packet[offset + 2] = bytes[2];

        Ok(())
    }
}

impl pack for u32 {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let bytes = self.to_le_bytes();

        packet[offset..offset + 4].clone_from_slice(&bytes);
        Ok(())
    }
}

impl pack for bool {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        if *self {
            packet[offset] = 0x01;
        } else {
            packet[offset] = 0x00;
        }

        Ok(())
    }
}

impl pack for Ipv4Addr {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let addr = self.octets();

        packet[offset..offset + 4].clone_from_slice(&addr);
        Ok(())
    }
}

impl pack for NaiveDate {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let s = self.format("%Y%m%d");
        let bcd = string2bcd!(s.to_string(), 4);

        packet[offset..offset + 4].clone_from_slice(&bcd);
        Ok(())
    }
}

impl pack for NaiveDateTime {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let s = self.format("%Y%m%d%H%M%S");
        let bcd = string2bcd!(s.to_string(), 7);

        packet[offset..offset + 7].clone_from_slice(&bcd);
        Ok(())
    }
}

impl pack for HHmm {
    fn pack(&self, packet: &mut Msg, offset: usize) -> Result<()> {
        let s = self.0.format("%H%M");
        let bcd = string2bcd!(s.to_string(), 2);

        packet[offset..offset + 2].clone_from_slice(&bcd);
        Ok(())
    }
}

#[cfg(test)]
mod generated_tests {
    use super::*;

    include!("generated/encode_tests.rs");
}
