use chrono::{Local, NaiveDate, NaiveTime, Weekday};
use regex::Regex;
use std::collections::HashMap;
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
    FindControllers(FindControllersArgs),

    #[command(name = "get-controller")]
    GetController(GetControllerArgs),

    #[command(name = "set-IPv4")]
    SetIPv4(SetIPv4Args),

    #[command(name = "get-time")]
    GetTime(GetTimeArgs),

    #[command(name = "set-time")]
    SetTime(SetTimeArgs),

    #[command(name = "get-listener")]
    GetListener(GetListenerArgs),

    #[command(name = "set-listener")]
    SetListener(SetListenerArgs),

    #[command(name = "get-door")]
    GetDoor(GetDoorArgs),

    #[command(name = "set-door")]
    SetDoor(SetDoorArgs),

    #[command(name = "set-door-passcodes")]
    SetDoorPasscodes(SetDoorPasscodesArgs),

    #[command(name = "open-door")]
    OpenDoor(OpenDoorArgs),

    #[command(name = "get-status")]
    GetStatus(GetStatusArgs),

    #[command(name = "get-cards")]
    GetCards(GetCardsArgs),

    #[command(name = "get-card")]
    GetCard(GetCardArgs),

    #[command(name = "get-card-at-index")]
    GetCardAtIndex(GetCardAtIndexArgs),

    #[command(name = "put-card")]
    PutCard(PutCardArgs),

    #[command(name = "delete-card")]
    DeleteCard(DeleteCardArgs),

    #[command(name = "delete-all-cards")]
    DeleteAllCards(DeleteAllCardsArgs),

    #[command(name = "get-event")]
    GetEvent(GetEventArgs),

    #[command(name = "get-event-index")]
    GetEventIndex(GetEventIndexArgs),

    #[command(name = "set-event-index")]
    SetEventIndex(SetEventIndexArgs),

    #[command(name = "record-special-events")]
    RecordSpecialEvents(RecordSpecialEventsArgs),

    #[command(name = "get-time-profile")]
    GetTimeProfile(GetTimeProfileArgs),

    #[command(name = "set-time-profile")]
    SetTimeProfile(SetTimeProfileArgs),

    #[command(name = "clear-time-profiles")]
    ClearTimeProfiles(ClearTimeProfilesArgs),

    #[command(name = "add-task")]
    AddTask(AddTaskArgs),

    #[command(name = "refresh-tasklist")]
    RefreshTaskList(RefreshTaskListArgs),

    #[command(name = "clear-tasklist")]
    ClearTaskList(ClearTaskListArgs),

    #[command(name = "set-pc-control")]
    SetPCControl(SetPCControlArgs),

    #[command(name = "set-interlock")]
    SetInterlock(SetInterlockArgs),

    #[command(name = "activate-keypads")]
    ActivateKeypads(ActivateKeypadsArgs),

    #[command(name = "get-antipassback")]
    GetAntiPassback(GetAntiPassbackArgs),

    #[command(name = "set-antipassback")]
    SetAntiPassback(SetAntiPassbackArgs),

    #[command(name = "set-firstcard")]
    SetFirstCard(SetFirstCardArgs),

    #[command(name = "restore-default-parameters")]
    RestoreDefaultParameters(RestoreDefaultParametersArgs),

    #[command(name = "listen")]
    Listen(ListenArgs),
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
pub struct FindControllersArgs {}

#[derive(clap::Args, Debug)]
pub struct GetControllerArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetIPv4Args {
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
pub struct GetTimeArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetTimeArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetListenerArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetListenerArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub address: SocketAddrV4,

    #[arg(long)]
    pub interval: Option<u8>,
}

#[derive(clap::Args, Debug)]
pub struct GetDoorArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,
}

#[derive(clap::Args, Debug)]
pub struct SetDoorArgs {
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
pub struct SetDoorPasscodesArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,

    #[arg(long)]
    pub passcodes: String,
}

