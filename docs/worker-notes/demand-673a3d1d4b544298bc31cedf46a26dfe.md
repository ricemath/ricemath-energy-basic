I inspected the platform workflow and all top-level Rust integration test files in capi/tests/.
Three tests invoke host tools (C/C++ compilers or readelf): page_examples.rs, soname.rs, and uncertain_header.rs.
I will exclude those three from emulated with explicit reasons and list the remaining targets in its cross test command.
Next I am updating coverage to validate every job independently, then I will run the focused Rust test and lint.
