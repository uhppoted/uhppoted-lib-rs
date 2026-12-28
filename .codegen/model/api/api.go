package api

import (
	"fmt"
	"net/netip"
	"strings"
	"time"
)

type ControllerList []ControllerRecord

type ControllerRecord struct {
	Controller uint32
	Address    netip.Addr
	Netmask    netip.Addr
	Gateway    netip.Addr
	MACAddr    string
	Version    string
	Date       time.Time
}

type ListenerRecord struct {
	Address  netip.AddrPort
	Interval uint8
}

type ListenerTuple struct {
	Address  netip.AddrPort
	Interval uint8
}

type DoorRecord struct {
	Door  uint8
	Mode  string
	Delay uint8
}

type CardRecord struct {
	Card        uint32
	StartDate   time.Time
	EndDate     time.Time
	Permissions map[uint8]uint8
	PIN         string
	FirstCard   map[uint8]bool
}

type StatusRecord struct {
	SystemDateTime    time.Time
	SystemError       uint8
	SystemSpecialInfo uint8
	Doors             Doors
	Alarms            Alarms
	Event             Event
}

type Doors struct {
	Open     map[uint8]bool
	Button   map[uint8]bool
	Unlocked map[uint8]bool
}

type Alarms struct {
	Flags      uint8
	Fire       bool
	LockForced bool
}

type Event struct {
	Index         uint32
	EventType     uint8
	AccessGranted bool
	Door          uint8
	Direction     uint8
	Card          uint32
	Timestamp     time.Time
	Reason        uint8
}

type EventRecord struct {
	Controller    uint32
	Index         uint32
	Event         uint8
	Timestamp     time.Time
	Door          uint8
	Direction     uint8
	Card          uint32
	AccessGranted bool
	Reason        uint8
}

type TimeProfile struct {
	Profile   uint8
	StartDate time.Time
	EndDate   time.Time
	Weekdays  map[time.Weekday]bool
	Segments  []Segment
	Linked    uint8
}

type Segment struct {
	Start time.Time
	End   time.Time
}

type Task struct {
	Task      uint8
	StartDate time.Time
	EndDate   time.Time
	Weekdays  map[time.Weekday]bool
	StartTime time.Time
	Door      uint8
	MoreCards uint8
}

type FirstCard struct {
	Door         uint8
	StartTime    time.Time
	EndTime      time.Time
	ActiveMode   uint8
	InactiveMode uint8
	Weekdays     map[time.Weekday]bool
}

type Readers map[uint8]bool

type AntiPassback uint8

func (v ControllerList) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "vec![\n")
	for _, e := range v {
		fmt.Fprintf(&b, "        %s {\n", "ControllerRecord")
		fmt.Fprintf(&b, "            controller: %v,\n", e.Controller)
		fmt.Fprintf(&b, "            ip_address: \"%v\".parse().unwrap(),\n", e.Address)
		fmt.Fprintf(&b, "            subnet_mask: \"%v\".parse().unwrap(),\n", e.Netmask)
		fmt.Fprintf(&b, "            gateway: \"%v\".parse().unwrap(),\n", e.Gateway)
		fmt.Fprintf(&b, "            MAC_address: \"%v\".to_string(),\n", e.MACAddr)
		fmt.Fprintf(&b, "            version: \"%v\".to_string(),\n", e.Version)
		fmt.Fprintf(&b, "            date: \"%v\".parse().unwrap(),\n", e.Date.Format("2006-01-02"))
		fmt.Fprintf(&b, "        },\n")
	}

	fmt.Fprintf(&b, "    ]")

	return b.String()
}

