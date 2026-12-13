# Issue #116 설계 Step 2-R 통합 리뷰

검토일: 2026-12-13  
검토 대상: `docs/superpowers/specs/2026-12-13-protobuf-serialization-adapter-design.md`  
검토 기준 spec head: `d01ce5df9f02dfc4629a1c41602a3b40c2fa8f83`
원본 receipt run: `20261213T041209Z-f32a5137` (sequence 4 contract mismatch로
quarantine 보존)

복구 receipt run: `20261213T091603Z-82380f2b`
복구 receipt pre-integration checksum: `18a6069bd62195bc6d9a8052f60fb831f4ebcd6eac7ca0e7a5a11ddf9fe4bce5`
복구 receipt 최종 checksum: `8db9fb0f6e4effe70c671df3c0274e82439d870b3df64206f4e8791c13d178a8`

## 초기 통합 verdict

**BLOCKED / P0=0, P1=3, P2=14, P3=0**

여섯 관점 검토는 모두 수행되었고 Ops 관점은 workflow가 정한 inline fallback으로
대체되어 exact-head tracked report를 남겼다. 그러나 현재 설계에는 다음 세 가지
P1 차단이 남아 있어 Step 2-R PASS, Step 3 계획 착수, 구현 착수로 진행할 수 없다.

1. 기존 공통 Serde trait bound 제거가 generic caller의 source compatibility를
   깨뜨리는데 문서가 이를 additive 변경으로 분류한다.
2. 16 MiB byte cap만으로 decoded allocation/CPU/depth가 제한된다고 오해할 수
   있어 untrusted input 경계와 resource contract를 명시해야 한다.
3. #118의 여섯 canonical fixture가 Protobuf message/schema/value로 어떻게
   대응되는지 고정되지 않아 동일 조건 benchmark를 재현할 수 없다.

이 통합 보고서는 발견사항과 수리 요구를 기록하는 단계이며, 승인된 설계 문서를
수정하기 전의 결과다. P1 수리안은 public API boundary, 신뢰 경계, benchmark
fixture 계약을 바꾸므로 사용자 재승인을 요구했고, 사용자가 승인했다.

## 승인된 수리 적용 상태

사용자 재승인 후 다음 수리를 spec에 적용했다. 현재는 문서 diff에 대한
재검토 전이므로 최종 Step 2-R PASS로 간주하지 않는다.

| finding | 적용 내용 | 확인할 영향 lane |
|---|---|---|
| API-01 | 기존 Serde trait contract를 유지하고 `serialize_message`/`deserialize_message` adapter-specific inherent method로 경계를 고정 | API, User |
| SEC-01 | 16 MiB를 pre-parser byte cap으로 한정하고 trusted/internal 또는 caller-bounded input, prost 기본 recursion limit, outer resource budget을 명시 | Security |
| PERF-01 | #118 여섯 fixture의 message/value/presence 매핑과 checked-in derive provenance를 고정 | Performance |
| STAB/SEC/USER/OPS P2 | 구조적 truncation, unknown-field drop, exact Any URL/static error, Rustdoc setup, cold/warm command, rollout/artifact task를 명시 | Stability, Security, User, Performance, Ops |

현재 상태: **Step 2-R PASS / 영향 lane inline 재검토 완료 / main integration 및 receipt closeout 완료**.

## 관점별 결과

| 관점 | receipt 상태 | 결과 | 근거 |
|---|---|---|---|
| Stability | rerun inline resolved | P0=0, P1=0, P2=0 | `issue-116-2r-stability-inline-result.json`; sequence 51→65 |
| Security | rerun inline resolved | P0=0, P1=0, P2=0 | `issue-116-2r-security-inline-result.json`; sequence 50→60 |
| Performance | rerun inline resolved | P0=0, P1=0, P2=0 | `issue-116-2r-performance-inline-result.json`; sequence 53→75 |
| Developer/API | rerun inline resolved | P0=0, P1=0, P2=0 | `issue-116-2r-api-inline-result.json`; sequence 52→70 |
| User/Caller | rerun inline resolved | P0=0, P1=0, P2=0 | `issue-116-2r-user-inline-result.json`; sequence 54→80 |
| Ops | rerun inline completed | P0=0, P1=0, P2=0 | `issue-116-2r-ops-rerun-result.json`; sequence 81→83 |

초기 run의 native lane evidence는 보존되어 있고, 승인된 수리 후 rerun에서는
native code-mode host가 없어 API/Security/Performance/Stability/User lane을
inline fallback으로 해소했다. 따라서 아래 rerun 결과는 exact-head 문서를
직접 읽은 main-session 검토이며, 독립 reviewer의 rerun attestation으로
과장하지 않는다. Ops는 workflow가 허용한 inline lane으로 직접 완료했다.

## 최종 통합 verdict

**PASS — P0=0, P1=0, P2=0, P3=0**

