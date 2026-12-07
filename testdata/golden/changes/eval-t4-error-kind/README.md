# T4 エラー種類の追加 — 更新後ゴールデン

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本ディレクトリは評価用タスクの更新後ゴールデンである．影響分析ツールの実装・レビューの担当と比較対象のbaseの実装担当（同 §4.2の制限対象R1〜R3）は，同 §4.2の期間が終わるまで本ディレクトリのファイルを開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T4（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/eval-t4-error-kind.md` |
| 要求差分のSHA-256 | `90063efc489e15752fc575bfb4cca89d55430b5d356791a8a9bd2902dc53cadf`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 遷移表: 要求差分§2.5の8行（T-401〜T-408）の追加と，既存のACK_FAILの8行の優先順位の変更を加えた77行．
- イベント形式: ACK_FAILに `failure_kind`（失敗種別コード．1＝GENERIC，2＝OVERHEAT）を加えた（config の `events`）．この変更に伴い，変更タスクのゴールデンの形式を 2.0.0 とした（`../README.md` §3）．
- 条件（config の `guards`）: FAILURE_KIND_OUT_OF_RANGE は失敗種別が1・2以外．MATCHES_PENDING_OVERHEAT は MATCHES_PENDING かつ失敗種別2．
- 期限監視: 判断種別がERRORのACK_FAILは応答期限を止めない（config の `monitor.ack_stop`）．
- 基本ゴールデンのうちACK_FAILを含む5件（S06・S07・S08・S09・S13）は，ACK_FAILに失敗種別1を機械的に付けた版（S06R〜S13R）に置き換えた．期待値は変えていない（T4-AC4）．M03はACK_FAILの判断種別がSAFE_SIDEであり変更なしで成立する．
- 要求差分§4の2→S01・S02，3→S03，4→S01，5→S04（応答期限切れ）・S03 seq 9（応答期限内の有効な応答）・M01（期限監視）．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

| ファイル | シナリオID | 種類 | 内容 | 要求ID |
|---|---|---|---|---|
| `m01-error-ack-fail-keeps-deadline.jsonl` | T4-M01 | 期限監視 | 判断種別がERRORのACK_FAILは応答期限を止めない | LGT-005.8，LGT-005.6 |
| `s01-overheat-each-state.jsonl` | T4-S01 | 判断 | OFF・MANUAL・AUTO・FAULTでの過熱による失敗応答と復帰 | LGT-005.7，LGT-003.3，LGT-003.2，LGT-003.4 |
| `s02-fault-reason-update.jsonl` | T4-S02 | 判断 | FAULT（一般の失敗）中の過熱で故障理由を更新する | LGT-005.7，LGT-003.3，LGT-005.4 |
| `s03-failure-kind-boundaries.jsonl` | T4-S03 | 判断 | 失敗種別コードの境界（0・1・2・3）と指令IDの範囲外との組合せ | LGT-005.8，LGT-005.5，LGT-004.4，LGT-005.3，LGT-005.1 |
| `s04-invalid-kind-then-timeout.jsonl` | T4-S04 | 判断 | 範囲外の失敗種別の後の応答期限切れによるFAULTと復帰（4状態） | LGT-005.8，LGT-005.6，LGT-003.2，LGT-003.3 |
| `s06r-fault-reject-and-reset.jsonl` | T4-S06R | 判断 | 失敗応答によるFAULT，FAULT中の拒否・エラー，復帰条件付きリセット（改訂） | LGT-003.1，LGT-003.2，LGT-003.3，LGT-003.4，LGT-005.4，LGT-004.4，LGT-002.1，LGT-002.3 |
| `s07r-fault-off-retry.jsonl` | T4-S07R | 判断 | 応答期限切れによるFAULT，FAULT中の消灯失敗・無応答と明示的な再消灯（改訂） | LGT-003.2，LGT-003.3，LGT-003.4，LGT-004.1，LGT-005.4，LGT-005.6 |
| `s08r-fault-entry-each-state.jsonl` | T4-S08R | 判断 | OFF・MANUAL・AUTOの各状態からのFAULT遷移（失敗応答・応答期限切れ）（改訂） | LGT-003.2，LGT-003.3，LGT-005.4，LGT-005.6，LGT-001.1 |
| `s09r-stale-duplicate-invalid-acks.jsonl` | T4-S09R | 判断 | 重複・遅延・順序違いの応答と指令IDの範囲外（全状態）（改訂） | LGT-005.3，LGT-005.5，LGT-004.4，LGT-006.1 |
| `s13r-wide-out-of-range-values.jsonl` | T4-S13R | 判断 | 言語間境界で表現できない可能性がある範囲外値（256以上の輝度，65536以上の指令ID）（改訂） | LGT-002.1，LGT-002.2，LGT-002.3，LGT-005.5，LGT-004.4 |

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `m02-error-does-not-refresh.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `m03-ack-deadline-boundary.jsonl` | 再利用 | — | ACK_FAILの判断種別はSAFE_SIDE（ERROR以外）で応答期限を止めるため，期待値は変わらない．header の note の「判断種別によらず」は v1 の契約の説明であり，T4では「ERROR以外のとき」と読む |
| `s01-manual-basic.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s02-brightness-boundaries.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s03-auto-conversion-boundaries.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s04-mode-switching.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s05-input-timeout.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s06-fault-reject-and-reset.jsonl` | 改訂 | `s06r-fault-reject-and-reset.jsonl` | ACK_FAILのイベント形式に失敗種別が加わる．失敗種別1を付けた版に置き換える（期待値は同じ） |
| `s07-fault-off-retry.jsonl` | 改訂 | `s07r-fault-off-retry.jsonl` | ACK_FAILのイベント形式に失敗種別が加わる．失敗種別1を付けた版に置き換える（期待値は同じ） |
| `s08-fault-entry-each-state.jsonl` | 改訂 | `s08r-fault-entry-each-state.jsonl` | ACK_FAILのイベント形式に失敗種別が加わる．失敗種別1を付けた版に置き換える（期待値は同じ） |
| `s09-stale-duplicate-invalid-acks.jsonl` | 改訂 | `s09r-stale-duplicate-invalid-acks.jsonl` | ACK_FAILのイベント形式に失敗種別が加わる．失敗種別1を付けた版に置き換える（期待値は同じ） |
| `s10-pending-not-replaced-no-response.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s11-follow-after-ack.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s12-command-id-wrap.jsonl` | 再利用 | — | ACK_FAILを含まないため，変更なしで成立する |
| `s13-wide-out-of-range-values.jsonl` | 改訂 | `s13r-wide-out-of-range-values.jsonl` | ACK_FAILのイベント形式に失敗種別が加わる．失敗種別1を付けた版に置き換える（期待値は同じ） |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task eval-t4-error-kind` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `0613b8cb298e1f8c08ff62611a4052d5e8b426ac610c559ae55142ad1d43db4d` |
| `m01-error-ack-fail-keeps-deadline.jsonl` | `8a078b5935bb11023225d7a511d86f5cc1bd0af2b4c139f254c6301de97ec053` |
| `oracle-config.json` | `b7ec2c94e14414e8a600826e9d4d1bc57a5300c1764a1e9863984cb0c89a4f1a` |
| `s01-overheat-each-state.jsonl` | `749f8d72aa356540a5da4ec33d4d44244e1a771fb3139c88246dd2d099325577` |
| `s02-fault-reason-update.jsonl` | `183a8954fca831dc68757841bf948ff8ecf6db7a5b6d0cb22d0334dcc2a40e99` |
| `s03-failure-kind-boundaries.jsonl` | `307de8813494945b77e0438436791f6db7ca3fd83d722979efa44df3e4e15ae4` |
| `s04-invalid-kind-then-timeout.jsonl` | `a4264ead8a45fae02b2abaa2cb9242333c6f913d68081c2a5ef06a6031b5995b` |
| `s06r-fault-reject-and-reset.jsonl` | `d1d17394fe84a84b8021ab205bb065719f6134a5353bd108d0755771033fe933` |
| `s07r-fault-off-retry.jsonl` | `918e060c7df9cc35226ff5aafe1ededec76bfa52039c4b0bc773c7746b09fd86` |
| `s08r-fault-entry-each-state.jsonl` | `be1154e48d8c76769b88bc20ef48754de319133392ad024168f377e510497c84` |
| `s09r-stale-duplicate-invalid-acks.jsonl` | `a92aa66bd91ba876fd0b18c6aa1e962bcf0ea5c408b73f3540b8952c71e16f77` |
| `s13r-wide-out-of-range-values.jsonl` | `15d3b370366bd05b9771520bd69890a735de87f7c247f23db5560002e6219e5c` |
<!-- hashes:end -->