func (v ControllerRecord) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "%s {\n", "ControllerRecord")
	fmt.Fprintf(&b, "        controller: %v,\n", v.Controller)
	fmt.Fprintf(&b, "        ip_address: \"%v\".parse().unwrap(),\n", v.Address)
	fmt.Fprintf(&b, "        subnet_mask: \"%v\".parse().unwrap(),\n", v.Netmask)
	fmt.Fprintf(&b, "        gateway: \"%v\".parse().unwrap(),\n", v.Gateway)
	fmt.Fprintf(&b, "        MAC_address: \"%v\".to_string(),\n", v.MACAddr)
	fmt.Fprintf(&b, "        version: \"%v\".to_string(),\n", v.Version)
	fmt.Fprintf(&b, "        date: \"%v\".parse().unwrap(),\n", v.Date.Format("2006-01-02"))
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v ListenerRecord) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "%s {\n", "ListenerRecord")
	fmt.Fprintf(&b, "        address: \"%v\".parse().unwrap(),\n", v.Address)
	fmt.Fprintf(&b, "        interval: %v,\n", v.Interval)
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v ListenerTuple) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, `("%v".parse().unwrap(), %v)`, v.Address, v.Interval)

	return b.String()
}

func (v DoorRecord) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "%s {\n", "DoorRecord")
	fmt.Fprintf(&b, "        door: %v,\n", v.Door)
	fmt.Fprintf(&b, "        mode: %v,\n", v.Mode)
	fmt.Fprintf(&b, "        delay: %v,\n", v.Delay)
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v CardRecord) String() string {
	var b strings.Builder

	startDate := fmt.Sprintf("NaiveDate::parse_from_str(\"%v\", \"%%Y-%%m-%%d\").unwrap()", v.StartDate.Format("2006-01-02"))
	if v.StartDate.IsZero() {
		startDate = "None"
	}

	endDate := fmt.Sprintf("NaiveDate::parse_from_str(\"%v\", \"%%Y-%%m-%%d\").unwrap()", v.EndDate.Format("2006-01-02"))
	if v.EndDate.IsZero() {
		endDate = "None"
	}

	permissions := fmt.Sprintf("HashMap::from([(1, %v), (2, %v), (3, %v), (4, %v)])", v.Permissions[1], v.Permissions[2], v.Permissions[3], v.Permissions[4])
	firstcard := fmt.Sprintf("HashMap::from([(1, %v), (2, %v), (3, %v), (4, %v)])", v.FirstCard[1], v.FirstCard[2], v.FirstCard[3], v.FirstCard[4])

	fmt.Fprintf(&b, "%s {\n", "CardRecord")
	fmt.Fprintf(&b, "        card: %v,\n", v.Card)
	fmt.Fprintf(&b, "        start_date: %v,\n", startDate)
	fmt.Fprintf(&b, "        end_date: %v,\n", endDate)
	fmt.Fprintf(&b, "        permissions: %v,\n", permissions)
	fmt.Fprintf(&b, "        PIN: %v,\n", v.PIN)
	fmt.Fprintf(&b, "        first_card: %v,\n", firstcard)
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v StatusRecord) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "%s {\n", "StatusRecord")
	fmt.Fprintf(&b, "        system_datetime: NaiveDateTime::parse_from_str(\"%v\", \"%%Y-%%m-%%d %%H:%%M:%%S\").unwrap(),\n", v.SystemDateTime.Format("2006-01-02 15:04:05"))
	fmt.Fprintf(&b, "        system_error: %v,\n", v.SystemError)
	fmt.Fprintf(&b, "        system_special_info: %v,\n", v.SystemSpecialInfo)
	fmt.Fprintf(&b, "\n")
	fmt.Fprintf(&b, "        doors: Doors {\n")
	fmt.Fprintf(&b, "            open: HashMap::from([(1, %v), (2, %v), (3, %v), (4, %v)]),\n", v.Doors.Open[1], v.Doors.Open[2], v.Doors.Open[3], v.Doors.Open[4])
	fmt.Fprintf(&b, "            button: HashMap::from([(1, %v), (2, %v), (3, %v), (4, %v)]),\n", v.Doors.Button[1], v.Doors.Button[2], v.Doors.Button[3], v.Doors.Button[4])
	fmt.Fprintf(&b, "            unlocked: HashMap::from([(1, %v), (2, %v), (3, %v), (4, %v)]),\n", v.Doors.Unlocked[1], v.Doors.Unlocked[2], v.Doors.Unlocked[3], v.Doors.Unlocked[4])
	fmt.Fprintf(&b, "        },\n")
	fmt.Fprintf(&b, "\n")
	fmt.Fprintf(&b, "        alarms: Alarms {\n")
	fmt.Fprintf(&b, "            flags: %v,\n", v.Alarms.Flags)
	fmt.Fprintf(&b, "            fire: %v,\n", v.Alarms.Fire)
	fmt.Fprintf(&b, "            lock_forced: %v,\n", v.Alarms.LockForced)
	fmt.Fprintf(&b, "        },\n")
	fmt.Fprintf(&b, "\n")

	if v.Event.Index == 0 {
		fmt.Fprintf(&b, "        event: None,\n")

	} else {
		fmt.Fprintf(&b, "        event: Some(Event {\n")
		fmt.Fprintf(&b, "            index: %v,\n", v.Event.Index)
		fmt.Fprintf(&b, "            event: %v.into(),\n", v.Event.EventType)
		fmt.Fprintf(&b, "            timestamp: Some(NaiveDateTime::parse_from_str(\"%v\", \"%%Y-%%m-%%d %%H:%%M:%%S\").unwrap()),\n", v.Event.Timestamp.Format("2006-01-02 15:04:05"))
		fmt.Fprintf(&b, "            door: %v,\n", v.Event.Door)
		fmt.Fprintf(&b, "            direction: %v.into(),\n", v.Event.Direction)
		fmt.Fprintf(&b, "            card: %v,\n", v.Event.Card)
		fmt.Fprintf(&b, "            access_granted: %v,\n", v.Event.AccessGranted)
		fmt.Fprintf(&b, "            reason: %v.into(),\n", v.Event.Reason)
		fmt.Fprintf(&b, "        }),\n")
	}
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v Event) String() string {
	var b strings.Builder

	timestamp := fmt.Sprintf("Some(NaiveDateTime::parse_from_str(\"%v\", \"%%Y-%%m-%%d %%H:%%M:%%S\").unwrap())", v.Timestamp.Format("2006-01-02 15:04:05"))

	fmt.Fprintf(&b, "%s {\n", "Event")
	fmt.Fprintf(&b, "        index: %v,\n", v.Index)
	fmt.Fprintf(&b, "        event: %v.into(),\n", v.EventType)
	fmt.Fprintf(&b, "        timestamp: %v,\n", timestamp)
	fmt.Fprintf(&b, "        door: %v,\n", v.Door)
	fmt.Fprintf(&b, "        direction: %v.into(),\n", v.Direction)
	fmt.Fprintf(&b, "        card: %v,\n", v.Card)
	fmt.Fprintf(&b, "        access_granted: %v,\n", v.AccessGranted)
	fmt.Fprintf(&b, "        reason: %v.into(),\n", v.Reason)
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v TimeProfile) String() string {
	var b strings.Builder

	start := fmt.Sprintf("Some(NaiveDate::parse_from_str(\"%v\", \"%%Y-%%m-%%d\").unwrap())", v.StartDate.Format("2006-01-02"))
	end := fmt.Sprintf("Some(NaiveDate::parse_from_str(\"%v\", \"%%Y-%%m-%%d\").unwrap())", v.EndDate.Format("2006-01-02"))

	weekdays := []string{
		fmt.Sprintf("(Weekday::Mon,%v)", v.Weekdays[time.Monday]),
		fmt.Sprintf("(Weekday::Tue,%v)", v.Weekdays[time.Tuesday]),
		fmt.Sprintf("(Weekday::Wed,%v)", v.Weekdays[time.Wednesday]),
		fmt.Sprintf("(Weekday::Thu,%v)", v.Weekdays[time.Thursday]),
		fmt.Sprintf("(Weekday::Fri,%v)", v.Weekdays[time.Friday]),
		fmt.Sprintf("(Weekday::Sat,%v)", v.Weekdays[time.Saturday]),
		fmt.Sprintf("(Weekday::Sun,%v)", v.Weekdays[time.Sunday]),
	}

	segments := []string{}

	for _, segment := range v.Segments {
		start := fmt.Sprintf("NaiveTime::from_hms_opt(%v, %v, 0)", segment.Start.Hour(), segment.Start.Minute())
		end := fmt.Sprintf("NaiveTime::from_hms_opt(%v, %v, 0)", segment.End.Hour(), segment.End.Minute())
		segments = append(segments, fmt.Sprintf("Segment::from(%v, %v).unwrap()", start, end))
	}

	linked := "None"
	if v.Linked > 0 {
		linked = fmt.Sprintf("Some(%v)", v.Linked)
	}

	fmt.Fprintf(&b, "%s {\n", "TimeProfile")
	fmt.Fprintf(&b, "        profile: %v,\n", v.Profile)
	fmt.Fprintf(&b, "        start_date: %v,\n", start)
	fmt.Fprintf(&b, "        end_date: %v,\n", end)
	fmt.Fprintf(&b, "        weekdays: %v,\n", fmt.Sprintf("HashMap::from([%v])", strings.Join(weekdays, ", ")))
	fmt.Fprintf(&b, "        segments: %v,\n", fmt.Sprintf("vec![%v]", strings.Join(segments, ", ")))
	fmt.Fprintf(&b, "        linked: %v,\n", linked)
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v Task) String() string {
	var b strings.Builder

	start := fmt.Sprintf("Some(NaiveDate::parse_from_str(\"%v\", \"%%Y-%%m-%%d\").unwrap())", v.StartDate.Format("2006-01-02"))
	end := fmt.Sprintf("Some(NaiveDate::parse_from_str(\"%v\", \"%%Y-%%m-%%d\").unwrap())", v.EndDate.Format("2006-01-02"))
	at := fmt.Sprintf("Some(NaiveTime::parse_from_str(\"%v\", \"%%H:%%M\").unwrap())", v.StartTime.Format("15:04"))

	weekdays := []string{
		fmt.Sprintf("(Weekday::Mon,%v)", v.Weekdays[time.Monday]),
		fmt.Sprintf("(Weekday::Tue,%v)", v.Weekdays[time.Tuesday]),
		fmt.Sprintf("(Weekday::Wed,%v)", v.Weekdays[time.Wednesday]),
		fmt.Sprintf("(Weekday::Thu,%v)", v.Weekdays[time.Thursday]),
		fmt.Sprintf("(Weekday::Fri,%v)", v.Weekdays[time.Friday]),
		fmt.Sprintf("(Weekday::Sat,%v)", v.Weekdays[time.Saturday]),
		fmt.Sprintf("(Weekday::Sun,%v)", v.Weekdays[time.Sunday]),
	}

	moreCards := "None"
	if v.MoreCards > 0 {
		moreCards = fmt.Sprintf("Some(%v)", v.MoreCards)
	}

	task := "???"
	switch v.Task {
	case 0:
		task = "TaskType::DoorControlled"
	case 1:
		task = "TaskType::DoorNormallyOpen"
	case 2:
		task = "TaskType::DoorNormallyClosed"
	case 3:
		task = "TaskType::DisableTimeProfile"
	case 4:
		task = "TaskType::EnableTimeProfile"
	case 5:
		task = "TaskType::CardNoPassword"
	case 6:
		task = "TaskType::CardInPassword"
	case 7:
		task = "TaskType::CardInOutPassword"
	case 8:
		task = "TaskType::EnableMoreCards"
	case 9:
		task = "TaskType::DisableMoreCards"
	case 10:
		task = "TaskType::TriggerOnce"
	case 11:
		task = "TaskType::DisablePushButton"
	case 12:
		task = "TaskType::EnablePushButton"
	}

	fmt.Fprintf(&b, "%s {\n", "Task")
	fmt.Fprintf(&b, "        task: %v,\n", task)
	fmt.Fprintf(&b, "        door: %v,\n", v.Door)
	fmt.Fprintf(&b, "        start_date: %v,\n", start)
	fmt.Fprintf(&b, "        end_date: %v,\n", end)
	fmt.Fprintf(&b, "        weekdays: %v,\n", fmt.Sprintf("HashMap::from([%v])", strings.Join(weekdays, ", ")))
	fmt.Fprintf(&b, "        start_time: %v,\n", at)
	fmt.Fprintf(&b, "        more_cards: %v,\n", moreCards)
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v FirstCard) String() string {
	var b strings.Builder

	start := fmt.Sprintf("Some(NaiveTime::parse_from_str(\"%v\", \"%%H:%%M\").unwrap())", v.StartTime.Format("15:04"))
	end := fmt.Sprintf("Some(NaiveTime::parse_from_str(\"%v\", \"%%H:%%M\").unwrap())", v.EndTime.Format("15:04"))

	active := ""
	switch v.ActiveMode {
	case 0:
		active = "Some(DoorMode::Controlled)"
	case 1:
		active = "Some(DoorMode::NormallyOpen)"
	case 2:
		active = "Some(DoorMode::NormallyClosed)"
	case 3:
		active = "Some(DoorMode::FirstCardOnly)"
	}

	inactive := ""
	switch v.InactiveMode {
	case 0:
		inactive = "Some(DoorMode::Controlled)"
	case 1:
		inactive = "Some(DoorMode::NormallyOpen)"
	case 2:
		inactive = "Some(DoorMode::NormallyClosed)"
	case 3:
		inactive = "Some(DoorMode::FirstCardOnly)"
	}

	weekdays := []string{
		fmt.Sprintf("(Weekday::Mon,%v)", v.Weekdays[time.Monday]),
		fmt.Sprintf("(Weekday::Tue,%v)", v.Weekdays[time.Tuesday]),
		fmt.Sprintf("(Weekday::Wed,%v)", v.Weekdays[time.Wednesday]),
		fmt.Sprintf("(Weekday::Thu,%v)", v.Weekdays[time.Thursday]),
		fmt.Sprintf("(Weekday::Fri,%v)", v.Weekdays[time.Friday]),
		fmt.Sprintf("(Weekday::Sat,%v)", v.Weekdays[time.Saturday]),
		fmt.Sprintf("(Weekday::Sun,%v)", v.Weekdays[time.Sunday]),
	}

	fmt.Fprintf(&b, "%s {\n", "FirstCard")
	fmt.Fprintf(&b, "        door: %v,\n", v.Door)
	fmt.Fprintf(&b, "        start_time: %v,\n", start)
	fmt.Fprintf(&b, "        end_time: %v,\n", end)
	fmt.Fprintf(&b, "        active_mode: %v,\n", active)
	fmt.Fprintf(&b, "        inactive_mode: %v,\n", inactive)
	fmt.Fprintf(&b, "        weekdays: %v,\n", fmt.Sprintf("HashMap::from([%v])", strings.Join(weekdays, ", ")))
	fmt.Fprintf(&b, "    }")

	return b.String()
}

func (v Readers) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "HashMap::from([")
	fmt.Fprintf(&b, "(1, %v),", v[1])
	fmt.Fprintf(&b, " (2, %v),", v[2])
	fmt.Fprintf(&b, " (3, %v),", v[3])
	fmt.Fprintf(&b, " (4, %v),", v[4])
	fmt.Fprintf(&b, "])")

	return b.String()
}

func (v AntiPassback) String() string {
	var b strings.Builder

	fmt.Fprintf(&b, "AntiPassback::try_from(%v).unwrap()", uint8(v))

	return b.String()
}
