# ARA 907 — Visão Computacional
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara907 demo

grafico: build
	./bin/ara907 grafico assets/grafico.svg

serve: build
	./bin/ara907 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara907 grafico /tmp/grafico-907.svg
	diff assets/grafico.svg /tmp/grafico-907.svg

clean:
	cargo clean
