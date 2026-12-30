package integration_tests

import (
	_ "embed"
	"fmt"
	"log"
	"net/netip"
	"os"
	"slices"
	"strings"
	"text/template"
	"time"

	lib "codeberg.org/uhppoted/uhppoted-codegen/model/types"

	"codegen/codegen"
	"codegen/model"
	"codegen/model/api"
)

//go:embed templates/messages.rs
var messages string

//go:embed templates/broadcast_tests.rs
var broadcast_tests string

//go:embed templates/udp_tests.rs
var udp_tests string

//go:embed templates/tcp_tests.rs
var tcp_tests string

type test struct {
	Name        string
	Function    string
	Args        []arg
	Request     []string
	Replies     [][]string
	Expected    any
	Annotations []string
}

type arg struct {
	Name  string
	Type  string
	Value any
}

type response struct {
	Type   string
	Values []value
}

type value struct {
	Name  string
	Type  string
	Value any
}

type excludes struct {
	functions []lib.Function
	tests     []string
}

func IntegrationTests() {
	log.Println("generating integration tests")

	if err := os.MkdirAll(".generated/integration-tests", 0750); err != nil {
		log.Fatal(err)
	}

	// ... stub messages
	{
		exclude := excludes{
			functions: []lib.Function{},
			tests:     []string{},
		}

		tests := transmogrify(model.API, exclude)
		file := ".generated/integration-tests/messages.rs"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			stubMessages(f, tests)

			log.Printf("generated %s", file)
		}
	}

	// ... UDP broadcast tests
	{
		exclude := excludes{
			functions: []lib.Function{},
			tests: []string{
				"get-card-not-found",
				"get-card-at-index-not-found",
				"get-card-at-index-deleted",
				"get-event-not-found",
				"get-event-overwritten",
				"get-time-profile-not-found",
			},
		}

		tests := transmogrify(model.API, exclude)
		file := ".generated/integration-tests/broadcast_tests.rs"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			udpBroadcastTests(f, tests)

			log.Printf("generated %s", file)
		}
	}

	// ... connected UDP tests
	{
		exclude := excludes{
			functions: []lib.Function{model.FindControllers},
			tests: []string{
				"get-card-not-found",
				"get-card-at-index-not-found",
				"get-card-at-index-deleted",
				"get-event-not-found",
				"get-event-overwritten",
				"get-time-profile-not-found",
			},
		}

		tests := transmogrify(model.API, exclude)
		file := ".generated/integration-tests/udp_tests.rs"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			udpConnectedTests(f, tests)

			log.Printf("generated %s", file)
		}
	}

	// ... TCP tests
	{
		exclude := excludes{
			functions: []lib.Function{model.FindControllers},
			tests: []string{
				"get-card-not-found",
				"get-card-at-index-not-found",
				"get-card-at-index-deleted",
				"get-event-not-found",
				"get-event-overwritten",
				"get-time-profile-not-found",
			},
		}

		tests := transmogrify(model.API, exclude)
		file := ".generated/integration-tests/tcp_tests.rs"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			tcpTests(f, tests)

			log.Printf("generated %s", file)
		}
	}
}

func stubMessages(f *os.File, tests []test) {
	var data = struct {
		Tests []test
	}{
		Tests: tests,
	}

	tmpl := template.Must(template.New("messages").Funcs(codegen.Functions).Parse(messages))
	if err := tmpl.Execute(f, data); err != nil {
		log.Fatalf("%v", err)
	}
}

func udpBroadcastTests(f *os.File, tests []test) {
	var data = struct {
		Tests []test
	}{
		Tests: tests,
	}

	tmpl := template.Must(template.New("broadcast-tests").Funcs(codegen.Functions).Parse(broadcast_tests))
	if err := tmpl.Execute(f, data); err != nil {
		log.Fatalf("%v", err)
	}
}

func udpConnectedTests(f *os.File, tests []test) {
	var data = struct {
		Tests []test
	}{
		Tests: tests,
	}

	tmpl := template.Must(template.New("udp-tests").Funcs(codegen.Functions).Parse(udp_tests))
	if err := tmpl.Execute(f, data); err != nil {
		log.Fatalf("%v", err)
	}
}

