.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1543 demo
grafico: build
	./bin/ara1543 grafico assets/grafico.svg
serve: build
	./bin/ara1543 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1543 grafico /tmp/ara1543-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1543-grafico-check.svg
	./bin/ara1543 demo > /dev/null
	./bin/ara1543 plan exemplo/notebook.json > /dev/null
clean:
	cargo clean
