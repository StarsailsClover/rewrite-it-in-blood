SHELL := /bin/bash
export PATH := $(HOME)/.cargo/bin:$(HOME)/.blood/bin:$(PATH)

CARGO ?= $(HOME)/.cargo/bin/cargo
RIIB := ./riib/target/release/riib
BLOOD ?= $(HOME)/.blood/bin/blood

.PHONY: build test blood blood-build verify scan badge leaderboard site clean

build:
	cd riib && $(CARGO) build --release --offline

test:
	cd riib && $(CARGO) test --offline
	python3 -m unittest discover -s riib-bot/tests -v
	python3 blood-purity/render.py --check
	python3 site/sync-data.py --check
	bash rust-in-blood/test.sh

blood:
	cd hemoglobin && $(BLOOD) check && $(BLOOD) lint && $(BLOOD) test --engine vm

blood-build:
	cd hemoglobin && $(BLOOD) build -o hemoglobin-bin

scan: build
	-$(RIIB) scan . --threshold 0

badge: build
	@$(RIIB) badge . --format md

leaderboard:
	python3 blood-purity/render.py --out blood-purity/leaderboard.md

site:
	python3 site/sync-data.py --write

verify: build test
	@echo "== self scan (threshold 0, for display only) =="
	-$(RIIB) scan . --threshold 0
	@echo "== self scan (default threshold 100, expected to fail) =="
	-$(RIIB) scan . --json > /dev/null && echo "unexpected PASS" || echo "gate FAILED as designed (exit $$?)"
	@echo "== badge =="
	@$(RIIB) badge . --format md > /dev/null && echo "badge generated"

clean:
	cd riib && $(CARGO) clean
	rm -f hemoglobin/hemoglobin-bin