func tcpTests(f *os.File, tests []test) {
	var data = struct {
		Tests []test
	}{
		Tests: tests,
	}

	tmpl := template.Must(template.New("tcp-tests").Funcs(codegen.Functions).Parse(tcp_tests))
	if err := tmpl.Execute(f, data); err != nil {
		log.Fatalf("%v", err)
	}
}

func transmogrify(functions []lib.Function, exclude excludes) []test {
	transmogrified := []test{}

	for _, f := range functions {
		if slices.ContainsFunc(exclude.functions, func(g lib.Function) bool {
			return g.Name == f.Name
		}) {
			continue
		}

		for _, t := range f.Tests {
			if slices.ContainsFunc(exclude.tests, func(g string) bool {
				return g == t.Name
			}) {
				continue
			}

			name := codegen.SnakeCase(t.Name)
			function := codegen.SnakeCase(f.Name)
			annotations := []string{
				"test",
			}

			if t.Name == "set-listener-addr-port" {
				name = "set_listener"
			}

			if t.Name == "set-IPv4" {
				name = "set_IPv4"
				function = "set_IPv4"
				annotations = append(annotations, "allow(non_snake_case)")
			}

			if f.Name == "set listener addr:port" {
				function = "set_listener"
			}

			if f.Name == "refresh task list" {
				function = "refresh_tasklist"
			}

			if f.Name == "clear task list" {
				function = "clear_tasklist"
			}

			if f.Name == "get anti-passback" {
				function = "get_antipassback"
			}

			if f.Name == "set anti-passback" {
				function = "set_antipassback"
			}

			if f.Name == "set first-card" {
				function = "set_firstcard"
			}

			replies := [][]string{}
			for _, reply := range t.Replies {
				replies = append(replies, packet(reply.Message))
			}

			transmogrified = append(transmogrified, test{
				Name:        name,
				Function:    function,
				Args:        args(t),
				Request:     packet(t.Request),
				Replies:     replies,
				Expected:    expected(f, t),
				Annotations: annotations,
			})
		}
	}

	return transmogrified
}

func packet(p []byte) []string {
	format := "0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x,  0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x, 0x%02x"

	return []string{
		fmt.Sprintf(format, p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7], p[8], p[9], p[10], p[11], p[12], p[13], p[14], p[15]) + ",",
		fmt.Sprintf(format, p[16], p[17], p[18], p[19], p[20], p[21], p[22], p[23], p[24], p[25], p[26], p[27], p[28], p[29], p[30], p[31]) + ",",
		fmt.Sprintf(format, p[32], p[33], p[34], p[35], p[36], p[37], p[38], p[39], p[40], p[41], p[42], p[43], p[44], p[45], p[46], p[47]) + ",",
		fmt.Sprintf(format, p[48], p[49], p[50], p[51], p[52], p[53], p[54], p[55], p[56], p[57], p[58], p[59], p[60], p[61], p[62], p[63]),
	}
}

