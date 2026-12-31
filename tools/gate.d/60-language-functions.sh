# Each language has each function of the C header, or a reason or a gap line; the C library exports the header names.
step "Language parity: the tool tests itself, then checks the languages and the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_energy_basic_capi.so
