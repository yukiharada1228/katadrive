# T2 輝度上限の変更 — 更新後ゴールデン

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T2（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/t2-brightness-limit.md` |
| 要求差分のSHA-256 | `0d587c83c8330e08339d19348055b61f94e5d4892125e139f806c170cbdc5fc7`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 遷移表: 差分なし（69行）．条件 BRIGHTNESS_OUT_OF_RANGE の意味が「0〜80の範囲外」に変わる（config の `limits.max_brightness` ＝ 80）．
- 要求差分§4の1（81〜100を受理していた基本ゴールデンの改訂）: 検査器で全ての基本ゴールデンを更新後の規則で再導出し，不一致となったS02（seq 5の100）とS11（seq 3の90）を同じイベント列のまま期待値を手で再導出した版（S02R・S11R）に置き換えた．他の14ファイルは変更なしで成立する．
- 要求差分§4の2→S01，3→S03．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

| ファイル | シナリオID | 種類 | 内容 | 要求ID |
|---|---|---|---|---|
| `s01-brightness-limit-boundaries.jsonl` | T2-S01 | 判断 | 新しい境界値（0・80・81・100・101・255）を各状態で | LGT-002.1，LGT-002.2，LGT-004.4，LGT-003.1 |
| `s02r-brightness-boundaries.jsonl` | T2-S02R | 判断 | 要求輝度の境界値（0・100・101・255）（改訂） | LGT-002.1，LGT-002.2，LGT-004.4，LGT-006.1 |
| `s03-auto-upper-limit.jsonl` | T2-S03 | 判断 | 自動輝度の上限80が新しい値域の上端と一致する | LGT-002.4，LGT-002.1 |
| `s11r-follow-after-ack.jsonl` | T2-S11R | 判断 | 保留中の間の要求変化に，成功応答の後で追従する（改訂） | LGT-005.1，LGT-005.2，LGT-001.2，LGT-002.1 |

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `m02-error-does-not-refresh.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `m03-ack-deadline-boundary.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s01-manual-basic.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s02-brightness-boundaries.jsonl` | 改訂 | `s02r-brightness-boundaries.jsonl` | seq 5の要求輝度100が範囲外になる．同じイベント列で期待値を再導出した |
| `s03-auto-conversion-boundaries.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s04-mode-switching.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s05-input-timeout.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s06-fault-reject-and-reset.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s07-fault-off-retry.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s08-fault-entry-each-state.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s09-stale-duplicate-invalid-acks.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s10-pending-not-replaced-no-response.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s11-follow-after-ack.jsonl` | 改訂 | `s11r-follow-after-ack.jsonl` | seq 3の要求輝度90が範囲外になる．同じイベント列で期待値を再導出した |
| `s12-command-id-wrap.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |
| `s13-wide-out-of-range-values.jsonl` | 再利用 | — | 81〜100の要求輝度を含まないため，変更なしで成立する |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task t2-brightness-limit` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `c0d64739e7c4ac6e7cce6bdc956831dfa777b0613092dbcfe87162602b0debd9` |
| `oracle-config.json` | `2417f87409487b968ff5b235f69ea38fe1a8106ba8d9dbb07aee78a85f281f04` |
| `s01-brightness-limit-boundaries.jsonl` | `bcbdbb9d53586ff628a8941134fac4ac73d0973f4301696bdf28a0f459d8c9b2` |
| `s02r-brightness-boundaries.jsonl` | `e611095f8a219c8adba3ed3b1fc16d86490920a34ee3f6be49dd9e0d44b6fccb` |
| `s03-auto-upper-limit.jsonl` | `3447c72026fb3c3de41b96131da309d7736a2eb5a4e1a0de4a46a1b29ff0176a` |
| `s11r-follow-after-ack.jsonl` | `5643ccf817a654a1fd9c4a1cde06ba588a47cdca8deb98a7b69811da8d48cc68` |
<!-- hashes:end -->
