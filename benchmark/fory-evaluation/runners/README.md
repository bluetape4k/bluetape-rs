# Fory cross-language runner contract

This directory documents the benchmark-only runner boundary. It does not add
Fory to a production crate or claim cross-language compatibility from the Rust
probe alone.

The required runtime pins are:

- Rust: `fory = "=1.7.8"`
- Go: `github.com/apache/fory/go/fory@v1.7.8`
- Java: `org.apache.fory:fory-core:1.7.8`
- Kotlin: `org.apache.fory:fory-kotlin:1.7.8`
- Python: `pyfory==1.7.8`
- IDL compiler: `fory-compiler==1.7.8`

Every runner must use the checked-in FDL, `xlang=true`, explicit generated
registration, offline dependency resolution, and a payload-file exchange. A
runner is not eligible for a PASS row until its lock/cache, executable or
runtime hash, generated-source hash, version command, and canonical-value
round-trip are read back.

The current generation has a compiler-verified five-language source bundle,
but no checked-in locked runner implementation. The harness therefore emits
the complete 600-row xlang/IDL inventory as `BLOCKED` rather than mixing a
partial result with a success claim.
