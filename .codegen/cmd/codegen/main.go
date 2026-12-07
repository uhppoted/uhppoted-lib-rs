package main

import (
	"fmt"
	"os"

	"codegen/API"
	"codegen/README"
	"codegen/decode"
	"codegen/encode"
	"codegen/integration-tests"
)

var args = struct {
	encode           bool
	decode           bool
	integrationTests bool
	readme           bool
	api              bool
}{
	encode:           false,
	decode:           false,
	integrationTests: false,
	readme:           false,
	api:              false,
}

func main() {
	fmt.Printf("\n--- uhppoted-lib-rs::codegen\n\n")

	if len(os.Args) > 1 {
		for _, arg := range os.Args[1:] {
			switch arg {
			case "--encode":
				args.encode = true

			case "--decode":
				args.decode = true

			case "--integration-tests":
				args.integrationTests = true

			case "--README":
				args.readme = true

			case "--API":
				args.api = true

			case "--all":
				args.encode = true
				args.decode = true
				args.integrationTests = true
				args.readme = true
				args.api = true
			}
		}
	}

	if args.encode {
		encode.UnitTests()
	}

	if args.decode {
		decode.UnitTests()
	}

	if args.integrationTests {
		integration_tests.IntegrationTests()
	}

	if args.readme {
		README.README()
	}

	if args.api {
		API.Generate()
	}
}