#[derive(clap::Args, Debug)]
pub struct OpenDoorArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub door: u8,
}

#[derive(clap::Args, Debug)]
pub struct GetStatusArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetCardsArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetCardArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub card: u32,
}

#[derive(clap::Args, Debug)]
pub struct GetCardAtIndexArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub index: u32,
}

#[derive(clap::Args, Debug)]
pub struct PutCardArgs {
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
pub struct DeleteCardArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub card: u32,
}

#[derive(clap::Args, Debug)]
pub struct DeleteAllCardsArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct GetEventArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub index: u32,
}

#[derive(clap::Args, Debug)]
pub struct GetEventIndexArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetEventIndexArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub index: u32,
}

#[derive(clap::Args, Debug)]
pub struct RecordSpecialEventsArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub enable: bool,
}

#[derive(clap::Args, Debug)]
pub struct GetTimeProfileArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub profile: u8,
}

#[derive(clap::Args, Debug)]
pub struct SetTimeProfileArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub profile: String,
}

#[derive(clap::Args, Debug)]
pub struct ClearTimeProfilesArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct AddTaskArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long)]
    pub task: String,
}

#[derive(clap::Args, Debug)]
pub struct RefreshTaskListArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct ClearTaskListArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetPCControlArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long, action = clap::ArgAction::Set)]
    pub enable: bool,
}

#[derive(clap::Args, Debug)]
pub struct SetInterlockArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long, action = clap::ArgAction::Set)]
    pub interlock: String,
}

#[derive(clap::Args, Debug)]
pub struct ActivateKeypadsArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long, action = clap::ArgAction::Set)]
    pub keypads: String,
}

#[derive(clap::Args, Debug)]
pub struct GetAntiPassbackArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct SetAntiPassbackArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long, action = clap::ArgAction::Set)]
    pub antipassback: String,
}

#[derive(clap::Args, Debug)]
pub struct SetFirstCardArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,

    #[arg(long, action = clap::ArgAction::Set)]
    pub door: u8,

    #[arg(long, action = clap::ArgAction::Set)]
    pub firstcard: String,
}

#[derive(clap::Args, Debug)]
pub struct RestoreDefaultParametersArgs {
    #[command(flatten)]
    pub controller: ControllerArgs,
}

#[derive(clap::Args, Debug)]
pub struct ListenArgs {}