승인된 수리와 추가 read-back 계약은 다섯 영향 관점과 Ops 관점의 rerun에서
모두 반영된 것으로 확인되었다. 기존 공통 Serde trait bound는 보존되고,
Protobuf 전용 method 경계, 16 MiB의 pre-parser 한정, prost recursion/resource
계약, exact Any URL/static error, 여섯 fixture mapping, feature별 benchmark,
rollout 및 artifact provenance가 exact head `037e6c926f8029a232858460aaf5d0926487e17a`에
존재한다. 구현 단계의 cargo/test/benchmark 결과는 Step 3 이후 별도 검증
게이트이며, 이 설계 review의 PASS를 구현 완료로 해석하지 않는다.

## 정규화된 findings

| ID | 우선순위 | 증거 범위 | 필수 수리 | 재검토 |
|---|---|---|---|---|
| API-01 | P1 | spec §`공통 trait contract 확장`, §`기존 trait 사용자 migration`, §`거부한 대안` | `Serializer<T>`/`Deserializer<T>`/`BinarySerializer<T>`의 Serde super-bound를 제거하면 기존 generic caller가 trait-implied bound에 의존하던 source compatibility가 깨진다. 0.5.2 범위에서는 기존 trait를 유지하고 Protobuf 전용 adapter API/trait 경계를 추가하거나, source break와 semver·migration 정책을 명시적으로 승인해야 한다. 현재 “additive” 주장은 철회한다. | API + User + main integration |
| SEC-01 | P1 | spec §`ProtobufSerializer<T>`, §`오류와 신뢰 경계`, §`failure mode` | 16 MiB는 parser 전 byte cap일 뿐 decoded allocation, CPU, field amplification, nesting depth의 hard bound가 아니다. API를 trusted/internal 또는 caller-managed bounded framing으로 명시하고 safe-default처럼 읽히는 표현을 제거한다. `prost` default recursion limit을 유지하고 `no-recursion-limit`을 켜지 않으며, adapter가 depth budget을 제공하지 않는다는 사실과 caller의 outer auth/size/time/depth budget 책임을 적는다. | Security + main integration, 이후 executor/verifier |
| PERF-01 | P1 | spec §`#118 benchmark`, §`compatibility fixture`; issue #118 six fixture IDs | 한 개 `AccountProfile` fixture만으로 six-row comparison을 설명할 수 없다. 여섯 canonical fixture 각각에 message type, field presence, deterministic values, wire/checksum provenance를 고정하고, manual checked-in generated-style fixture인지 codegen인지 명시한다. 그렇지 않으면 benchmark claim을 AccountProfile 단일 fixture로 축소한다. | Performance + main integration, 이후 executor/verifier |
| STAB-01 | P2 | spec 목표/acceptance 및 §`compatibility fixture` | “truncated”를 unfinished varint/length-delimited 구조적 불완전 입력으로 좁힌다. field-boundary prefix와 omitted optional/default field는 유효할 수 있음을 테스트로 고정한다. | Stability |
| STAB-02 | P2 | spec §`호환성, schema 변경, 롤백` 및 fixture | prost 기본 unknown-field 동작(읽을 때 skip, re-encode 시 보존하지 않음)을 명시하고 fixture assertion과 rollout 결과를 고정한다. unknown preservation을 application policy라는 말만으로 남기지 않는다. | Stability |
| SEC-02 | P2 | `prost_types::Any::to_msg`/`TypeUrl` source | `to_msg`가 scheme/authority가 아닌 fully-qualified name만 비교할 수 있음을 문서화하거나, decode 전에 `any.type_url == T::type_url()` exact allowlist를 적용한다. | Security |
| SEC-03 | P2 | `prost::DecodeError` Display/Debug/source | raw `DecodeError`를 그대로 source chain에 노출하지 말고 static `MalformedInput` 또는 URL/입력값을 제거한 redacted adapter failure로 매핑한다. Display/Debug/source에 payload·URL이 없는 테스트를 추가한다. | Security |
| PERF-02 | P2 | spec §`#118 benchmark`, Any API | `prost-any`의 inner/outer encode/decode와 URL allocation 비용은 기본 비교표에서 제외한다고 명시하거나 별도 diagnostic row로 기록한다. 일반 Protobuf와 Any를 같은 비용으로 해석하지 않는다. | Performance |
| PERF-03 | P2 | spec §`encode/decode`, benchmark | adapter benchmark가 metadata envelope 검증·생성 비용을 포함한다는 의도를 명시한다. raw `Message::decode` comparator는 이번 issue 범위 밖으로 고정한다. | Performance |
| PERF-04 | P2 | spec setup-cost 항목 | cold/warm의 clean target reset, `--release`, focused package, 3 cold+3 warm 관측과 median/raw aggregation, toolchain/platform/CPU, codegen/manual provenance를 명령과 함께 고정한다. | Performance + Ops |
| PERF-05 | P2 | issue #118 largest fixture 및 allocation 항목 | 현재 matrix가 small/medium payload에 한정됨을 명시하고 16 MiB는 negative policy test로만 사용한다. allocation instrumentation 부재를 결과에 기록한다. | Performance |
| USER-01 | P2 | spec §`feature와 dependency layout`, §`ProtobufAnySerializer<T>` | direct `prost` dependency와 `#[derive(prost::Message)]` 예제를 compile-ready로 추가하고, Any는 `enable_type_names()` 또는 manual `prost::Name` 경로를 보여준다. | User |
| USER-02 | P2 | spec 오류 표와 Any decode | Any URL mismatch의 error category를 하나로 고정한다. 권장값은 payload-free `SerializationError::MalformedInput`과 static reason `protobuf Any type URL mismatch`다. “MalformedInput 또는 adapter failure” 양자택일 표현을 제거한다. | User + Security |
| USER-03 | P2 | spec §`오류와 신뢰 경계` | `prost` default recursion behavior와 `no-recursion-limit` 비활성 상태, adapter에 configurable depth budget이 없다는 점, caller outer enforcement 책임을 명시한다. | User + Security |
| OPS-01 | P2 | Ops inline §`#118 benchmark`, §`DoD` | Step 3 계획에 artifact owner, source commit, checksum read-back과 commit 여부를 exact task로 고정한다. | Ops |
| OPS-02 | P2 | Ops inline §`호환성, schema 변경, 롤백` | writer 전환 → 검증된 reader 전환 → cache miss/rebuild → rollback trigger 순서를 운영 절차로 명시한다. | Ops |
| OPS-03 | P2 | Ops inline §`DoD`, repository docs policy | README/README.ko.md/crate README/Rustdoc/WIP/CHANGELOG의 변경 여부를 파일 단위 task로 연결하고 `git diff --check`와 reader-facing parity를 검증한다. | Ops |

