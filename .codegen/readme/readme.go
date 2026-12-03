package readme

import (
	_ "embed"
	"log"
	"os"
	"slices"
	"text/template"

	lib "codeberg.org/uhppoted/uhppoted-codegen/model/types"

	"codegen/codegen"
	"codegen/model"
)

//go:embed templates/README.md
var mdREADME string

type function struct {
	Name string
}

type excludes struct {
	functions []lib.Function
}

func README() {
	log.Println("generating README API section")

	if err := os.MkdirAll(".generated", 0750); err != nil {
		log.Fatal(err)
	}

	// ... README
	{
		exclude := excludes{
			functions: []lib.Function{},
		}

		functions := transmogrify(model.API, exclude)
		file := ".generated/README.md"

		if f, err := os.Create(file); err != nil {
			log.Fatalf("%v", err)
		} else {
			defer f.Close()

			readme(f, functions)

			log.Printf("generated %s", file)
		}
	}
}

func readme(f *os.File, functions []function) {
	var data = struct {
		Functions []function
	}{
		Functions: functions,
	}

	tmpl := template.Must(template.New("README.md").Funcs(codegen.Functions).Parse(mdREADME))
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

		transmogrified = append(transmogrified, function{
			Name: codegen.SnakeCase(f.Name),
		})
	}

	return transmogrified
}
