package API

import (
	"embed"
	"fmt"
	"log"
	"os"
	"regexp"
	"slices"
	"strings"
	"text/template"

	"codeberg.org/uhppoted/uhppoted-codegen/model/api"
	"codeberg.org/uhppoted/uhppoted-codegen/model/api/structs"

	"codegen/codegen"
)

//go:embed templates/*
var templates embed.FS

type function struct {
	Name        string
	Description []string
	Args        []arg
	Returns     string
	Errors      []err
}

type arg struct {
	Name        string
	Type        string
	Description string
}

type err struct {
	Type string
}

type record struct {
	Name   string
	Fields []field
}

type field struct {
	Name        string
	Type        string
	Description string
}

type excludes struct {
	functions []api.Function
}

var API = []api.Function{
	api.FindControllers,
	api.GetController,
	api.SetIPv4,
	api.GetTime,
	api.SetTime,
	api.GetListener,
	api.SetListener,
	api.GetDoor,
	api.SetDoor,
	api.SetDoorPasscodes,
	api.OpenDoor,
	api.GetStatus,
	api.GetCards,
	api.GetCard,
	api.GetCardByIndex,
	api.PutCard,
	api.DeleteCard,
	api.DeleteAllCards,
	api.GetEvent,
	api.GetEventIndex,
	api.SetEventIndex,
	api.RecordSpecialEvents,
	api.GetTimeProfile,
	api.SetTimeProfile,
	api.ClearTimeProfiles,
	api.AddTask,
	api.RefreshTaskList,
	api.ClearTaskList,
	api.SetPCControl,
	api.SetInterlock,
	api.ActivateKeypads,
	api.GetAntiPassback,
	api.SetAntiPassback,
	api.SetFirstCard,
	api.RestoreDefaultParameters,
}

var STRUCTS = []structs.Record{
	structs.ControllerRecord,
	structs.DoorRecord,
	structs.StatusRecord,
	structs.Door,
	structs.AlarmsRecord,
	structs.CardRecord,
	structs.EventRecord,
	structs.TimeProfile,
	structs.TimeSegment,
	structs.Task,
	structs.FirstCard,
}

func Generate() {
	log.Println("generating API doc")

	if err := os.MkdirAll(".generated", 0750); err != nil {
		log.Fatal(err)
	}

	// ... API
	{
		exclude := excludes{
			functions: []api.Function{},
		}

		functions := transmogrify1(API, exclude)
		records := transmogrify2(STRUCTS)
		file := ".generated/API.md"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			generate(f, functions, records)

			log.Printf("generated %s", file)
		}
	}
}

func generate(f *os.File, functions []function, records []record) {
	var data = struct {
		Functions []function
		Records   []record
	}{
		Functions: functions,
		Records:   records,
	}

	tmpl := template.Must(template.New("API.md").Funcs(codegen.Functions).ParseFS(templates, "templates/*"))
	if err := tmpl.Execute(f, data); err != nil {
		log.Fatalf("%v", err)
	}
}

func transmogrify1(functions []api.Function, exclude excludes) []function {
	transmogrified := []function{}

	for _, f := range functions {
		if slices.ContainsFunc(exclude.functions, func(g api.Function) bool {
			return g.Name == f.Name
		}) {
			continue
		}

		args := []arg{}

		for _, a := range f.Args {
			args = append(args, arg{
				Name:        codegen.SnakeCase(a.Name),
				Type:        typeof(a.Type),
				Description: a.Description,
			})
		}

		errors := []err{}

		for _, e := range f.Errors {
			errors = append(errors, err{
				Type: typeof(e.Name),
			})
		}

		transmogrified = append(transmogrified, function{
			Name:        codegen.SnakeCase(f.Name),
			Description: format(f.Description),
			Args:        args,
			Returns:     typeof(f.Response),
			Errors:      errors,
		})
	}

	return transmogrified
}

func transmogrify2(records []structs.Record) []record {
	transmogrified := []record{}

	for _, r := range records {
		name := codegen.TitleCase(fmt.Sprintf("%v", r.Name))
		fields := []field{}

		for _, f := range r.Fields {
			fields = append(fields, field{
				Name:        codegen.SnakeCase(f.Name),
				Type:        typeof(fmt.Sprintf("%v", f.Type)),
				Description: f.Description,
			})
		}

		transmogrified = append(transmogrified, record{
			Name:   name,
			Fields: fields,
		})
	}

	return transmogrified
}

func format(text []string) []string {
	blob := strings.Join(text, " ")

	re := regexp.MustCompile(`(?s).{1,120}\S*(?:\s+|$)`)
	lines := re.FindAllString(blob, -1)

	return lines
}

func typeof(t any) string {
	// ... tuple?
	{
		re := regexp.MustCompile(`^\((.*?)\)$`)
		match := re.FindStringSubmatch(fmt.Sprintf("%v", t))
		if len(match) > 0 {
			return "(SocketAddrV4, u8)"
		}
	}

	switch fmt.Sprintf("%v", t) {
	case "bool":
		return "bool"

	case "uint8":
		return "u8"

	case "uint32":
		return "u32"

	case "[]uint32":
		return "Vec<u32>"

	case "string":
		return "string"

	case "date":
		return "NaiveDate"

	case "datetime":
		return "NaiveDateTime"

	case "weekdays":
		return "Weekdays"

	case "HHmm":
		return "NaiveTime"

	case "bitset":
		return "u8"

	case "IPv4Addr":
		return "Ipv4Addr"

	case "IPv4AddrPort":
		return "SocketAddrV4"

	case "MACAddr":
		return "string"

	case "TController":
		return "controller::ControllerRef"

	case "ControllerRecordList":
		return "Vec<ControllerRecord>"

	case "ControllerRecord":
		return "ControllerRecord"

	case "StatusRecord":
		return "StatusRecord"

	case "CardRecord":
		return "CardRecord"

	case "EventRecord":
		return "CardRecord"

	case "DoorRecord":
		return "DoorRecord"

	case "DoorControlMode":
		return "DoorMode"

	case "TimeProfile":
		return "TimeProfile"

	case "Task":
		return "Task"

	case "Interlock":
		return "Interlock"

	case "AntiPassback":
		return "AntiPassback"

	case "FirstCard":
		return "FirstCard"

	case "Keypads":
		return "Vec<u8>"

	case "doors":
		return "HashMap<u8>{Door}"

	case "alarms":
		return "AlarmRecord"

	case "event":
		return "EventType"

	case "reason":
		return "EventReason"

	case "permissions":
		return "Permissions"

	case "firstcard":
		return "FirstCardPrivileges"

	case "direction":
		return "Direction"

	case "segments":
		return "Vec<Segment>"

	case "mode":
		return "DoorMode"

	case "task type":
		return "TaskType"

	case "antipassback":
		return "AntiPassback"

	case "optional<Event>":
		return "Option<Event>"

	case "timeout":
		return "Timeout"

	case "invalid response":
		return "InvalidResponse"

	case "invalid door control mode":
		return "InvalidDoorMode"

	case "card not found":
		return "CardNotFound"

	case "card deleted":
		return "CardDeleted"

	case "event not found":
		return "EventNotFound"

	case "event overwritten":
		return "EventOverwritten"

	case "time profile not found":
		return "TimeProfileNotFound"
	}

	panic(fmt.Sprintf("missing type conversion '%v'", t))
}
