.PHONY: build test lint fmt check brand

build:
	cargo build --release --bin dq --bin ddq

test:
	cargo test --workspace --locked

lint:
	cargo clippy --workspace --all-targets --locked -- -D warnings

fmt:
	cargo fmt --all

check:
	cargo fmt --all --check
	$(MAKE) lint test

brand:
	tools/brand/render.sh
