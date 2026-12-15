# ARA 815 — Apresentações
.PHONY: build test demo gerar analisar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara815 demo

gerar: build
	./bin/ara815 gerar exemplo/roteiro.md /tmp/apresentacao-815.html

analisar: build
	./bin/ara815 analisar exemplo/roteiro.md

serve: build
	./bin/ara815 serve

grafico: build
	./bin/ara815 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara815 grafico /tmp/grafico-815.svg
	diff assets/grafico.svg /tmp/grafico-815.svg

clean:
	cargo clean