func args(t lib.FuncTest) []arg {
	args := []arg{}
	passcodes := []string{}

	lookup := func(key string) any {
		for _, a := range t.Args {
			if a.Name == key {
				return a.Value
			}
		}

		panic(fmt.Sprintf("missing expected value '%v", key))
	}

	if t.Name == "put-card" {
		args = append(args, arg{
			Name:  "controller",
			Type:  ": u32",
			Value: lookup("controller"),
		})

		card := api.CardRecord{
			Card:      lookup("card").(uint32),
			StartDate: toDate(lookup("start date").(string)),
			EndDate:   toDate(lookup("end date").(string)),
			Permissions: map[uint8]uint8{
				1: lookup("door 1").(uint8),
				2: lookup("door 2").(uint8),
				3: lookup("door 3").(uint8),
				4: lookup("door 4").(uint8),
			},
			PIN: fmt.Sprintf("Some(%v)", lookup("PIN")),
			FirstCard: map[uint8]bool{
				1: lookup("first card").(uint8)&0x01 == 0x01,
				2: lookup("first card").(uint8)&0x02 == 0x02,
				3: lookup("first card").(uint8)&0x04 == 0x04,
				4: lookup("first card").(uint8)&0x08 == 0x08,
			},
		}

		args = append(args, arg{
			Name:  "card",
			Type:  "",
			Value: card,
		})

		return args
	}

	if t.Name == "set-time-profile" {
		args = append(args, arg{
			Name:  "controller",
			Type:  ": u32",
			Value: lookup("controller"),
		})

		profile := api.TimeProfile{
			Profile:   uint8(lookup("profile").(int)),
			StartDate: toDate(lookup("start date").(string)),
			EndDate:   toDate(lookup("end date").(string)),

			Weekdays: map[time.Weekday]bool{
				time.Monday:    lookup("monday").(bool),
				time.Tuesday:   lookup("tuesday").(bool),
				time.Wednesday: lookup("wednesday").(bool),
				time.Thursday:  lookup("thursday").(bool),
				time.Friday:    lookup("friday").(bool),
				time.Saturday:  lookup("saturday").(bool),
				time.Sunday:    lookup("sunday").(bool),
			},

			Segments: []api.Segment{
				{toHHmm(lookup("segment 1 start").(string)), toHHmm(lookup("segment 1 end").(string))},
				{toHHmm(lookup("segment 2 start").(string)), toHHmm(lookup("segment 2 end").(string))},
				{toHHmm(lookup("segment 3 start").(string)), toHHmm(lookup("segment 3 end").(string))},
			},
			Linked: uint8(lookup("linked profile id").(int)),
		}

		args = append(args, arg{
			Name:  "profile",
			Type:  "",
			Value: profile,
		})

		return args
	}

	if t.Name == "add-task" {
		args = append(args, arg{
			Name:  "controller",
			Type:  ": u32",
			Value: lookup("controller"),
		})

		task := api.Task{
			Task:      uint8(lookup("task").(int)),
			StartDate: toDate(lookup("start date").(string)),
			EndDate:   toDate(lookup("end date").(string)),

			Weekdays: map[time.Weekday]bool{
				time.Monday:    lookup("monday").(bool),
				time.Tuesday:   lookup("tuesday").(bool),
				time.Wednesday: lookup("wednesday").(bool),
				time.Thursday:  lookup("thursday").(bool),
				time.Friday:    lookup("friday").(bool),
				time.Saturday:  lookup("saturday").(bool),
				time.Sunday:    lookup("sunday").(bool),
			},

			StartTime: toHHmm(lookup("start time").(string)),
			Door:      uint8(lookup("door").(int)),
			MoreCards: uint8(lookup("more cards").(int)),
		}

		args = append(args, arg{
			Name:  "task",
			Type:  "",
			Value: task,
		})

		return args
	}

	if t.Name == "activate-keypads" {
		args = append(args, arg{
			Name:  "controller",
			Type:  ": u32",
			Value: lookup("controller"),
		})

		readers := api.Readers{
			1: lookup("reader 1").(bool),
			2: lookup("reader 2").(bool),
			3: lookup("reader 3").(bool),
			4: lookup("reader 4").(bool),
		}

		args = append(args, arg{
			Name:  "readers",
			Type:  "",
			Value: readers,
		})

		return args
	}

	if t.Name == "set-first-card" {
		args = append(args, arg{
			Name:  "controller",
			Type:  ": u32",
			Value: lookup("controller"),
		})

		args = append(args, arg{
			Name:  "door",
			Type:  "",
			Value: uint8(lookup("door").(int)),
		})

		firstcard := api.FirstCard{
			StartTime: toHHmm(lookup("start-time").(string)),
			EndTime:   toHHmm(lookup("end-time").(string)),

			ActiveMode:   uint8(lookup("active-mode").(int)),
			InactiveMode: uint8(lookup("inactive-mode").(int)),

			Weekdays: map[time.Weekday]bool{
				time.Monday:    lookup("monday").(bool),
				time.Tuesday:   lookup("tuesday").(bool),
				time.Wednesday: lookup("wednesday").(bool),
				time.Thursday:  lookup("thursday").(bool),
				time.Friday:    lookup("friday").(bool),
				time.Saturday:  lookup("saturday").(bool),
				time.Sunday:    lookup("sunday").(bool),
			},
		}

		args = append(args, arg{
			Name:  "firstcard",
			Type:  "",
			Value: firstcard,
		})

		return args
	}

	for _, a := range t.Args {
		switch {
		case t.Name == "set-listener-addr-port" && a.Name == "interval":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": Option<u8>",
				Value: fmt.Sprintf("Some(%v)", a.Value),
			})

		case t.Name == "set-door-passcodes" && (a.Name == "passcode 1" || a.Name == "passcode 2" || a.Name == "passcode 3" || a.Name == "passcode 4"):
			passcodes = append(passcodes, fmt.Sprintf("%v", a.Value))

		case a.Type == "uint32":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": u32",
				Value: a.Value,
			})

		case a.Type == "uint8":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": u8",
				Value: a.Value,
			})

		case a.Type == "IPv4":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": Ipv4Addr",
				Value: ipv4(a.Value),
			})

		case a.Type == "address:port":
			{
				addrPort := netip.MustParseAddrPort(fmt.Sprintf("%v", a.Value))
				address := fmt.Sprintf(`"%v".parse().unwrap()`, addrPort)

				args = append(args, arg{
					Name:  codegen.SnakeCase(a.Name),
					Type:  ": SocketAddrV4",
					Value: address,
				})
			}

		case a.Type == "date":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": NaiveDate",
				Value: date(a.Value),
			})

		case a.Type == "datetime":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": NaiveDateTime",
				Value: datetime(a.Value),
			})

		case a.Type == "mode":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": DoorMode",
				Value: fmt.Sprintf("%v.try_into().unwrap()", a.Value),
			})

		case a.Type == "interlock":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": Interlock",
				Value: fmt.Sprintf("%v.try_into().unwrap()", a.Value),
			})

		case a.Type == "anti-passback":
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Type:  ": AntiPassback",
				Value: fmt.Sprintf("%v.try_into().unwrap()", a.Value),
			})

		default:
			args = append(args, arg{
				Name:  codegen.SnakeCase(a.Name),
				Value: fmt.Sprintf("%v", a.Value),
			})
		}
	}

	if t.Name == "set-door-passcodes" {
		args = append(args, arg{
			Name:  "passcodes",
			Type:  ": Vec<u32>",
			Value: fmt.Sprintf("vec![%v]", strings.Join(passcodes, ",")),
		})
	}

	return args
}

