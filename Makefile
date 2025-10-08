.PHONY: cp-pkg
cp-pkg:
	cp ./rust/pkg/small_data.js ./react/src/wasm/small_data.js
	cp ./rust/pkg/small_data_bg.wasm ./react/src/wasm/small_data_bg.wasm

.PHONY: build-rs
build-rs:
	cd rust && RUSTFLAGS='--cfg getrandom_backend="wasm_js"' wasm-pack build --target web --features "rustpython-vm/custom"
