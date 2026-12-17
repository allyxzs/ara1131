.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1131 demo
serve: build
	./bin/ara1131 serve
grafico: build
	./bin/ara1131 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1131 grafico /tmp/ara1131-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1131-grafico-check.svg
	./bin/ara1131 demo > /dev/null
	./bin/ara1131 assess exemplo/estacao.json > /dev/null
clean:
	cargo clean
