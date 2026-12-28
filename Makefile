.DEFAULT_GOAL := help
.PHONY: help run build release test lint fmt check deny bundle icon screenshots bump clean

help: ## Show this help
	@awk -F ':.*## ' '/^[a-z-]+:.*## / {printf "  %-11s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

run: ## Run the app; pass arguments with ARGS="samples/launch-plan.json"
	cargo run -- $(ARGS)

build: ## Debug build
	cargo build

release: ## Optimized build
	cargo build --release

test: ## Run all tests
	cargo test --workspace

lint: ## Clippy with warnings as errors
	cargo clippy --workspace --all-targets -- -D warnings

fmt: ## Format the code
	cargo fmt --all

check: ## What CI checks: format, Clippy and tests
	cargo fmt --all --check
	$(MAKE) lint test

deny: ## Check dependencies; needs cargo install cargo-deny
	cargo deny check

bundle: ## Build the macOS app into target/
	cargo xtask bundle --release

icon: ## Redraw the app icon
	python3 tools/gen_app_icon.py

screenshots: ## Take pictures of every page into target/screenshots, and of some into docs
	mkdir -p target/screenshots docs/screenshots
	APP_SCREENSHOTS="$(CURDIR)/target/screenshots" cargo test --bins screenshots
	cd target/screenshots && cp checklist-dark.png checklist-light.png controls-light.png feedback-dark.png palette.png text-dark.png "$(CURDIR)/docs/screenshots"

bump: ## Increase the version; LEVEL=patch|minor|major
	cargo xtask bump-version $(or $(LEVEL),patch)

clean: ## Remove build output
	cargo clean
