# T3 タイムアウトの追加 — 更新後ゴールデン

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本ディレクトリは評価用タスクの更新後ゴールデンである．影響分析ツールの実装・レビューの担当と比較対象のbaseの実装担当（同 §4.2の制限対象R1〜R3）は，同 §4.2の期間が終わるまで本ディレクトリのファイルを開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T3（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/eval-t3-timeout.md` |
| 要求差分のSHA-256 | `feec5075b36c1b47ea52f7717e5c6cac5a4ed161d5b42b3b9ef9e7973e414662`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 遷移表: 要求差分§2.4の4行（T-301〜T-304）を加えた73行．
- 期限監視（config の `monitor.deadlines`）: 環境光期限1000 ms，起点は起動時刻とERROR以外のSAMPLE．同じ時刻の生成順はINPUT_TIMEOUT，SAMPLE_TIMEOUT，ACK_TIMEOUT．SAMPLE_TIMEOUTの判断は種類OTHERとして期限監視へ渡す．
- 判断オラクルの基本ゴールデン13件は変更なしで成立する．期限監視の基本ゴールデン3件は全て起点0から1000 msを超えるtickを持ち，SAMPLE_TIMEOUTの生成が加わるため改訂した（M01R・M02R・M03R．要求差分§4の「該当の有無はE06-08が再導出して判定する」への回答）．
- 要求差分§4の1→S01（OFF・AUTO・MANUAL）・S03（FAULT）・S02（保留中SET）．2→M04（999 ms・1000 ms，1回だけの生成，ERRORのSAMPLE・要求イベントで起点を更新しない）・M05（INPUT_TIMEOUTとの同時成立）．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

| ファイル | シナリオID | 種類 | 内容 | 要求ID |
|---|---|---|---|---|
| `m01r-input-deadline-boundary.jsonl` | T3-M01R | 期限監視 | 入力期限の境界（499 ms・500 ms）と1回だけの生成（改訂） | LGT-004.2，LGT-004.1，LGT-004.5 |
| `m02r-error-does-not-refresh.jsonl` | T3-M02R | 期限監視 | ERRORの入力は期限の起点を更新しない（改訂） | LGT-004.2，LGT-004.4，LGT-004.5 |
| `m03r-ack-deadline-boundary.jsonl` | T3-M03R | 期限監視 | 応答期限の境界（200 ms）と応答による停止（改訂） | LGT-004.2，LGT-005.6，LGT-005.4，LGT-004.5 |
| `m04-sample-deadline.jsonl` | T3-M04 | 期限監視 | 要求が100 ms周期で届き続け，SAMPLEだけが止まる | LGT-004.5，LGT-004.4 |
| `m05-simultaneous-deadlines.jsonl` | T3-M05 | 期限監視 | INPUT_TIMEOUTとSAMPLE_TIMEOUTの同時成立の生成順 | LGT-004.5，LGT-004.2 |
| `s01-sample-timeout-each-state.jsonl` | T3-S01 | 判断 | OFF・AUTO・MANUALでのSAMPLE_TIMEOUTと，その後のREQ_AUTO | LGT-004.6，LGT-004.4，LGT-002.4，LGT-004.3 |
| `s02-sample-timeout-pending.jsonl` | T3-S02 | 判断 | AUTOで保留中SETがある場合のSAMPLE_TIMEOUT | LGT-004.6，LGT-005.2 |
| `s03-sample-timeout-fault.jsonl` | T3-S03 | 判断 | FAULT中のSAMPLE_TIMEOUTは指令を出さない | LGT-004.6，LGT-003.4，LGT-003.2 |

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 改訂 | `m01r-input-deadline-boundary.jsonl` | 起点0から1000 msを超えるtickがありSAMPLE_TIMEOUTの生成が加わる |
| `m02-error-does-not-refresh.jsonl` | 改訂 | `m02r-error-does-not-refresh.jsonl` | 1000 msを超えるtickがありSAMPLE_TIMEOUTの生成が加わる |
| `m03-ack-deadline-boundary.jsonl` | 改訂 | `m03r-ack-deadline-boundary.jsonl` | SAMPLEがなく1000 msを超えるtickがありSAMPLE_TIMEOUTの生成が加わる |
| `s01-manual-basic.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s02-brightness-boundaries.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s03-auto-conversion-boundaries.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s04-mode-switching.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s05-input-timeout.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s06-fault-reject-and-reset.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s07-fault-off-retry.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s08-fault-entry-each-state.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s09-stale-duplicate-invalid-acks.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s10-pending-not-replaced-no-response.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s11-follow-after-ack.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s12-command-id-wrap.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |
| `s13-wide-out-of-range-values.jsonl` | 再利用 | — | 判断の規則は既存の組の行を変えないため，変更なしで成立する |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task eval-t3-timeout` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `1e1a98163e192d6e1d89cffbef86040ba8a5d32d268c413d15b42ab732270d0c` |
| `m01r-input-deadline-boundary.jsonl` | `650aa3e3f5c89483ec9ecf02329da2b7edb9f1470e2b28453aaaa5eb73be6ec8` |
| `m02r-error-does-not-refresh.jsonl` | `101b8f2c85df06a7a66573b78bb09166bb16a49f90511ae8b734899b95119b91` |
| `m03r-ack-deadline-boundary.jsonl` | `f92dcca8938bd762e265b00176eab2e48adf443b73c8e4b16c9b92244f538ef1` |
| `m04-sample-deadline.jsonl` | `b17d112bebdc1afa4760baf6a5cc5c2fa98aa1acc58cd852b19b8039200b5091` |
| `m05-simultaneous-deadlines.jsonl` | `deaa9fe7d640d5713581fa80dde3d7233ba5b17294e4f3fe83ca73ff3ccf9ee6` |
| `oracle-config.json` | `01bc2df67671783a3c66c2f781488b13494a75365c0f618f91bb806b502d335d` |
| `s01-sample-timeout-each-state.jsonl` | `50eaf129b844883c9442c168d5c113178c351b069c0cfc87b0fe3026288257c5` |
| `s02-sample-timeout-pending.jsonl` | `ed474fdfdab3ba6063dd1e1d2ed740aa2eebc8c29c29eee233689a5c1b447feb` |
| `s03-sample-timeout-fault.jsonl` | `adedf59dca6dad3082589d893db4828819922f9a1d91c2cf94b6392619b1772a` |
<!-- hashes:end -->