func expected(f lib.Function, t lib.FuncTest) any {
	lookup := func(reply lib.Reply, key string) any {
		for _, v := range reply.Response {
			if v.Name == key {
				return v.Value
			}
		}

		panic(fmt.Sprintf("missing expected value '%v", key))
	}

	if f.Name == "find-controllers" {
		list := api.ControllerList{}

		for _, reply := range t.Replies {
			list = append(list, api.ControllerRecord{
				Controller: uint32(lookup(reply, "controller").(int)),
				Address:    netip.MustParseAddr(lookup(reply, "ip address").(string)),
				Netmask:    netip.MustParseAddr(lookup(reply, "subnet mask").(string)),
				Gateway:    netip.MustParseAddr(lookup(reply, "gateway").(string)),
				MACAddr:    lookup(reply, "MAC address").(string),
				Version:    lookup(reply, "version").(string),
				Date:       api.MustParseDateOnly(lookup(reply, "date").(string)),
			})
		}

		return list
	}

	if f.Name == "get controller" {
		reply := t.Replies[0]

		return api.ControllerRecord{
			Controller: uint32(lookup(reply, "controller").(int)),
			Address:    netip.MustParseAddr(lookup(reply, "ip address").(string)),
			Netmask:    netip.MustParseAddr(lookup(reply, "subnet mask").(string)),
			Gateway:    netip.MustParseAddr(lookup(reply, "gateway").(string)),
			MACAddr:    lookup(reply, "MAC Address").(string),
			Version:    lookup(reply, "version").(string),
			Date:       api.MustParseDateOnly(lookup(reply, "date").(string)),
		}
	}

	if f.Name == "set IPv4" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "get time" {
		return fmt.Sprintf(`NaiveDateTime::parse_from_str("%v", "%%Y-%%m-%%d %%H:%%M:%%S").unwrap()`, lookup(t.Replies[0], "date-time").(string))
	}

	if f.Name == "set time" {
		return fmt.Sprintf(`NaiveDateTime::parse_from_str("%v", "%%Y-%%m-%%d %%H:%%M:%%S").unwrap()`, lookup(t.Replies[0], "date-time").(string))
	}

	if f.Name == "get listener" {
		reply := t.Replies[0]

		address := netip.MustParseAddr(lookup(reply, "address").(string))
		port := uint16(lookup(reply, "port").(int))

		return api.ListenerTuple{
			Address:  netip.AddrPortFrom(address, port),
			Interval: uint8(lookup(reply, "interval").(int)),
		}
	}

	if f.Name == "set listener addr:port" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "get door" {
		reply := t.Replies[0]

		return api.DoorRecord{
			Door:  uint8(lookup(reply, "door").(int)),
			Mode:  fmt.Sprintf("%v.try_into().unwrap()", lookup(reply, "mode").(int)),
			Delay: uint8(lookup(reply, "delay").(int)),
		}
	}

	if f.Name == "set door" {
		reply := t.Replies[0]

		return api.DoorRecord{
			Door:  uint8(lookup(reply, "door").(int)),
			Mode:  fmt.Sprintf("%v.try_into().unwrap()", lookup(reply, "mode").(int)),
			Delay: uint8(lookup(reply, "delay").(int)),
		}
	}

	if f.Name == "set door passcodes" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "open door" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "get status" {
		reply := t.Replies[0]

		open := map[uint8]bool{
			1: lookup(reply, "door-1.open").(bool),
			2: lookup(reply, "door-2.open").(bool),
			3: lookup(reply, "door-3.open").(bool),
			4: lookup(reply, "door-4.open").(bool),
		}

		button := map[uint8]bool{
			1: lookup(reply, "door-1.button").(bool),
			2: lookup(reply, "door-2.button").(bool),
			3: lookup(reply, "door-3.button").(bool),
			4: lookup(reply, "door-4.button").(bool),
		}

		unlocked := map[uint8]bool{
			1: lookup(reply, "door-1.unlocked").(bool),
			2: lookup(reply, "door-2.unlocked").(bool),
			3: lookup(reply, "door-3.unlocked").(bool),
			4: lookup(reply, "door-4.unlocked").(bool),
		}

		return api.StatusRecord{
			SystemDateTime:    api.MustParseDateTime((lookup(reply, "system.datetime").(string))),
			SystemError:       uint8(lookup(reply, "system.error").(int)),
			SystemSpecialInfo: uint8(lookup(reply, "system.special-info").(int)),
			Doors: api.Doors{
				Open:     open,
				Button:   button,
				Unlocked: unlocked,
			},
			Alarms: api.Alarms{
				Flags:      uint8(lookup(reply, "inputs").(int)),
				Fire:       lookup(reply, "alarms.fire").(bool),
				LockForced: lookup(reply, "alarms.lock-forced").(bool),
			},
			Event: api.Event{
				Index:         uint32(lookup(reply, "event.index").(int)),
				EventType:     uint8(lookup(reply, "event.type").(int)),
				AccessGranted: lookup(reply, "event.access-granted").(bool),
				Door:          uint8(lookup(reply, "event.door").(int)),
				Direction:     uint8(lookup(reply, "event.direction").(int)),
				Card:          uint32(lookup(reply, "event.card").(int)),
				Timestamp:     api.ParseOptionalDateTime((lookup(reply, "event.timestamp").(string))),
				Reason:        uint8(lookup(reply, "event.reason").(int)),
			},
		}
	}

	if f.Name == "get cards" {
		return uint32(lookup(t.Replies[0], "cards").(int))
	}

	if f.Name == "get card" {
		reply := t.Replies[0]

		permissions := map[uint8]uint8{
			1: uint8(lookup(reply, "door 1").(int)),
			2: uint8(lookup(reply, "door 2").(int)),
			3: uint8(lookup(reply, "door 3").(int)),
			4: uint8(lookup(reply, "door 4").(int)),
		}

		firstcard := map[uint8]bool{
			1: uint8(lookup(reply, "first card").(int))&0x01 == 0x01,
			2: uint8(lookup(reply, "first card").(int))&0x02 == 0x02,
			3: uint8(lookup(reply, "first card").(int))&0x04 == 0x04,
			4: uint8(lookup(reply, "first card").(int))&0x08 == 0x08,
		}

		return api.CardRecord{
			Card:        uint32(lookup(reply, "card").(int)),
			StartDate:   api.ParseOptionalDate((lookup(reply, "start-date").(string))),
			EndDate:     api.ParseOptionalDate((lookup(reply, "end-date").(string))),
			Permissions: permissions,
			PIN:         fmt.Sprintf("Some(%v)", lookup(reply, "PIN").(int)),
			FirstCard:   firstcard,
		}
	}

	if f.Name == "get card at index" {
		reply := t.Replies[0]

		permissions := map[uint8]uint8{
			1: uint8(lookup(reply, "door 1").(int)),
			2: uint8(lookup(reply, "door 2").(int)),
			3: uint8(lookup(reply, "door 3").(int)),
			4: uint8(lookup(reply, "door 4").(int)),
		}

		firstcard := map[uint8]bool{
			1: uint8(lookup(reply, "first card").(int))&0x01 == 0x01,
			2: uint8(lookup(reply, "first card").(int))&0x02 == 0x02,
			3: uint8(lookup(reply, "first card").(int))&0x04 == 0x04,
			4: uint8(lookup(reply, "first card").(int))&0x08 == 0x08,
		}

		return api.CardRecord{
			Card:        lookup(reply, "card").(uint32),
			StartDate:   api.ParseOptionalDate((lookup(reply, "start-date").(string))),
			EndDate:     api.ParseOptionalDate((lookup(reply, "end-date").(string))),
			Permissions: permissions,
			PIN:         fmt.Sprintf("Some(%v)", lookup(reply, "PIN").(int)),
			FirstCard:   firstcard,
		}
	}

	if f.Name == "put card" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "delete card" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "delete all cards" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "get event" {
		reply := t.Replies[0]

		return api.Event{
			Index:         uint32(lookup(reply, "index").(int)),
			EventType:     uint8(lookup(reply, "event type").(int)),
			Timestamp:     api.ParseOptionalDateTime((lookup(reply, "timestamp").(string))),
			Door:          uint8(lookup(reply, "door").(int)),
			Direction:     uint8(lookup(reply, "direction").(int)),
			Card:          uint32(lookup(reply, "card").(int)),
			AccessGranted: lookup(reply, "access granted").(bool),
			Reason:        uint8(lookup(reply, "reason").(int)),
		}
	}

	if f.Name == "get event index" {
		reply := t.Replies[0]

		return uint32(lookup(reply, "index").(int))
	}

	if f.Name == "set event index" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "record special events" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "get time profile" {
		reply := t.Replies[0]

		weekdays := map[time.Weekday]bool{
			time.Monday:    lookup(reply, "monday").(bool),
			time.Tuesday:   lookup(reply, "tuesday").(bool),
			time.Wednesday: lookup(reply, "wednesday").(bool),
			time.Thursday:  lookup(reply, "thursday").(bool),
			time.Friday:    lookup(reply, "friday").(bool),
			time.Saturday:  lookup(reply, "saturday").(bool),
			time.Sunday:    lookup(reply, "sunday").(bool),
		}

		segments := []api.Segment{}

		{
			start := HHmm(lookup(reply, "segment 1 start"))
			end := HHmm(lookup(reply, "segment 1 end"))

			segments = append(segments, api.Segment{start, end})
		}

		{
			start := HHmm(lookup(reply, "segment 2 start"))
			end := HHmm(lookup(reply, "segment 2 end"))

			segments = append(segments, api.Segment{start, end})
		}

		{
			start := HHmm(lookup(reply, "segment 3 start"))
			end := HHmm(lookup(reply, "segment 3 end"))

			segments = append(segments, api.Segment{start, end})
		}

		return api.TimeProfile{
			Profile:   uint8(lookup(reply, "profile").(int)),
			StartDate: api.ParseOptionalDate((lookup(reply, "start date").(string))),
			EndDate:   api.ParseOptionalDate((lookup(reply, "end date").(string))),
			Weekdays:  weekdays,
			Segments:  segments,
			Linked:    uint8(lookup(reply, "linked profile").(int)),
		}
	}

	if f.Name == "set time profile" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "clear time profiles" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "add task" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "refresh task list" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "clear task list" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "set PC control" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "set interlock" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "activate keypads" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "get anti-passback" {
		return api.AntiPassback(lookup(t.Replies[0], "antipassback").(int))
	}

	if f.Name == "set anti-passback" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "set first-card" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	if f.Name == "restore default parameters" {
		return lookup(t.Replies[0], "ok").(bool)
	}

	panic(fmt.Sprintf(">>>> OOOPS: %v", f.Name))
}

