# Issue #123 baseline provenance

이 문서는 `baseline-recheck` 측정의 source provenance를 고정한다. baseline은
Postcard metadata cache를 적용하기 전 코드이며, benchmark parser의 fail-closed
계약 수리를 포함한다.

| 항목 | 값 |
|---|---|
| 측정 commit | `6f0be86733ecd95118e94d97b83b6777f62d1d18` |
| 측정 commit tree | `03d225a751e80d01543977650c51da92ae29ef6e` |
| source parent | `3434fd722013ab1cfe3f547219a4ab5f0e622df2` |
| parser source path | `benchmark/serialization-benchmark/scripts/issue-123-metrics.py` |
| parser source blob | `35dc52234762ef251885b60b7db598cfa3d4f4be` |
| sealed input base | `e3f551e315c95f204001ec23be86a98086612d17` |

`6f0be86…`는 baseline 전용 worktree에서 최종 parser contract를 고정한 sibling
commit이다. 현재 issue branch에는 동일한 parser blob이 candidate measurement
commit `022b0eac8a511ebf53c3b203a18509aee641501f`에 보존되어 있다. 따라서
delivery branch에서 다음 명령으로 baseline source tree를 재구성할 수 있다.

```bash
git worktree add /tmp/issue-123-baseline-repro b4aa079a9bf3c36a5ab4dae1e7135a9176b01fb6
git -C /tmp/issue-123-baseline-repro checkout \
  022b0eac8a511ebf53c3b203a18509aee641501f -- \
  benchmark/serialization-benchmark/scripts/issue-123-metrics.py
git -C /tmp/issue-123-baseline-repro rev-parse \
  benchmark/serialization-benchmark/scripts/issue-123-metrics.py
```

마지막 명령은 `35dc52…`를 출력해야 한다. 이 재구성은 Postcard 구현을
`eb1fb0d…`에 그대로 두며, `77ab2aa…`의 metadata-policy cache 변경을 포함하지
않는다. 측정 raw body와 envelope는 [baseline-recheck-v3](baseline-recheck-v3/) 아래에
repository-commit retention과 immutable locator로 보존한다.
