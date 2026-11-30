use super::error;
use super::error::ErrorKind;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DoorMode {
    NormallyOpen,
    NormallyClosed,
    Controlled,
}

impl From<DoorMode> for u8 {
    fn from(mode: DoorMode) -> Self {
        match mode {
            DoorMode::NormallyOpen => 1,
            DoorMode::NormallyClosed => 2,
            DoorMode::Controlled => 3,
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
