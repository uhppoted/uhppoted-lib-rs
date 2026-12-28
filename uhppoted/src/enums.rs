use super::error;
use super::error::ErrorKind;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DoorMode {
    NormallyOpen,
    NormallyClosed,
    Controlled,
    FirstCardOnly,
}

impl From<DoorMode> for u8 {
    fn from(mode: DoorMode) -> Self {
        match mode {
            DoorMode::NormallyOpen => 1,
            DoorMode::NormallyClosed => 2,
            DoorMode::Controlled => 3,
            _ => 0,
        }
    }
}

impl TryFrom<u8> for DoorMode {
    type Error = error::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::NormallyOpen),
            2 => Ok(Self::NormallyClosed),
            3 => Ok(Self::Controlled),
            _ => Err(ErrorKind::InvalidDoorMode.into()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EventType {
    Unknown,
    Swipe,
    Door,
    Alarm,
}

impl From<u8> for EventType {
    fn from(value: u8) -> EventType {
        match value {
            1 => Self::Swipe,
            2 => Self::Door,
            3 => Self::Alarm,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Unknown,
    In,
    Out,
}

impl From<u8> for Direction {
    fn from(value: u8) -> Direction {
        match value {
            1 => Self::In,
            2 => Self::Out,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reason {
    Unknown,
    SwipeOk,
    DeniedPCControl,
    DeniedNotAllowed,
    DeniedIncorrectPIN,
    DeniedAntiPassback,
    DeniedMoreCards,
    DeniedFirstCardRequired,
    DeniedDoorNormallyClosed,
    DeniedDoorInterLock,
    DeniedTimeProfile,
    DeniedInvalidTimezone,
    DeniedInvalid,
    PushButtonOk,
    DoorOpen,
    DoorClosed,
    SupervisorOverride,
    ControllerPowerOn,
    ControllerReset,
    PushButtonDisabled,
    PushButtonLockForced,
    PushButtonOffline,
    PushButtonDoorInterLock,
    Threat,
    OpenTooLong,
    ForcedOpen,
    Fire,
    ForcedClose,
    TheftPrevention,
    Zone24x7,
    EmergencyCall,
    RemoteOpenDoor,
    RemoteOpenDoorUSB,
}

impl From<u8> for Reason {
    fn from(value: u8) -> Reason {
        match value {
            0x01 => Self::SwipeOk,
            0x05 => Self::DeniedPCControl,
            0x06 => Self::DeniedNotAllowed,
            0x07 => Self::DeniedIncorrectPIN,
            0x08 => Self::DeniedAntiPassback,
            0x09 => Self::DeniedMoreCards,
            0x0A => Self::DeniedFirstCardRequired,
            0x0B => Self::DeniedDoorNormallyClosed,
            0x0C => Self::DeniedDoorInterLock,
            0x0D => Self::DeniedTimeProfile,
            0x0F => Self::DeniedInvalidTimezone,
            0x12 => Self::DeniedInvalid,
            0x14 => Self::PushButtonOk,
            0x17 => Self::DoorOpen,
            0x18 => Self::DoorClosed,
            0x19 => Self::SupervisorOverride,
            0x1C => Self::ControllerPowerOn,
            0x1D => Self::ControllerReset,
            0x1E => Self::PushButtonDisabled,
            0x1F => Self::PushButtonLockForced,
            0x20 => Self::PushButtonOffline,
            0x21 => Self::PushButtonDoorInterLock,
            0x22 => Self::Threat,
            0x25 => Self::OpenTooLong,
            0x26 => Self::ForcedOpen,
            0x27 => Self::Fire,
            0x28 => Self::ForcedClose,
            0x29 => Self::TheftPrevention,
            0x2A => Self::Zone24x7,
            0x2B => Self::EmergencyCall,
            0x2C => Self::RemoteOpenDoor,
            0x2D => Self::RemoteOpenDoorUSB,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TaskType {
    DoorControlled,
    DoorNormallyOpen,
    DoorNormallyClosed,
    DisableTimeProfile,
    EnableTimeProfile,
    CardNoPassword,
    CardInPassword,
    CardInOutPassword,
    EnableMoreCards,
    DisableMoreCards,
    TriggerOnce,
    DisablePushButton,
    EnablePushButton,
}

impl From<TaskType> for u8 {
    fn from(task: TaskType) -> u8 {
        match task {
            TaskType::DoorControlled => 0,
            TaskType::DoorNormallyOpen => 1,
            TaskType::DoorNormallyClosed => 2,
            TaskType::DisableTimeProfile => 3,
            TaskType::EnableTimeProfile => 4,
            TaskType::CardNoPassword => 5,
            TaskType::CardInPassword => 6,
            TaskType::CardInOutPassword => 7,
            TaskType::EnableMoreCards => 8,
            TaskType::DisableMoreCards => 9,
            TaskType::TriggerOnce => 10,
            TaskType::DisablePushButton => 11,
            TaskType::EnablePushButton => 12,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Interlock {
    NoInterlock,
    Doors1And2,
    Doors3And4,
    Doors1And2AndDoors3And4,
    Doors1And2And3,
    Doors1And2And3And4,
}

impl From<Interlock> for u8 {
    fn from(interlock: Interlock) -> u8 {
        match interlock {
            Interlock::NoInterlock => 0,
            Interlock::Doors1And2 => 1,
            Interlock::Doors3And4 => 2,
            Interlock::Doors1And2AndDoors3And4 => 3,
            Interlock::Doors1And2And3 => 4,
            Interlock::Doors1And2And3And4 => 8,
        }
    }
}

impl TryFrom<u8> for Interlock {
    type Error = error::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::NoInterlock),
            1 => Ok(Self::Doors1And2),
            2 => Ok(Self::Doors3And4),
            3 => Ok(Self::Doors1And2AndDoors3And4),
            4 => Ok(Self::Doors1And2And3),
            8 => Ok(Self::Doors1And2And3And4),
            _ => Err(ErrorKind::InvalidInterlock.into()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum AntiPassback {
    NoAntiPassback,
    Readers1And2AndReaders3And4,
    Readers1Or3AndReaders2Or4,
    Reader1AndReaders2Or3,
    Reader1AndReaders2Or3Or4,
}

impl From<AntiPassback> for u8 {
    fn from(antipassback: AntiPassback) -> u8 {
        match antipassback {
            AntiPassback::NoAntiPassback => 0,
            AntiPassback::Readers1And2AndReaders3And4 => 1,
            AntiPassback::Readers1Or3AndReaders2Or4 => 2,
            AntiPassback::Reader1AndReaders2Or3 => 3,
            AntiPassback::Reader1AndReaders2Or3Or4 => 4,
        }
    }
}

impl TryFrom<u8> for AntiPassback {
    type Error = error::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::NoAntiPassback),
            1 => Ok(Self::Readers1And2AndReaders3And4),
            2 => Ok(Self::Readers1Or3AndReaders2Or4),
            3 => Ok(Self::Reader1AndReaders2Or3),
            4 => Ok(Self::Reader1AndReaders2Or3Or4),
            _ => Err(ErrorKind::InvalidAntiPassback.into()),
        }
    }
}
