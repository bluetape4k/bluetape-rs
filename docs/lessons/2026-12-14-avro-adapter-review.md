# Avro adapter Step 6-R에서 얻은 교훈

날짜: 2026-12-14 KST
범위: 이슈 #117, `bluetape-rs-serialization` schema-first Avro adapter

## 맥락

0.5.3 milestone은 cache-first serialization contract 위에 caller가 writer/reader
schema를 고정하는 Avro adapter를 추가한다. 구현은 OCF payload, schema evolution,
Null/Deflate codec, typed error와 six-fixture benchmark를 함께 다뤄야 했다.

## 결정과 결과

- `apache-avro 0.21.0`을 Rust 1.85 호환성과 `Writer`/`Reader`/schema
  compatibility API의 로컬 근거로 선택했다.
- `AvroSerializer<Writer, Reader>`에 schema와 trust/metadata boundary를 고정하고,
  registry·dynamic discovery·fallback은 caller와 후속 이슈의 책임으로 남겼다.
- OCF writer schema, one-datum contract, metadata-first validation, payload-free
  errors를 테스트로 고정했다.
- benchmark setup cost를 encode/decode loop에서 분리해 local observation으로
  보존했다.

## 예상 밖의 문제

독립 `code-reviewer`와 verifier lane은 구현을 읽기 전에
`codex-code-mode-host: host executable was not found`로 종료됐다. 이를 PASS로
간주하지 않고 receipt에 stall·probe·interrupt·block 순서를 기록한 뒤, 현재
worktree를 main session에서 직접 7-Tier 검토했다. 따라서 inline verdict는 독립
attestation이 아니다.

## 재발 방지 규칙

1. native lane을 시작하기 전에 lane lifecycle receipt를 만들고, host 실패는
   startup ACK 부재와 실제 도구 결과로 남긴다.
2. 독립 reviewer가 unavailable이면 retry를 반복하지 말고 bounded recovery 뒤
   inline report에 범위, P0/P1, 독립성 한계를 명시한다.
3. Avro benchmark raw artifact의 `repository_commit`은 구현 커밋 이후 다시
   생성해 artifact와 소스 HEAD를 일치시킨다.
4. release 전에 version promotion과 crates.io metadata를 workspace 전체에서
   별도로 검증한다. 현재 0.5.3 구현 커밋은 아직 0.5.1 package version을
   유지한다.

## 검증 근거

- `docs/review/2026-12-14-issue-117-avro-adapter-step6-inline-review.md`
- 구현 기준 commit `91ce3033680a08b7a78193b556fd59a19d06b400`
- Avro focused/root/workspace test, clippy, Rustdoc warnings-denied, fmt,
  `git diff --check`, feature graph read-back
- `docs/benchmark/serialization-0.5.3-rust.{csv,md}`와 raw provenance artifact

## SPW writer DoD

| 항목 | 결과 | 근거 |
|---|---|---|
| SPW-01 audience·purpose·evidence | PASS | 후속 adapter 작성자와 release maintainer를 독자로 지정하고 #117·receipt·검토 artifact를 근거로 고정 |
| SPW-02 lesson contract | PASS | 맥락, 결정, 결과, 예상 밖의 문제, 검증, 재발 방지 guard를 분리 |
| SPW-03 Korean technical register | PASS | KO-01~KO-07 pass, API·host 오류·명령·버전 토큰 보존 |
| SPW-04 traceability | PASS | dependency 선택·lane blocker·benchmark provenance를 각 결과와 연결 |
| SPW-05 read-back | PASS | Markdown headings, tables, commands, uncertainty boundary를 최종 확인 |
