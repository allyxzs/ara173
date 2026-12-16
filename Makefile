# ARA 173 — Atendimento Humanizado
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara173 demo

serve: build
	./bin/ara173 serve

grafico: build
	./bin/ara173 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara173 grafico /tmp/ara173-grafico-check.svg
	diff assets/grafico.svg /tmp/ara173-grafico-check.svg
	./bin/ara173 demo > /dev/null
	./bin/ara173 avaliar exemplo/atendimento-exemplo.json > /dev/null

clean:
	cargo clean
