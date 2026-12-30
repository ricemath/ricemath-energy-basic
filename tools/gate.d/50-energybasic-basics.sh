# Small rules of the repository, then the parts list and the pkg-config file of the C library.
step "Basics: the check tool tests itself, then checks the repository"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
CAPI_NAME=ricemath_energy_basic_capi
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-energy-basic-capi "$BASICS_TMP/capi.cdx.json"
test -s "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp "target/release/lib${CAPI_NAME}.so" "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" "$CAPI_NAME"
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" gcc -std=c99 capi/examples/example.c \
    $(PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs "$CAPI_NAME") \
    -o "$BASICS_TMP/example"
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/example" > /dev/null
