use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use std::collections::HashMap;
use std::net::Ipv4Addr;

use crate::enums::{Direction, DoorMode, EventType, Reason, TaskType};

#[derive(Clone, Debug, PartialEq)]
pub struct ControllerRecord {
    pub controller: u32,
    pub ip_address: Ipv4Addr,
    pub subnet_mask: Ipv4Addr,
    pub gateway: Ipv4Addr,
    #[allow(non_snake_case)]
    pub MAC_address: String,
    pub version: String,
    pub date: NaiveDate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatusRecord {
    pub system_datetime: NaiveDateTime,
    pub system_error: u8,
    pub system_special_info: u8,
    pub doors: Doors,
    pub alarms: Alarms,
    pub event: Option<Event>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Doors {
    pub open: HashMap<u8, bool>,
    pub button: HashMap<u8, bool>,
    pub unlocked: HashMap<u8, bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alarms {
    pub flags: u8,
    pub fire: bool,
    pub lock_forced: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub index: u32,
    pub event: EventType,
    pub timestamp: Option<NaiveDateTime>,
    pub door: u8,
    pub direction: Direction,
    pub card: u32,
    pub access_granted: bool,
    pub reason: Reason,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DoorRecord {
    pub door: u8,
    pub mode: DoorMode,
    pub delay: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardRecord {
    pub card: u32,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub permissions: HashMap<u8, u8>,
    #[allow(non_snake_case)]
    pub PIN: Option<u32>,
    pub first_card: HashMap<u8, bool>,
}

impl CardRecord {
    pub fn permission(&self, door: u8) -> u8 {
        self.permissions.get(&door).copied().unwrap_or(0)
    }

    pub fn first_card(&self, door: u8) -> bool {
        self.first_card.get(&door).copied().unwrap_or(false)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EventRecord {
    pub controller: u32,
    pub index: u32,
    pub event: EventType,
    pub timestamp: Option<NaiveDateTime>,
    pub door: u8,
    pub direction: Direction,
    pub card: u32,
    pub access_granted: bool,
    pub reason: Reason,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimeProfile {
    pub profile: u8,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub weekdays: HashMap<Weekday, bool>,
    pub segments: Vec<Segment>,
    pub linked: Option<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub start: NaiveTime,
    pub end: NaiveTime,
}

impl TimeProfile {
    pub fn new(profile: u8) -> Self {
        Self {
            profile,
            start_date: None,
            end_date: None,
            weekdays: HashMap::new(),
            segments: Vec::new(),
            linked: None,
        }
    }

    pub fn with_start_date(mut self, date: NaiveDate) -> Self {
        self.start_date = Some(date);
        self
    }

    pub fn with_end_date(mut self, date: NaiveDate) -> Self {
        self.end_date = Some(date);
        self
    }

    pub fn with_weekday(mut self, day: Weekday) -> Self {
        self.weekdays.insert(day, true);
        self
    }

    pub fn with_weekdays(mut self, days: impl IntoIterator<Item = Weekday>) -> Self {
        for day in days {
            self.weekdays.insert(day, true);
        }
        self
    }

    pub fn with_segment(mut self, segment: Segment) -> Self {
        self.segments.push(segment);
        self
    }

    pub fn with_segments<I>(mut self, segments: I) -> Self
    where
        I: IntoIterator<Item = Segment>,
    {
        self.segments.extend(segments);
        self
    }

    pub fn with_linked(mut self, linked: u8) -> Self {
        self.linked = Some(linked);
        self
    }
}

impl Segment {
    pub fn from(start: Option<NaiveTime>, end: Option<NaiveTime>) -> Option<Self> {
        let unknown = NaiveTime::from_hms_opt(0, 0, 0)?;

        let segment = match (start, end) {
            (Some(p), Some(q)) => Self { start: p, end: q },
            (Some(p), None) => Self { start: p, end: unknown },
            (None, Some(q)) => Self { start: unknown, end: q },
            (None, None) => Self {
                start: unknown,
                end: unknown,
            },
        };

        if segment.start == unknown && segment.end == unknown {
            None
        } else {
            Some(segment)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub task: TaskType,
    pub door: u8,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub weekdays: HashMap<Weekday, bool>,
    pub start_time: Option<NaiveTime>,
    pub more_cards: Option<u8>,
}

impl Task {
    pub fn new(task: TaskType, door: u8) -> Self {
        Self {
            task,
            door,
            start_date: None,
            end_date: None,
            weekdays: HashMap::new(),
            start_time: None,
            more_cards: None,
        }
    }

    pub fn with_start_date(mut self, date: NaiveDate) -> Self {
        self.start_date = Some(date);
        self
    }

    pub fn with_end_date(mut self, date: NaiveDate) -> Self {
        self.end_date = Some(date);
        self
    }

    pub fn with_weekday(mut self, day: Weekday) -> Self {
        self.weekdays.insert(day, true);
        self
    }

    pub fn with_weekdays(mut self, days: impl IntoIterator<Item = Weekday>) -> Self {
        for day in days {
            self.weekdays.insert(day, true);
        }
        self
    }

    pub fn with_start_time(mut self, time: NaiveTime) -> Self {
        self.start_time = Some(time);
        self
    }

    pub fn with_more_cards(mut self, more_cards: u8) -> Self {
        self.more_cards = Some(more_cards);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FirstCard {
    pub door: u8,
    pub start_time: Option<NaiveTime>,
    pub end_time: Option<NaiveTime>,
    pub active_mode: Option<DoorMode>,
    pub inactive_mode: Option<DoorMode>,
    pub weekdays: HashMap<Weekday, bool>,
}

impl FirstCard {
    pub fn new(door: u8) -> Self {
        Self {
            door,
            start_time: None,
            end_time: None,
            active_mode: None,
            inactive_mode: None,
            weekdays: HashMap::new(),
        }
    }

    pub fn with_start_time(mut self, time: NaiveTime) -> Self {
        self.start_time = Some(time);
        self
    }

    pub fn with_end_time(mut self, time: NaiveTime) -> Self {
        self.end_time = Some(time);
        self
    }

    pub fn with_active_mode(mut self, mode: DoorMode) -> Self {
        if mode == DoorMode::Controlled || mode == DoorMode::NormallyOpen || mode == DoorMode::NormallyClosed {
            self.active_mode = Some(mode);
        }

        self
    }

    pub fn with_inactive_mode(mut self, mode: DoorMode) -> Self {
        self.inactive_mode = Some(mode);
        self
    }

    pub fn with_weekday(mut self, day: Weekday) -> Self {
        self.weekdays.insert(day, true);
        self
    }

    pub fn with_weekdays(mut self, days: impl IntoIterator<Item = Weekday>) -> Self {
        for day in days {
            self.weekdays.insert(day, true);
        }
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListenEvent {
    pub controller: u32,
    pub datetime: NaiveDateTime,
    pub doors: Doors,
    pub event: Option<Event>,
    pub alarms: Option<Alarms>,
    pub error: u8,
    pub other: u8,
}