## 승인 전 수리 방향

현재 0.5.2 안정 릴리스 라인에서 가장 보수적인 선택은 기존 공통 trait의
Serde 계약을 유지하는 것이다. 그러면 기존 generic caller의 source break를
피하면서 Protobuf는 `prost::Message` 전용 adapter method 또는 별도
message-specific trait 경계를 통해 제공할 수 있다. 이 선택은 기존
`BinarySerializer<T>` blanket이 Protobuf까지 자동 확장되지 않는다는 점을
문서화하고, `SerializedPayload`, metadata policy, error contract는 그대로
공유하는 방식이다.

대안은 공통 trait bound 완화를 실제 source break로 분류하고 major-version
또는 별도 migration release로 미루는 것이다. 어느 쪽도 현재 승인된 문서의
“additive contract 확장”과 같지 않으므로 사용자 선택 없이 spec을 수정하지
않는다.

## SPW self-check

| SPW gate | 통합 상태 | evidence |
|---|---|---|
| SPW-01 문제·사용자·범위 | 완료 | 승인된 spec §`문제와 목표`, Issue #116 |
| SPW-02 기준선·source ledger | 완료 | 승인된 spec §`저장소 기준선과 조사 근거`, live issue/registry/prost source |
| SPW-03 선택지·trade-off·거부안 | 완료 | 승인된 spec §`후보 비교`, §`거부한 대안`; API-01이 기존 거부안 재검토를 요구 |
| SPW-04 API·보안·호환성·실패 | 완료 | inline rerun sequence 59/60/64/65/69/70/79/80 및 exact-head spec |
| SPW-05 테스트·benchmark·DoD | 완료 | inline rerun sequence 74/75/83, six-fixture mapping, feature별 cold/warm 명령, artifact/read-back task |

## Receipt evidence

- 원본 review lane과 복구 run의 이전 evidence는 immutable하게 보존되며,
  승인된 수리 후 rerun lane은 sequence 37–83에 기록되었다.
- Ops lane은 sequence 39 `agent_interrupted`, sequence 40 `lane_failed`,
  sequence 41 `candidate_validated`/inline resolve로 recovery provenance를
  남겼다. inline report digest는
  `02319120565e8d68a8671b74577c68e1de8cbc7125ead9310743e3291b6b935b`다.
- rerun 실패 lane은 security 50, stability 51, API 52, performance 53,
  user 55에서 native host 부재를 기록했고, 각 resolution child와
  `lane-resolve`가 60/65/70/75/80에서 완료되었다.
- main-integration lane은 복구 receipt sequence 84에서 완료되었고,
  `integrated-2r` check는 85, component evidence는 86, main verification과
  run completion은 87에서 기록되었다. 최종 receipt checksum은
  `8db9fb0f6e4effe70c671df3c0274e82439d870b3df64206f4e8791c13d178a8`이다.
- 원본 receipt는 sequence 4의 `event contract mismatch`로 진단되었고,
  `quarantine/20261213T041209Z-f32a5137-3bf9b219b852c32a526639827548e683a28ed2ab9e6a3c4719634bd234564579.receipt.jsonl`
  에 hash `3bf9b219b852c32a526639827548e683a28ed2ab9e6a3c4719634bd234564579`로
  보존되었다. 복구 run은 이 provenance를 가진 별도 receipt다.

## 다음 gate

Step 2-R은 exact-head read-back, `integrated-2r` check, component evidence와
main verification까지 완료되어 닫혔다. 다음 gate는 Step 3 계획이며,
구현·PR·merge·release 작업은 각 후속 workflow gate와 사용자 승인 없이는
시작하지 않는다.
