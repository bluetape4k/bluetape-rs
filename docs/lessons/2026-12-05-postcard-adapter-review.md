# 교훈: Postcard adapter의 경계와 pre-PR 증거

날짜: 2026-12-05
범위: 이슈 #111, `bluetape-rs-serialization`의 Postcard binary adapter

## 발견된 판단 오류와 근거

- **최종 payload 크기 제한을 전체 resource budget으로 오해할 위험:**
  `postcard::to_allocvec`가 반환한 최종 벡터만 16 MiB 검사 대상으로 삼으므로,
  중간 할당, custom `Serialize`의 CPU/메모리 사용량, decode 할당, nesting depth를
  제한하지 않는다. Step 6-R에서 이 경계를 Rustdoc, README, review artifact에
  반복해 명시했다.
- **독립 reviewer 실행을 검토 완료로 오인할 위험:**
  `code-reviewer`, `verifier`, 보안 lane과 retry가 모두
  `codex-code-mode-host: host executable was not found`로 셸 실행 전에 종료됐다.
  host hydrate 후에도 복구되지 않아, 독립 attestation이 아니라 blocker provenance를
  보존한 inline fallback review로 판정했다.
- **feature-off 계약을 positive test만으로 놓칠 위험:**
  `PostcardSerializer` export가 `postcard` feature 없이 사라지는지 별도 negative
  compile probe로 확인해야 한다. 이 probe는 의도된 `rc=101`과 unresolved import를
  증거로 남긴다.

## 재발 방지 규칙

1. binary adapter의 size limit을 문서화할 때는 검사 시점과 제한하지 않는 resource
   차원을 함께 적고, untrusted input의 outer budget을 별도 계약으로 둔다.
2. native review lane이 실행되지 않으면 host 오류, retry, 복구 시도를 보존한 뒤
   inline fallback을 명시적으로 표시한다. 독립 reviewer PASS로 바꾸지 않는다.
3. feature-gated public API는 feature-on positive test와 feature-off negative probe를
   모두 pre-PR 증거에 포함한다.
4. cache-first binary adapter는 metadata-first decode, trailing-byte 거부,
   malformed input의 payload-free error, cache miss 시 evict/rebuild/alert 정책을
   하나의 검토 목록으로 반복 확인한다.

## 적용한 검증

- Step 6-R 7-Tier inline fallback: `docs/superpowers/reviews/2026-12-05-issue-111-binary-adapter-implementation-review.md`
- targeted/workspace test, clippy, Rustdoc warnings-denied, `git diff --check`
- feature-off negative probe와 `cargo tree -e features` dependency boundary read-back

## 남은 운영 메모

`cargo-llvm-cov`가 로컬에 설치되지 않아 coverage 수치는 수집하지 못했다. CI의
coverage job과 별개로, 다음 로컬 pre-PR 환경에서는 해당 도구 설치 여부를 먼저
확인하고 coverage evidence를 추가한다. 이 작업의 PR, Step 7-R, merge, canonical
GNO indexing은 아직 수행하지 않았다.
