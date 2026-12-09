use chrono::{Local, NaiveDate, NaiveTime, Weekday};
use regex::Regex;
use std::net::{Ipv4Addr, SocketAddrV4};

use clap::{Parser, Subcommand};
use uhppoted::Transport;

use crate::commands;

#[derive(Parser, Debug)]
#[command(name = "cli")]
#[command(author, version, about = "uhppoted-lib-rs CLI v0.0.0", long_about = None)]
pub struct Args {
    #[arg(long, global = true)]
    pub debug: bool,

    #[arg(long, global = true)]
    pub bind: Option<String>,

    #[arg(long, global = true)]
    pub broadcast: Option<String>,

    #[arg(long, global = true)]
    pub listen: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(name = "find-controllers")]
    FindControllersCmd(FindController),

    #[command(name = "get-controller")]
    GetControllerCmd(GetController),

    #[command(name = "set-IPv4")]
    SetIPv4Cmd(SetIPv4),

    #[command(name = "get-time")]
    GetTimeCmd(GetTime),

    #[command(name = "set-time")]
    SetTimeCmd(SetTime),

    #[command(name = "get-listener")]
    GetListenerCmd(GetListener),

    #[command(name = "set-listener")]
    SetListenerCmd(SetListener),

    #[command(name = "get-door")]
    GetDoorCmd(GetDoor),

    #[command(name = "set-door")]
    SetDoorCmd(SetDoor),

    #[command(name = "set-door-passcodes")]
    SetDoorPasscodesCmd(SetDoorPasscodes),

    #[command(name = "open-door")]
    OpenDoorCmd(OpenDoor),

    #[command(name = "get-status")]
    GetStatusCmd(GetStatus),

    #[command(name = "get-cards")]
    GetCardsCmd(GetCards),

    #[command(name = "get-card")]
    GetCardCmd(GetCard),

    #[command(name = "get-card-at-index")]
    GetCardAtIndexCmd(GetCardAtIndex),

    #[command(name = "put-card")]
    PutCardCmd(PutCard),

    #[command(name = "delete-card")]
    DeleteCardCmd(DeleteCard),

    #[command(name = "delete-all-cards")]
    DeleteAllCardsCmd(DeleteAllCards),

    #[command(name = "get-event")]
    GetEventCmd(GetEvent),

    #[command(name = "get-event-index")]
    GetEventIndexCmd(GetEventIndex),

    #[command(name = "set-event-index")]
    SetEventIndexCmd(SetEventIndex),

    #[command(name = "record-special-events")]
    RecordSpecialEventsCmd(RecordSpecialEvents),

    #[command(name = "get-time-profile")]
    GetTimeProfileCmd(GetTimeProfile),

    #[command(name = "set-time-profile")]
    SetTimeProfileCmd(SetTimeProfile),
}

#[derive(clap::Args, Debug)]
pub struct ControllerArgs {
    #[arg(long)]
    pub controller: u32,

    #[arg(long)]
    pub dest: Option<SocketAddrV4>,

    #[arg(long, group = "transport")]
    pub tcp: bool,

    #[arg(long, group = "transport")]
    pub udp: bool,
}

impl ControllerArgs {
    pub fn transport(&self) -> Option<Transport> {
        if self.tcp {
            Some(Transport::Tcp)
        } else if self.udp {
            Some(Transport::Udp)
        } else {
            None
        }
    }
}

#[derive(clap::Args, Debug)]
pub struct FindController {}

#[derive(clap::Args, Debug)]
pub struct GetController {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetIPv4 {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub address: Ipv4Addr,

    #[arg(long)]
    pub netmask: Ipv4Addr,

    #[arg(long)]
    pub gateway: Ipv4Addr,
}

#[derive(clap::Args, Debug)]
pub struct GetTime {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetTime {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetListener {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetListener {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub address: SocketAddrV4,

    #[arg(long)]
    pub interval: Option<u8>,
}

#[derive(clap::Args, Debug)]
pub struct GetDoor {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,
}

#[derive(clap::Args, Debug)]
pub struct SetDoor {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,

    #[arg(long)]
    pub mode: DoorModeArg,

    #[arg(long)]
    pub delay: u8,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum DoorModeArg {
    #[value(name = "normally-open")]
    NormallyOpen,
    #[value(name = "normally-closed")]
    NormallyClosed,
    #[value(name = "controlled")]
    Controlled,
}

impl From<DoorModeArg> for uhppoted::DoorMode {
    fn from(arg: DoorModeArg) -> Self {
        match arg {
            DoorModeArg::NormallyOpen => Self::NormallyOpen,
            DoorModeArg::NormallyClosed => Self::NormallyClosed,
            DoorModeArg::Controlled => Self::Controlled,
        }
    }
}

#[derive(clap::Args, Debug)]
pub struct SetDoorPasscodes {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,