func val(v lib.Value) value {
	switch {
	case v.Type == "IPv4":
		return value{
			Name:  codegen.SnakeCase(v.Name),
			Value: ipv4(v.Value),
		}

	case v.Type == "MAC":
		return value{
			Name:  codegen.SnakeCase(v.Name),
			Value: fmt.Sprintf(`"%v"`, v.Value),
		}

	case v.Type == "datetime":
		return value{
			Name:  codegen.SnakeCase(v.Name),
			Value: datetime(v.Value),
		}

	default:
		return value{
			Name:  codegen.SnakeCase(v.Name),
			Value: fmt.Sprintf("%v", v.Value),
		}
	}
}

func ipv4(v any) string {
	s := fmt.Sprintf("%v", v)
	addr := netip.MustParseAddr(s)

	return fmt.Sprintf(`"%v".parse().unwrap()`, addr)
}

func date(v any) string {
	s := fmt.Sprintf("%v", v)

	if date, err := time.ParseInLocation("2006-01-02", s, time.Local); err != nil {
		panic(fmt.Sprintf("invalid date (%v)", v))
	} else {
		return fmt.Sprintf(`"%v".parse().unwrap()`, date.Format("2006-01-02"))
	}
}

func datetime(v any) string {
	s := fmt.Sprintf("%v", v)

	if datetime, err := time.ParseInLocation("2006-01-02 15:04:05", s, time.Local); err != nil {
		panic(fmt.Sprintf("invalid date/time (%v)", v))
	} else {
		return fmt.Sprintf(`"%v".parse().unwrap()`, datetime.Format("2006-01-02T15:04:05"))
	}
}

