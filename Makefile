.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2095 demo
serve: build
	./bin/ara2095 serve
grafico: build
	./bin/ara2095 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2095 grafico /tmp/ara2095-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2095-grafico-check.svg
	./bin/ara2095 demo > /dev/null
	./bin/ara2095 evaluate exemplo/especimes.json > /dev/null
clean:
	cargo clean