impl Commands {
    pub fn name(&self) -> &'static str {
        match self {
            Commands::FindControllers { .. } => "find-controllers",
            Commands::GetController { .. } => "get-controller",
            Commands::SetIPv4 { .. } => "set-IPv4",
            Commands::GetTime { .. } => "get-time",
            Commands::SetTime { .. } => "set-time",
            Commands::GetListener { .. } => "get-listener",
            Commands::SetListener { .. } => "set-listener",
            Commands::GetDoor { .. } => "get-door",
            Commands::SetDoor { .. } => "set-door",
            Commands::SetDoorPasscodes { .. } => "set-door-passcodes",
            Commands::OpenDoor { .. } => "open-door",
            Commands::GetStatus { .. } => "get-status",
            Commands::GetCards { .. } => "get-cards",
            Commands::GetCard { .. } => "get-card",
            Commands::GetCardAtIndex { .. } => "get-card-at-index",
            Commands::PutCard { .. } => "put-card",
            Commands::DeleteCard { .. } => "delete-card",
            Commands::DeleteAllCards { .. } => "delete-all-cards",
            Commands::GetEvent { .. } => "get-event",
            Commands::GetEventIndex { .. } => "get-event-index",
            Commands::SetEventIndex { .. } => "set-event-index",
            Commands::RecordSpecialEvents { .. } => "record-special-events",
            Commands::GetTimeProfile { .. } => "get-time-profile",
            Commands::SetTimeProfile { .. } => "set-time-profile",
            Commands::ClearTimeProfiles { .. } => "clear-time-profiles",
            Commands::AddTask { .. } => "add-task",
            Commands::RefreshTaskList { .. } => "refresh-tasklist",
            Commands::ClearTaskList { .. } => "clear-tasklist",
            Commands::SetPCControl { .. } => "set-pc-control",
            Commands::SetInterlock { .. } => "set-interlock",
            Commands::ActivateKeypads { .. } => "activate-keypads",
            Commands::GetAntiPassback { .. } => "get-antipassback",
            Commands::SetAntiPassback { .. } => "set-antipassback",
            Commands::SetFirstCard { .. } => "set-firstcard",
            Commands::RestoreDefaultParameters { .. } => "restore-default-parameters",
            Commands::Listen { .. } => "listen",
        }
    }

    pub fn handle(&self, cfg: uhppoted::Config) {
        match self {
            Commands::FindControllers(cmd) => cmd.handle(cfg),
            Commands::GetController(cmd) => cmd.handle(cfg),
            Commands::SetIPv4(cmd) => cmd.handle(cfg),
            Commands::GetTime(cmd) => cmd.handle(cfg),
            Commands::SetTime(cmd) => cmd.handle(cfg),
            Commands::GetListener(cmd) => cmd.handle(cfg),
            Commands::SetListener(cmd) => cmd.handle(cfg),
            Commands::GetDoor(cmd) => cmd.handle(cfg),
            Commands::SetDoor(cmd) => cmd.handle(cfg),
            Commands::SetDoorPasscodes(cmd) => cmd.handle(cfg),
            Commands::OpenDoor(cmd) => cmd.handle(cfg),
            Commands::GetStatus(cmd) => cmd.handle(cfg),
            Commands::GetCards(cmd) => cmd.handle(cfg),
            Commands::GetCard(cmd) => cmd.handle(cfg),
            Commands::GetCardAtIndex(cmd) => cmd.handle(cfg),
            Commands::PutCard(cmd) => cmd.handle(cfg),
            Commands::DeleteCard(cmd) => cmd.handle(cfg),
            Commands::DeleteAllCards(cmd) => cmd.handle(cfg),
            Commands::GetEvent(cmd) => cmd.handle(cfg),
            Commands::GetEventIndex(cmd) => cmd.handle(cfg),
            Commands::SetEventIndex(cmd) => cmd.handle(cfg),
            Commands::RecordSpecialEvents(cmd) => cmd.handle(cfg),
            Commands::GetTimeProfile(cmd) => cmd.handle(cfg),
            Commands::SetTimeProfile(cmd) => cmd.handle(cfg),
            Commands::ClearTimeProfiles(cmd) => cmd.handle(cfg),
            Commands::AddTask(cmd) => cmd.handle(cfg),
            Commands::RefreshTaskList(cmd) => cmd.handle(cfg),
            Commands::ClearTaskList(cmd) => cmd.handle(cfg),
            Commands::SetPCControl(cmd) => cmd.handle(cfg),
            Commands::SetInterlock(cmd) => cmd.handle(cfg),
            Commands::ActivateKeypads(cmd) => cmd.handle(cfg),
            Commands::GetAntiPassback(cmd) => cmd.handle(cfg),
            Commands::SetAntiPassback(cmd) => cmd.handle(cfg),
            Commands::SetFirstCard(cmd) => cmd.handle(cfg),
            Commands::RestoreDefaultParameters(cmd) => cmd.handle(cfg),
            Commands::Listen(cmd) => cmd.handle(cfg),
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
            "clear-time-profiles",
            "add-task",
            "refresh-tasklist",
            "clear-tasklist",
            "set-pc-control",
            "set-interlock",
            "activate-keypads",
            "get-antipassback",
            "set-antipassback",
            "set-firstcard",
            "restore-default-parameters",
            "listen",
        ]
    }
}

impl FindControllersArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::find_controllers(cfg);
    }
}

