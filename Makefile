.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1535 demo
serve: build
	./bin/ara1535 serve
grafico: build
	./bin/ara1535 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1535 grafico /tmp/ara1535-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1535-grafico-check.svg
	./bin/ara1535 demo > /dev/null
	./bin/ara1535 analyze exemplo/input.json > /dev/null
clean:
	cargo clean