    #[arg(long)]
    pub passcodes: String,
}

#[derive(clap::Args, Debug)]
pub struct OpenDoor {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,
}

#[derive(clap::Args, Debug)]
pub struct GetStatus {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetCards {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetCard {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub card: u32,
}

#[derive(clap::Args, Debug)]
pub struct GetCardAtIndex {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub index: u32,
}

#[derive(clap::Args, Debug)]
pub struct PutCard {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub card: u32,

    #[arg(long)]
    pub start_date: NaiveDate,

    #[arg(long)]
    pub end_date: NaiveDate,

    #[arg(long)]
    pub doors: String,

    #[arg(long)]
    pub pin: Option<u32>,

    #[arg(long)]
    pub firstcard: Option<String>,
}

#[derive(clap::Args, Debug)]
pub struct DeleteCard {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub card: u32,
}

#[derive(clap::Args, Debug)]
pub struct DeleteAllCards {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetEvent {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub index: u32,
}

#[derive(clap::Args, Debug)]
pub struct GetEventIndex {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetEventIndex {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub index: u32,
}

#[derive(clap::Args, Debug)]
pub struct RecordSpecialEvents {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub enable: bool,
}

#[derive(clap::Args, Debug)]
pub struct GetTimeProfile {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub profile: u8,
}

#[derive(clap::Args, Debug)]
pub struct SetTimeProfile {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub profile: String,
}

impl Commands {
    pub fn name(&self) -> &'static str {
        match self {
            Commands::FindControllersCmd { .. } => "find-controllers",
            Commands::GetControllerCmd { .. } => "get-controller",
            Commands::SetIPv4Cmd { .. } => "set-IPv4",
            Commands::GetTimeCmd { .. } => "get-time",
            Commands::SetTimeCmd { .. } => "set-time",
            Commands::GetListenerCmd { .. } => "get-listener",
            Commands::SetListenerCmd { .. } => "set-listener",
            Commands::GetDoorCmd { .. } => "get-door",
            Commands::SetDoorCmd { .. } => "set-door",
            Commands::SetDoorPasscodesCmd { .. } => "set-door-passcodes",
            Commands::OpenDoorCmd { .. } => "open-door",
            Commands::GetStatusCmd { .. } => "get-status",
            Commands::GetCardsCmd { .. } => "get-cards",
            Commands::GetCardCmd { .. } => "get-card",
            Commands::GetCardAtIndexCmd { .. } => "get-card-at-index",
            Commands::PutCardCmd { .. } => "put-card",
            Commands::DeleteCardCmd { .. } => "delete-card",
            Commands::DeleteAllCardsCmd { .. } => "delete-all-cards",
            Commands::GetEventCmd { .. } => "get-event",
            Commands::GetEventIndexCmd { .. } => "get-event-index",
            Commands::SetEventIndexCmd { .. } => "set-event-index",
            Commands::RecordSpecialEventsCmd { .. } => "record-special-events",
            Commands::GetTimeProfileCmd { .. } => "get-time-profile",
            Commands::SetTimeProfileCmd { .. } => "set-time-profile",
        }
    }

    pub fn handle(&self, cfg: uhppoted::Config) {
        match self {
            Commands::FindControllersCmd(cmd) => cmd.handle(cfg),
            Commands::GetControllerCmd(cmd) => cmd.handle(cfg),
            Commands::SetIPv4Cmd(cmd) => cmd.handle(cfg),
            Commands::GetTimeCmd(cmd) => cmd.handle(cfg),
            Commands::SetTimeCmd(cmd) => cmd.handle(cfg),
            Commands::GetListenerCmd(cmd) => cmd.handle(cfg),
            Commands::SetListenerCmd(cmd) => cmd.handle(cfg),
            Commands::GetDoorCmd(cmd) => cmd.handle(cfg),
            Commands::SetDoorCmd(cmd) => cmd.handle(cfg),
            Commands::SetDoorPasscodesCmd(cmd) => cmd.handle(cfg),
            Commands::OpenDoorCmd(cmd) => cmd.handle(cfg),
            Commands::GetStatusCmd(cmd) => cmd.handle(cfg),
            Commands::GetCardsCmd(cmd) => cmd.handle(cfg),
            Commands::GetCardCmd(cmd) => cmd.handle(cfg),
            Commands::GetCardAtIndexCmd(cmd) => cmd.handle(cfg),
            Commands::PutCardCmd(cmd) => cmd.handle(cfg),
            Commands::DeleteCardCmd(cmd) => cmd.handle(cfg),
            Commands::DeleteAllCardsCmd(cmd) => cmd.handle(cfg),
            Commands::GetEventCmd(cmd) => cmd.handle(cfg),
            Commands::GetEventIndexCmd(cmd) => cmd.handle(cfg),
            Commands::SetEventIndexCmd(cmd) => cmd.handle(cfg),
            Commands::RecordSpecialEventsCmd(cmd) => cmd.handle(cfg),
            Commands::GetTimeProfileCmd(cmd) => cmd.handle(cfg),
            Commands::SetTimeProfileCmd(cmd) => cmd.handle(cfg),
        }
    }

