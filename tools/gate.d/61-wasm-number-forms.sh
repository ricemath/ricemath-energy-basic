# Check the JavaScript forms against the table and built module.
step "JavaScript number forms"
node wasm/tests/number-forms.mjs target/wasm/ricemath_energy_basic_wasm.wasm
