BIND      ?= 192.168.1.125:0
BROADCAST ?= 192.168.1.255:60000
LISTEN    ?= 192.168.1.125:60001

CLI = cd examples/cli && cargo fmt && RUST_LOG=debug cargo run -- --debug --bind $(BIND) --broadcast $(BROADCAST) --listen $(LISTEN)

CONTROLLER ?= 405419896
DEST ?= 192.168.1.125:60000

ADDRESS ?= 192.168.1.125
NETMASK ?= 255.255.255.0
GATEWAY ?= 192.168.1.1
LISTENER ?= 192.168.1.125:60001
DOOR ?= 3
MODE ?= normally-closed
DELAY ?= 11
PASSCODES ?= 12345,54321,987654
CARD_INDEX ?= 3
CARD ?= 10058400
START_DATE ?= 2026-01-01
END_DATE ?= 2026-12-31
DOORS ?= 1,2,4:29
PIN ?= 7531
PRIVILEGES ?= 1,3
EVENT_INDEX ?= 13
RECORD_SPECIAL_EVENTS ?= --enable
PROFILE_ID ?= 29
PROFILE ?= "2026-01-01,2026-12-31,[Mon,Tue,Fri],[08:30-11:30,12:15-16:45],33"
TASK ?= "unlock door,2026-01-01,2026-12-31,[Mon,Tues,Fri],08:30,3,13"
PCCONTROL ?= true
INTERLOCK ?= 1&2,3&4
KEYPADS ?= 1,2,4
ANTIPASSBACK ?= (1,3):(2,4)
FIRSTCARD ?= 08:30,16:45,normally open,firstcard only,[Mon,Tues,Fri]

clean:
	cargo clean

generate:
	mkdir -p uhppoted/src/codec/generated
	mkdir -p uhppoted/tests/generated
	cd .codegen && make generate

update:
	cargo update

format:
	cargo fmt --package uhppoted
	rustfmt uhppoted/tests/generated/*
	rustfmt uhppoted/src/codec/generated/*

build: format
	cargo build --package uhppoted

test: 
	cargo test --lib

lint:
	cargo clippy

integration-tests: build
	cargo test --test integration_tests -- --nocapture

build-all: build test lint integration-tests
	cd examples/cli && cargo fmt && cargo build

release:
	cargo doc --no-deps

package: release
	@echo "Nothing to do"

publish: release
	@echo "Nothing to do"

debug: generate
	cd .codegen && make debug

usage: build
	$(CLI)

find-controllers: build
	$(CLI) find-controllers

get-controller: build
	$(CLI) get-controller --controller $(CONTROLLER)
# 	$(CLI) get-controller --controller $(CONTROLLER) --dest $(DEST)
# 	$(CLI) get-controller --controller $(CONTROLLER) --dest $(DEST) --udp
# 	$(CLI) get-controller --controller $(CONTROLLER) --dest $(DEST) --tcp

set-IPv4: build
	$(CLI) set-IPv4 --controller $(CONTROLLER)                      --address $(ADDRESS) --netmask $(NETMASK) --gateway $(GATEWAY)
# 	$(CLI) set-IPv4 --controller $(CONTROLLER) --dest $(DEST)       --address $(ADDRESS) --netmask $(NETMASK) --gateway $(GATEWAY)
# 	$(CLI) set-IPv4 --controller $(CONTROLLER) --dest $(DEST) --udp --address $(ADDRESS) --netmask $(NETMASK) --gateway $(GATEWAY)
# 	$(CLI) set-IPv4 --controller $(CONTROLLER) --dest $(DEST) --tcp --address $(ADDRESS) --netmask $(NETMASK) --gateway $(GATEWAY)

get-time: build
	$(CLI) get-time --controller $(CONTROLLER)

set-time: build
	$(CLI) set-time --controller $(CONTROLLER)

get-listener: build
	$(CLI) get-listener --controller $(CONTROLLER)

set-listener: build
	$(CLI) set-listener --controller $(CONTROLLER) --address $(LISTENER)
	$(CLI) set-listener --controller $(CONTROLLER) --address $(LISTENER) --interval 30

get-door: build
	$(CLI) get-door --controller $(CONTROLLER) --door $(DOOR)

set-door: build
	$(CLI) set-door --controller $(CONTROLLER) --door $(DOOR) --mode $(MODE) --delay $(DELAY)

set-door-passcodes: build
	$(CLI) set-door-passcodes --controller $(CONTROLLER) --door $(DOOR) --passcodes $(PASSCODES)

open-door: build
	$(CLI) open-door --controller $(CONTROLLER) --door $(DOOR)

get-status: build
	$(CLI) get-status --controller $(CONTROLLER)

get-cards: build
	$(CLI) get-cards --controller $(CONTROLLER)

get-card: build
	$(CLI) get-card --controller $(CONTROLLER) --card $(CARD)

get-card-at-index: build
	$(CLI) get-card-at-index --controller $(CONTROLLER) --index $(CARD_INDEX)

put-card: build
	$(CLI) put-card --controller $(CONTROLLER) --card $(CARD) --start-date $(START_DATE) --end-date $(END_DATE) --doors $(DOORS) --pin $(PIN) --firstcard $(PRIVILEGES)

delete-card: build
	$(CLI) delete-card --controller $(CONTROLLER) --card $(CARD)

delete-all-cards: build
	$(CLI) delete-all-cards --controller $(CONTROLLER)

get-event: build
	$(CLI) get-event --controller $(CONTROLLER) --index $(EVENT_INDEX)

get-event-index: build
	$(CLI) get-event-index --controller $(CONTROLLER)

set-event-index: build
	$(CLI) set-event-index --controller $(CONTROLLER) --index $(EVENT_INDEX)

record-special-events: build
	$(CLI) record-special-events --controller $(CONTROLLER) $(RECORD_SPECIAL_EVENTS)

get-time-profile: build
	$(CLI) get-time-profile --controller $(CONTROLLER) --profile $(PROFILE_ID)

set-time-profile: build
	$(CLI) set-time-profile --controller $(CONTROLLER) --profile $(PROFILE_ID)::$(PROFILE)

clear-time-profiles: build
	$(CLI) clear-time-profiles --controller $(CONTROLLER)

add-task: build
	$(CLI) add-task --controller $(CONTROLLER) --task $(TASK)

refresh-tasklist: build
	$(CLI) refresh-tasklist --controller $(CONTROLLER)

clear-tasklist: build
	$(CLI) clear-tasklist --controller $(CONTROLLER)

set-pc-control: build
	$(CLI) set-pc-control --controller $(CONTROLLER) --enable $(PCCONTROL)

set-interlock: build
	$(CLI) set-interlock --controller $(CONTROLLER) --interlock "$(INTERLOCK)"

activate-keypads: build
	$(CLI) activate-keypads --controller $(CONTROLLER) --keypads "$(KEYPADS)"

get-antipassback: build
	$(CLI) get-antipassback --controller $(CONTROLLER)

set-antipassback: build
	$(CLI) set-antipassback --controller $(CONTROLLER) --antipassback "$(ANTIPASSBACK)"

set-firstcard: build
	$(CLI) set-firstcard --controller $(CONTROLLER) --door $(DOOR) --firstcard "$(FIRSTCARD)"

restore-default-parameters: build
	$(CLI) restore-default-parameters --controller $(CONTROLLER)

listen: build
	$(CLI) listen
