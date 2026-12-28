# Adytum developer entry points. Every recipe is also run by CI.
CARGO ?= cargo

.PHONY: all fmt fmt-check lint test deny cleanroom release-check bench capi-smoke coverage jit-consistency ci release clean

all: ci

fmt:
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all -- --check

lint:
	$(CARGO) clippy --workspace --all-targets -- -D warnings

test:
	$(CARGO) test --workspace

deny:
	$(CARGO) deny --offline check

cleanroom:
	bash scripts/cleanroom_check.sh
	python3 scripts/golden_gate.py
	bash scripts/verify_claims.sh

release-check:
	bash scripts/release_check.sh --all

bench:
	$(CARGO) run -q -p adytum-cli -- bench --suite smoke --json

coverage:
	bash scripts/coverage.sh --floor 50

jit-consistency:
	bash scripts/jit_consistency.sh target/release/adytum

capi-smoke:
	$(CARGO) build --release -p adytum-capi
	$(CC) examples/capi/smoke.c -Iinclude -Ltarget/release -ladytum -o target/capi_smoke -Wl,-rpath,$(CURDIR)/target/release
	./target/capi_smoke

ci: fmt-check lint test deny cleanroom bench capi-smoke

release:
	$(CARGO) build --release --workspace
	$(CARGO) run -q --release -p adytum-cli -- --version

clean:
	$(CARGO) clean
