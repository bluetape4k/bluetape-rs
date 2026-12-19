# Issue #115 Fory xlang/IDL 후속 평가

기준일: 2026-12-19 KST
Issue: #115 `Apache Fory cross-language serialization adapter 평가`
작업 branch: `feat/issue-115-xlang-idl`
기준 head: `33a889273a22d2d7f23db14fa8c330d17b5abf69`
범위: benchmark-only xlang/IDL evidence와 정확한 blocker materialization

## 결론

- Fory IDL compiler `fory-compiler==1.7.8` wheel을 ephemeral offline venv에서
  실행했다.
- 초기 FDL compile은 `Message fields are always optional; remove the optional
  modifier` 오류로 실패했다. `optional` modifier를 제거한 뒤 Rust·Go·Kotlin·Java·Python
  source generation이 성공했다.
- generated source 25개를 relative path와 SHA-256으로 기록했고 normalized
  combined digest는 `f01cf9447d8350155474d6bde37b38bfc22bca2b326cdce32cb9727818bb7644`다.
- 다섯 언어의 checked-in locked/offline runtime runner와 round-trip harness는
  아직 없으므로 xlang/IDL 600개 metric row는 모두 `BLOCKED`다. compiler 성공을
  cross-language compatibility 성공으로 승격하지 않는다. 실행 시 ambient `PATH`
  toolchain을 probe하지 않고 checked-in runner/compiler receipt만 읽는다.
- Production `crates/serialization`, root facade, default feature graph는
  변경하지 않았다.

## 재현 명령

```bash
python3 -m venv <tmp-venv>
<tmp-venv>/bin/python -m pip install --no-deps --no-index \
  --find-links <wheel-cache> fory-compiler==1.7.8
<tmp-venv>/bin/foryc benchmark/fory-evaluation/schema/fory-fixtures.fdl \
  --lang rust,go,kotlin,java,python \
  --rust_out <run>/rust --go_out <run>/go \
  --kotlin_out <run>/kotlin --java_out <run>/java \
  --python_out <run>/python
cargo run -p fory-evaluation --locked -- run \
  --output <run-dir> --version 0.5.4
```

PyPI wheel SHA-256은 `48fbfcd214ea4d8aa8ea002b94602034c9902d617d82fd4c2d99ca24d01602d1`이며,
compiler와 generated-output evidence는
`benchmark/fory-evaluation/provenance/expected-sources.json` 및
`generated-output-v1.json`에 고정했다.

## Matrix 계약

`evidence-inventory-v1.json`은 다음을 authoritative input으로 고정한다.

- `XlangObject`: 5개 언어 × 5개 producer/consumer 조합 × 6 fixture × 2 operation = 300 rows
- `ForyIdl`: 동일하게 300 rows
- 전체: 600 unique keys
- `encode`는 `raw_fory`, `decode`는 `combined` payload kind
- 누락·중복·unknown key 또는 runner 부재는 전체 mode `BLOCKED`

추가 계약 파일은 `evolution-v1-v2.tsv` 48행, `reference-vectors.tsv` 12행,
`malformed-vectors.tsv` 32행, `security-probes.tsv` 5행이다. Rust harness는
inventory를 확장하고 상태·canonical `row_key`·blocker·재현 command·source 및
evidence SHA-256을 함께 CSV/manifest/report로 기록한다.

## P1 수리 결과

PR #150의 이전 Step 7-R에서 지적된 두 P1을 수리하기 위해 다음 계약을
추가했다.

- `benchmark/evidence.json`은 `evidence-v1` canonical JSON object이며 600개
  metric row와 373개 non-metric gate row의 합집합인 973개 `rows`/`sources`를
  기록한다.
- metric/non-metric pointer는 RFC 6901 escape 후 uppercase `%HH` URI fragment로
  만들고, evidence object digest는 ASCII key sort·UTF-8·whitespace/LF 없음의
  canonical bytes에서 계산한다. mutation read-back은 pointer, object, digest,
  source status/code/command/stream digest를 함께 검사한다.
- evolution TSV의 schema hash는 실제 `fory-fixtures.fdl`과 새
  `fory-fixtures-v2.fdl` bytes에 대해 검증하며, malformed TSV는 32개 전체
  tuple을 순서까지 exact-equal로 검증한다. 따라서 category·first-failure·
  precedence·outcome을 바꾼 shape-preserving mutation도 거부된다.
- matrix manifest는 `expected_evidence_keys`, `observed_evidence_keys`,
  `evidence_rows=373`, evidence document digest를 함께 read-back한다.

수리 범위는 여전히 benchmark-only이며, 실제 언어 runner가 provision되기 전에는
모든 metric/non-metric 결과가 typed `BLOCKED`로 유지된다.

## 현재 blocker

checked-in runner descriptor에는 Rust/Go/Kotlin/Java/Python runner가 모두
`not-provisioned`로 기록되어 있고, locked/offline dependency cache와
실행 파일 digest도 없습니다. 따라서 다음 단계는 각 언어 runner의
lockfile·runtime hash·generated registration·payload round-trip을 추가하고,
같은 inventory를 재실행하는 것입니다. `foryc`는 현재 PATH에서 실행하지 않고,
checked-in compile receipt와 generated-output digest로만 확인합니다.

공식 참고:

- [Apache Fory compiler getting started](https://fory.apache.org/docs/compiler/getting-started/)
- [Apache Fory compiler CLI](https://fory.apache.org/docs/compiler/cli/)
- [Apache Fory schema IDL](https://fory.apache.org/docs/compiler/schema-idl/)
- [Apache Fory Rust configuration](https://fory.apache.org/docs/object-serialization/rust/configuration/)
- [fory-compiler 1.7.8 metadata](https://pypi.org/project/fory-compiler/1.7.8/)

이 결과는 production adapter 채택이나 Issue #115 전체 완료를 뜻하지 않는다.