    pub fn list() -> Vec<&'static str> {
        vec![
            "find-controllers",
            "get-controller",
            "set-IPv4",
            "get-time",
            "get-listener",
            "set-listener",
            "get-door",
            "set-door",
            "set-door-passcodes",
            "open-door",
            "get-status",
            "get-cards",
            "get-card",
            "get-card-at-index",
            "put-card",
            "delete-card",
            "delete-all-cardscards",
            "get-event",
            "get-event-index",
            "set-event-index",
            "record-special-events",
            "get-time-profile",
            "set-time-profile",
        ]
    }
}

impl FindController {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::find_controllers(cfg);
    }
}

impl GetController {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_controller(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetIPv4 {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::set_IPv4(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.address,
            self.netmask,
            self.gateway,
        );
    }
}

impl GetTime {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_time(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetTime {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let datetime = Local::now().naive_local();

        commands::set_time(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            datetime,
        );
    }
}

impl GetListener {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_listener(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetListener {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::set_listener(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.address,
            self.interval,
        );
    }
}

impl GetDoor {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_door(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.door,
        );
    }
}

impl SetDoor {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::set_door(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.door,
            self.mode.into(),
            self.delay,
        );
    }
}

impl SetDoorPasscodes {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::set_door_passcodes(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.door,
            &self.passcodes,
        );
    }
}

impl OpenDoor {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::open_door(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.door,
        );
    }
}

impl GetStatus {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_status(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl GetCards {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_cards(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl GetCard {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_card(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.card,
        );
    }
}

impl GetCardAtIndex {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_card_at_index(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.index,
        );
    }
}

impl PutCard {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::put_card(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.card,
            self.start_date,
            self.end_date,
            self.doors.as_str(),
            self.pin,
            self.firstcard.clone(),
        );
    }
}

impl DeleteCard {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::delete_card(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.card,
        );
    }
}

impl DeleteAllCards {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::delete_all_cards(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl GetEvent {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_event(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.index,
        );
    }
}

impl GetEventIndex {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_event_index(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetEventIndex {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::set_event_index(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.index,
        );
    }
}

impl RecordSpecialEvents {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::record_special_events(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.enable,
        );
    }
}

impl GetTimeProfile {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_time_profile(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.profile,
        );
    }
}

impl SetTimeProfile {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let re = Regex::new(
            r"^\s*(\d+)\s*::\s*([^,]*)\s*,\s*([^,]*)\s*,\s*\[([^\]]*)\]\s*,\s*\[([^\]]*)\]\s*(?:,\s*(\d*))?\s*$",
        )
        .unwrap();

        let _profile = self.profile.to_lowercase();
        let fields = re.captures(&_profile).unwrap();

        let profile_id: u8 = fields[1].parse().unwrap();

        let start_date = NaiveDate::parse_from_str(&fields[2], "%Y-%m-%d").unwrap();
        let end_date = NaiveDate::parse_from_str(&fields[3], "%Y-%m-%d").unwrap();

        let weekdays: Vec<Weekday> = fields[4]
            .contains("mon")
            .then_some(Weekday::Mon)
            .into_iter()
            .chain(fields[4].contains("tue").then_some(Weekday::Tue))
            .chain(fields[4].contains("wed").then_some(Weekday::Wed))
            .chain(fields[4].contains("thu").then_some(Weekday::Thu))
            .chain(fields[4].contains("fri").then_some(Weekday::Fri))
            .chain(fields[4].contains("sat").then_some(Weekday::Sat))
            .chain(fields[4].contains("sun").then_some(Weekday::Sun))
            .collect();

        let segments: Vec<uhppoted::Segment> = fields[5]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|token| {
                let (start, end) = token.split_once('-').unwrap();
                uhppoted::Segment {
                    start: NaiveTime::parse_from_str(start, "%H:%M").unwrap(),
                    end: NaiveTime::parse_from_str(end, "%H:%M").unwrap(),
                }
            })
            .collect();

        let mut profile = uhppoted::TimeProfile::new(profile_id)
            .with_start_date(start_date)
            .with_end_date(end_date)
            .with_weekdays(weekdays)
            .with_segments(segments);

        if let Ok(linked) = fields[6].parse::<u8>() {
            profile = profile.with_linked(linked);
        }

        commands::set_time_profile(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            profile,
        );
    }
}
