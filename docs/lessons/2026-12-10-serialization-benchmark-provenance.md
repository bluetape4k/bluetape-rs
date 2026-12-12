# Serialization benchmark provenance를 실행 계약으로 고정하기

## 배경

Issue #118은 `0.5.0` Postcard 기준선과 후속 cross-format report가 같은
fixture를 사용하도록 요구한다. 첫 구현은 fixture ID, 종류, 크기, 반복 횟수만
manifest에 기록하고 실제 값은 Rust private constructor에 두었다. 실행 환경
metadata와 재현 명령도 성공 artifact를 만들 수 있는 수준으로만 처리했다.

## 발견한 문제

독립 Step 6-R 코드 리뷰에서 세 가지 재현성 결함을 확인했다.

1. manifest만으로는 다른 adapter가 동일 payload를 재구성할 수 없었고, 실행
   fixture와 manifest의 일치 여부를 검증하지 않았다.
2. `git`, `rustc`, `cargo`가 없거나 실패해도 `unavailable`을 기록하고 benchmark를
   성공시켜 provenance가 불완전한 기준선을 만들 수 있었다.
3. output path를 공백으로 구분해 기록해 공백이 있는 경로의 재실행 명령이
   깨졌다. 검증기 리뷰는 CPU model도 별도 machine 조건으로 보존해야 한다고
   지적했다.

## 결정

- `docs/benchmark/serialization-fixtures.tsv`를 repository-neutral canonical
  source로 만들고, manifest에 source 경로와 fixture별 `fnv1a64` checksum을
  기록한다. Rust harness는 이 source에서 typed fixture를 구성하고 checksum과
  metadata를 회귀 테스트한다.
- 필수 provenance 명령은 artifact를 쓰기 전에 성공해야 한다. `sysctl` 또는
  `lscpu`에서 CPU model을 수집하지 못해도 실행을 성공시키지 않는다.
- report command는 shell-safe quoting을 적용하고, 공백·따옴표 경로를 테스트한다.
- benchmark 결과는 `publish = false` 실행 crate의 local 기준선으로만 취급하며
  production default, cross-language 호환성, correctness/security/schema
  evolution을 주장하지 않는다.

## 검증 근거

- canonical TSV 6개 fixture와 manifest checksum 6/6 일치
- CSV 12행(6 fixture × encode/decode), raw CSV parity와 metric 산식 12/12 통과
- raw/report에 source commit, `rustc`, `cargo`, `platform`, CPU model, command,
  timestamp, fixture manifest/source를 기록
- `PATH=/nonexistent` provenance smoke test가 non-zero로 실패하고 artifact를
  만들지 않음
- 공백 경로 실행에서 shell-quoted command와 세 artifact 생성을 확인
- workspace `cargo test --workspace --all-features --locked`, `clippy -D warnings`,
  `RUSTDOCFLAGS='-D warnings' cargo doc` 통과

## 다음 작업의 guard

새 serialization adapter는 benchmark 행을 추가하기 전에 canonical fixture
source와 manifest checksum을 검증해야 한다. machine/toolchain/fixture/command가
달라지면 기존 raw/report를 덮어쓰지 말고 별도 artifact를 보존한다. provenance가
불완전한 실행은 성능 비교 자료로 승격하지 않는다.

## SPW writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | 유지보수자와 후속 adapter 작성자를 독자로 지정하고 Issue #118, manifest, source/review findings를 원본으로 사용 |
| SPW-02 lesson contract | PASS | 배경·실패 가정·결정·검증·재발 방지 guard를 분리 |
| SPW-03 Korean technical register | PASS | 자연스러움 checklist와 동일 용어(`canonical source`, `provenance`, `기준선`) 적용 |
| SPW-04 traceability | PASS | a82f0a9의 findings를 4f5da95/319b241의 수정·검증으로 연결 |
| SPW-05 read-back | PASS | 최종 Markdown을 다시 읽고 commands, identifiers, 숫자, 불확실성 경계를 확인 |

새 lesson은 이 issue에서 실제로 발생한 fixture/provenance 재현성 결함을
기록하므로 CG-09에서 N/A로 처리하지 않는다. GNO canonical indexing은
integration 이후 CG-18에서 수행한다.
