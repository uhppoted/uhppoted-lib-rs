.DEFAULT_GOAL := generate

clean:
	go clean
	rm -rf bin

update:
	go get -u codeberg.org/uhppoted/uhppoted-codegen@main
	go mod tidy
	go fix ./...

update-release:
	go get -u codeberg.org/uhppoted/uhppoted-codegen
	go mod tidy
	go fix ./...

format: 
	go fmt ./...

build: format
	mkdir -p bin
	go build -trimpath -o bin  ./... 

test: build
	go test ./...

vet:
	go vet ./...

debug: build
	./bin/codegen --README
	@awk '/^## API/ { print; exit } { print }' ../README.md > /tmp/README.md
	@cat .generated/README.md >> /tmp/README.md
	@awk '/^## API([[:space:]]|$$)/ { saw_api = 1; next } saw_api && /^## ([^#]|$$)/ { p = 1 } p' ../README.md >> /tmp/README.md

generate: build
	./bin/codegen --all
	rustfmt .generated/codec/*
	rustfmt .generated/integration-tests/*
	cp .generated/codec/encode_tests.rs                ../uhppoted/src/codec/generated/encode_tests.rs
	cp .generated/codec/decode_tests.rs                ../uhppoted/src/codec/generated/decode_tests.rs
	cp .generated/codec/invalid_SOM_tests.rs           ../uhppoted/src/codec/generated/invalid_SOM_tests.rs
	cp .generated/codec/invalid_opcode_tests.rs        ../uhppoted/src/codec/generated/invalid_opcode_tests.rs
	cp .generated/integration-tests/messages.rs        ../uhppoted/tests/generated/messages.rs
	cp .generated/integration-tests/broadcast_tests.rs ../uhppoted/tests/generated/broadcast_tests.rs
	cp .generated/integration-tests/udp_tests.rs       ../uhppoted/tests/generated/udp_tests.rs
	cp .generated/integration-tests/tcp_tests.rs       ../uhppoted/tests/generated/tcp_tests.rs

	@awk '/^## API/ { print; exit } { print }' ../README.md > /tmp/README.md
	@cat .generated/README.md >> /tmp/README.md
	@awk '/^## API([[:space:]]|$$)/ { saw_api = 1; next } saw_api && /^## ([^#]|$$)/ { p = 1 } p' ../README.md >> /tmp/README.md
	cp /tmp/README.md ../README.md

