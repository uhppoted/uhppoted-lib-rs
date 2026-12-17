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

	lib "codeberg.org/uhppoted/uhppoted-codegen/model/api"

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

type excludes struct {
	functions []lib.Function
}

var API = []lib.Function{
	lib.FindControllers,
	lib.GetController,
	lib.SetIPv4,
	lib.GetTime,
	lib.SetTime,
	lib.GetListener,
	lib.SetListener,
	lib.GetDoor,
	lib.SetDoor,
	lib.SetDoorPasscodes,
	lib.OpenDoor,
	lib.GetStatus,
}

func Generate() {
	log.Println("generating API doc")

	if err := os.MkdirAll(".generated", 0750); err != nil {
		log.Fatal(err)
	}

	// ... API
	{
		exclude := excludes{
			functions: []lib.Function{},
		}

		functions := transmogrify(API, exclude)
		file := ".generated/API.md"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			api(f, functions)

			log.Printf("generated %s", file)
		}
	}
}

func api(f *os.File, functions []function) {
	var data = struct {
		Functions []function
	}{
		Functions: functions,
	}

	tmpl := template.Must(template.New("API.md").Funcs(codegen.Functions).ParseFS(templates, "templates/*"))
	if err := tmpl.Execute(f, data); err != nil {
		log.Fatalf("%v", err)
	}
}

func transmogrify(functions []lib.Function, exclude excludes) []function {
	transmogrified := []function{}

	for _, f := range functions {
		if slices.ContainsFunc(exclude.functions, func(g lib.Function) bool {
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

	// ... record?
	{
		re := regexp.MustCompile(`^{(.*?)}$`)
		match := re.FindStringSubmatch(fmt.Sprintf("%v", t))
		if len(match) > 0 {
			return "DoorRecord{mode, delay}"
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

	case "datetime":
		return "NaiveDateTime"

	case "IPv4Addr":
		return "Ipv4Addr"

	case "IPv4AddrPort":
		return "SocketAddrV4"

	case "TController":
		return "controller::ControllerRef"

	case "ControllerRecordList":
		return "Vec<ControllerRecord>"

	case "ControllerRecord":
		return "ControllerRecord"

	case "StatusRecord":
		return "StatusRecord"

	case "DoorControlMode":
		return "DoorMode"

	case "timeout":
		return "Timeout"

	case "invalid response":
		return "InvalidResponse"

	case "invalid door control mode":
		return "InvalidDoorMode"
	}

	panic(fmt.Sprintf("missing type conversion '%v'", t))
}