impl GetControllerArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_controller(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetIPv4Args {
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

impl GetTimeArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_time(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetTimeArgs {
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

impl GetListenerArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_listener(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetListenerArgs {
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

impl GetDoorArgs {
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

impl SetDoorArgs {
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

impl SetDoorPasscodesArgs {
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

impl OpenDoorArgs {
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

impl GetStatusArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_status(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl GetCardsArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_cards(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl GetCardArgs {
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

impl GetCardAtIndexArgs {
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

impl PutCardArgs {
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

impl DeleteCardArgs {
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

impl DeleteAllCardsArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::delete_all_cards(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl GetEventArgs {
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

impl GetEventIndexArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_event_index(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetEventIndexArgs {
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

impl RecordSpecialEventsArgs {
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

impl GetTimeProfileArgs {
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

impl SetTimeProfileArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let re = Regex::new(r"^(\d+)::(.*?),(.*?),\[(.*?)\],\[(.*?)\](?:,(\d*))?$").unwrap();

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

impl ClearTimeProfilesArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::clear_time_profiles(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl AddTaskArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let re = Regex::new(r"^(.*?),(.*?),(.*?),\[(.*?)\],(.*?),(\d+)(?:,(\d+))?$").unwrap();
        let _task = self.task.to_lowercase();
        let fields = re.captures(&_task).unwrap();

        let task: String = fields[1].parse().unwrap();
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

        let start_time = NaiveTime::parse_from_str(&fields[5], "%H:%M").unwrap();
        let door = fields[6].parse::<u8>().unwrap();
        let more_cards = fields[7].parse::<u8>().ok();

        let task_id: uhppoted::TaskType = match task.as_str() {
            "control door" => uhppoted::TaskType::DoorControlled,
            "unlock door" => uhppoted::TaskType::DoorNormallyOpen,
            "lock door" => uhppoted::TaskType::DoorNormallyClosed,
            "disable time profiles" => uhppoted::TaskType::DisableTimeProfile,
            "enable time profiles" => uhppoted::TaskType::EnableTimeProfile,
            "enable card (no PIN)" => uhppoted::TaskType::CardNoPassword,
            "enable card IN PIN" => uhppoted::TaskType::CardInPassword,
            "enable card PIN" => uhppoted::TaskType::CardInOutPassword,
            "enable more cards" => uhppoted::TaskType::EnableMoreCards,
            "disable more cards" => uhppoted::TaskType::DisableMoreCards,
            "trigger once" => uhppoted::TaskType::TriggerOnce,
            "disable pushbutton" => uhppoted::TaskType::DisablePushButton,
            "enable pushbutton" => uhppoted::TaskType::EnablePushButton,
            _ => {
                println!();
                println!("   *** ERROR: unknown task '{}'", task);
                println!();
                return;
            }
        };

        let mut task = uhppoted::Task::new(task_id, door)
            .with_start_date(start_date)
            .with_end_date(end_date)
            .with_weekdays(weekdays)
            .with_start_time(start_time);

        if let Some(v) = more_cards {
            task = task.with_more_cards(v);
        }

        commands::add_task(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            task,
        );
    }
}

impl RefreshTaskListArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::refresh_tasklist(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl ClearTaskListArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::clear_tasklist(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetPCControlArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::set_pc_control(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.enable,
        );
    }
}

impl SetInterlockArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let interlock = match self.interlock.as_str() {
            "none" => uhppoted::Interlock::NoInterlock,
            "1&2" => uhppoted::Interlock::Doors1And2,
            "3&4" => uhppoted::Interlock::Doors3And4,
            "1&2,3&4" => uhppoted::Interlock::Doors1And2AndDoors3And4,
            "1&2&3" => uhppoted::Interlock::Doors1And2And3,
            "1&2&3&4" => uhppoted::Interlock::Doors1And2And3And4,
            _ => {
                println!();
                println!("   *** ERROR: unknown interlock '{}'", self.interlock);
                println!();
                return;
            }
        };

        commands::set_interlock(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            interlock,
        );
    }
}

impl ActivateKeypadsArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let mut readers: HashMap<u8, bool> = HashMap::new();

        let re = Regex::new(r"\s*(1|2|3|4)\s*").unwrap();

        for token in self.keypads.split(',') {
            if let Some(matches) = re.captures(token) {
                readers.insert(matches[1].parse::<u8>().unwrap(), true);
            };
        }

        commands::activate_keypads(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            readers,
        );
    }
}

impl GetAntiPassbackArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::get_antipassback(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl SetAntiPassbackArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let antipassback = match self.antipassback.as_str() {
            "disabled" => uhppoted::AntiPassback::NoAntiPassback,
            "1:2;3:4," => uhppoted::AntiPassback::Readers1And2AndReaders3And4,
            "(1,3):(2,4)" => uhppoted::AntiPassback::Readers1Or3AndReaders2Or4,
            "1:(2,3)" => uhppoted::AntiPassback::Reader1AndReaders2Or3,
            "1:(2,3,4)" => uhppoted::AntiPassback::Reader1AndReaders2Or3Or4,
            _ => {
                println!();
                println!("   *** ERROR: unknown anti-passback mode'{}'", self.antipassback);
                println!();
                return;
            }
        };

        commands::set_antipassback(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            antipassback,
        );
    }
}

impl SetFirstCardArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        let re = Regex::new(r"^(.*?),(.*?),(.*?),(.*?),\[(.*?)\]$").unwrap();
        let _firstcard = self.firstcard.to_lowercase();
        let fields = re.captures(&_firstcard).unwrap();

        let start_time = NaiveTime::parse_from_str(&fields[1], "%H:%M").unwrap();
        let end_time = NaiveTime::parse_from_str(&fields[2], "%H:%M").unwrap();

        let active_mode: uhppoted::DoorMode = match &fields[3] {
            "controlled" => uhppoted::DoorMode::Controlled,
            "normally open" => uhppoted::DoorMode::NormallyOpen,
            "normally closed" => uhppoted::DoorMode::NormallyClosed,
            _ => {
                println!();
                println!("   *** ERROR: unknown door start mode '{}'", &fields[3]);
                println!();
                return;
            }
        };

        let inactive_mode: uhppoted::DoorMode = match &fields[4] {
            "controlled" => uhppoted::DoorMode::Controlled,
            "normally open" => uhppoted::DoorMode::NormallyOpen,
            "normally closed" => uhppoted::DoorMode::NormallyClosed,
            "firstcard only" => uhppoted::DoorMode::FirstCardOnly,
            _ => {
                println!();
                println!("   *** ERROR: unknown door end mode '{}'", &fields[4]);
                println!();
                return;
            }
        };

        let weekdays: Vec<Weekday> = fields[5]
            .contains("mon")
            .then_some(Weekday::Mon)
            .into_iter()
            .chain(fields[5].contains("tue").then_some(Weekday::Tue))
            .chain(fields[5].contains("wed").then_some(Weekday::Wed))
            .chain(fields[5].contains("thu").then_some(Weekday::Thu))
            .chain(fields[5].contains("fri").then_some(Weekday::Fri))
            .chain(fields[5].contains("sat").then_some(Weekday::Sat))
            .chain(fields[5].contains("sun").then_some(Weekday::Sun))
            .collect();

        let firstcard = uhppoted::FirstCard::new()
            .with_start_time(start_time)
            .with_end_time(end_time)
            .with_active_mode(active_mode)
            .with_inactive_mode(inactive_mode)
            .with_weekdays(weekdays);

        commands::set_firstcard(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
            self.door,
            firstcard,
        );
    }
}

impl RestoreDefaultParametersArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::restore_default_parameters(
            cfg,
            self.controller.controller,
            self.controller.dest,
            self.controller.transport(),
        );
    }
}

impl ListenArgs {
    pub fn handle(&self, cfg: uhppoted::Config) {
        commands::listen(cfg);
    }
}
