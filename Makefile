# Adytum developer entry points. Every recipe is also run by CI.
CARGO ?= cargo

.PHONY: all fmt fmt-check lint test deny cleanroom release-check bench bench-gate capi-smoke coverage jit-consistency probes ci release clean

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

bench-gate:
	$(CARGO) build -q --release -p adytum-cli
	python3 scripts/bench_gate.py --binary target/release/adytum --threshold 1.0
	python3 scripts/bench_gate.py --suite big --baseline bench/big_baseline.json --binary target/release/adytum --threshold 1.0 --noise-floor 0.1

coverage:
	bash scripts/coverage.sh --fail-under-lines 70

jit-consistency:
	bash scripts/jit_consistency.sh target/release/adytum

probes:
	$(CARGO) build -q --release -p adytum-cli
	bash scripts/independent_probes.sh --ci

usability_gate:
	bash scripts/usability_gate.sh

panic-scan:
	bash scripts/panic_scan.sh

doc_claims_check:
	bash scripts/doc_claims_check.sh

capi-smoke:
	$(CARGO) build --release -p adytum-capi
	$(CC) examples/capi/smoke.c -Iinclude -Ltarget/release -ladytum -o target/capi_smoke -Wl,-rpath,$(CURDIR)/target/release
	./target/capi_smoke

ci: fmt-check lint test deny cleanroom bench bench-gate capi-smoke probes usability_gate panic-scan doc_claims_check

release:
	$(CARGO) build --release --workspace
	$(CARGO) run -q --release -p adytum-cli -- --version

clean:
	$(CARGO) clean
