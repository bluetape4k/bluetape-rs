# Fory 다언어 runner 계약

이 디렉터리는 benchmark 전용 runner 경계를 설명합니다. Production crate에
Fory를 추가하지 않으며 Rust probe만으로 cross-language 호환성을 주장하지
않습니다.

필수 runtime pin은 다음과 같습니다.

- Rust: `fory = "=1.7.8"`
- Go: `github.com/apache/fory/go/fory@v1.7.8`
- Java: `org.apache.fory:fory-core:1.7.8`
- Kotlin: `org.apache.fory:fory-kotlin:1.7.8`
- Python: `pyfory==1.7.8`
- IDL compiler: `fory-compiler==1.7.8`

각 runner는 checked-in FDL, `xlang=true`, 명시적 generated registration,
offline dependency resolution, payload-file exchange를 사용해야 합니다. lock/cache,
실행 파일 또는 runtime hash, generated-source hash, version command,
canonical-value round-trip을 read-back하기 전에는 PASS row가 될 수 없습니다.

현재 generation은 다섯 언어 source bundle까지 compiler로 확인했지만,
checked-in locked runner 구현은 아직 없습니다. 따라서 harness는 partial result를
성공으로 섞지 않고 xlang/IDL 전체 600개 inventory를 `BLOCKED`로 기록합니다.
