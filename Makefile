# Adytum developer entry points. Every recipe is also run by CI.
CARGO ?= cargo

.PHONY: all fmt fmt-check lint test deny bench ci release clean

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

bench:
	$(CARGO) run -q -p adytum-cli -- bench --suite smoke --json

ci: fmt-check lint test deny bench

release:
	$(CARGO) build --release --workspace
	$(CARGO) run -q --release -p adytum-cli -- --version

clean:
	$(CARGO) clean
