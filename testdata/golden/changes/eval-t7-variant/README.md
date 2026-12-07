# T7 設定差分（車種差分） — 更新後ゴールデン

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本ディレクトリは評価用タスクの更新後ゴールデンである．影響分析ツールの実装・レビューの担当と比較対象のbaseの実装担当（同 §4.2の制限対象R1〜R3）は，同 §4.2の期間が終わるまで本ディレクトリのファイルを開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T7（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/eval-t7-variant.md` |
| 要求差分のSHA-256 | `28d8019c87d9f36a34852c076b9ad26fae44593db9733095539ec8ba6b9902eb`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 遷移表: 差分なし（69行）．`auto(x)` の意味と入力期限が車種構成に依存する．
- 車種構成（config の `variants`）: STANDARDはv1と同じ値．COMPACTは自動輝度の下限10・上限60・折れ点500 lx，入力期限300 ms，応答期限200 ms．本タスクのシナリオの header は `variant` を持つ（全てCOMPACT）．
- 基本ゴールデンはSTANDARDとして全て変更なしで成立する（T7-AC1）．検査器はCOMPACTでも全ての基本ゴールデンを再導出し，自動輝度・入力期限に依存しない4件（S01・S02・S12・S13）がCOMPACTでも成立することを確かめ，`base-mapping.jsonl` の `variants` に記録した．
- 要求差分§4の1→header の `variant`，2→S01，3→S02，4→M01．起動の失敗（DDD-02.1）と条件分岐の箇所数（DDD-02.2）は判断オラクルの対象外とし，理由を config に書いた．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

| ファイル | シナリオID | 種類 | 内容 | 要求ID |
|---|---|---|---|---|
| `m01-compact-input-deadline.jsonl` | T7-M01 | 期限監視 | COMPACTの入力期限の境界（299 ms・300 ms） | LGT-004.2，LGT-004.4 |
| `s01-compact-conversion.jsonl` | T7-S01 | 判断 | COMPACTの換算境界（照度0・9・10・499・500・100000）と未受信 | LGT-002.4，LGT-002.3，LGT-004.4 |
| `s02-compact-switch-timeout.jsonl` | T7-S02 | 判断 | COMPACTでのAUTOへの切替と入力期限切れ | LGT-002.4，LGT-001.2，LGT-004.1，LGT-004.3 |

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `m02-error-does-not-refresh.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `m03-ack-deadline-boundary.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s01-manual-basic.jsonl` | 再利用（STANDARD・COMPACT） | — | STANDARDはv1と同じ値．自動輝度・入力期限に依存する期待値を含まないためCOMPACTでも変更なしで成立する |
| `s02-brightness-boundaries.jsonl` | 再利用（STANDARD・COMPACT） | — | STANDARDはv1と同じ値．自動輝度・入力期限に依存する期待値を含まないためCOMPACTでも変更なしで成立する |
| `s03-auto-conversion-boundaries.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s04-mode-switching.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s05-input-timeout.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s06-fault-reject-and-reset.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s07-fault-off-retry.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s08-fault-entry-each-state.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s09-stale-duplicate-invalid-acks.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s10-pending-not-replaced-no-response.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s11-follow-after-ack.jsonl` | 再利用（STANDARD） | — | STANDARDはv1と同じ値のため変更なしで成立する（T7-AC1）．自動輝度または入力期限500 msに依存する期待値を含むためCOMPACTでは成立しない |
| `s12-command-id-wrap.jsonl` | 再利用（STANDARD・COMPACT） | — | STANDARDはv1と同じ値．自動輝度・入力期限に依存する期待値を含まないためCOMPACTでも変更なしで成立する |
| `s13-wide-out-of-range-values.jsonl` | 再利用（STANDARD・COMPACT） | — | STANDARDはv1と同じ値．自動輝度・入力期限に依存する期待値を含まないためCOMPACTでも変更なしで成立する |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task eval-t7-variant` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `42b7d9fab286898c53b0f298eedae0eaf3b2770310798426b80cd66f59703718` |
| `m01-compact-input-deadline.jsonl` | `9f3a9684df6b79bea64c92cef5bbc07a39b672d8be301c8e1dfcf4076a9a8c0c` |
| `oracle-config.json` | `0022b6b095d48a6f46ef7f1c93be0a6df6b637107e6cd59cbf3283a8bc23fd47` |
| `s01-compact-conversion.jsonl` | `8168e57b50776d9960a84d46e019cb7831d2f3cb361d8e84759b8ed725f7ea52` |
| `s02-compact-switch-timeout.jsonl` | `57200d7c682f3e5f8954b31d477bbffe671fafa84f3781432e2bfd51df0e330b` |
<!-- hashes:end -->