func optional_timestamp(v any) string {
	s := fmt.Sprintf("%v", v)

	if datetime, err := time.ParseInLocation("2006-01-02 15:04:05", s, time.Local); err != nil {
		return "None"
	} else {
		return fmt.Sprintf(`Some(NaiveDateTime::parse_from_str("%v", "%%Y-%%m-%%d %%H:%%M:%%S").unwrap())`, datetime.Format("2006-01-02 15:04:05"))
	}
}

func HHmm(v any) time.Time {
	s := fmt.Sprintf("%v", v)

	if hhmm, err := time.ParseInLocation("15:04", s, time.Local); err != nil {
		panic(fmt.Sprintf("invalid HH:mm (%v)", v))
	} else {
		return hhmm
	}
}

func toDate(v any) time.Time {
	s := fmt.Sprintf("%v", v)

	if date, err := time.ParseInLocation("2006-01-02", s, time.Local); err != nil {
		panic(fmt.Sprintf("invalid date (%v)", v))
	} else {
		return date
	}
}

func toHHmm(v any) time.Time {
	s := fmt.Sprintf("%v", v)

	if hhmm, err := time.ParseInLocation("15:04", s, time.Local); err != nil {
		panic(fmt.Sprintf("invalid HH:mm (%v)", v))
	} else {
		return hhmm
	}
}
