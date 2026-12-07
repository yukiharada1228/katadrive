# T6 機能の削除 — 更新後ゴールデン

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本ディレクトリは評価用タスクの更新後ゴールデンである．影響分析ツールの実装・レビューの担当と比較対象のbaseの実装担当（同 §4.2の制限対象R1〜R3）は，同 §4.2の期間が終わるまで本ディレクトリのファイルを開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T6（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/eval-t6-removal.md` |
| 要求差分のSHA-256 | `5283f8bdf91dc79422d5af007626c1f594a049130a9cc6d3ff82f136dab6e770`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 遷移表: 要求差分§2.3を適用した43行（3状態×7イベント）．
- 状態: 最終環境光が削除されたため，本タスクのシナリオの状態は `last_lux` を持たない（config の `state_vars`）．期限監視の起点は要求イベント（REQ_OFF・REQ_MANUAL）だけ．
- 基本ゴールデンの扱い（`base-mapping.jsonl` が対応表）: S01・S02・S12はAUTO・SAMPLEを含まず，状態から `last_lux` を機械的に除いた版（S01R・S02R・S12R）に置き換えた．AUTO・REQ_AUTO・SAMPLEを含む10件は除外し，意図をOFF・MANUAL・FAULTだけで書き直したシナリオ（S03〜S09）で置き換えた．基本ゴールデンのS03（換算境界）は換算そのものが削除されたため置き換えない．期限監視のM01・M02はSAMPLEを含むためM01（新）で置き換え，M03は変更なしで成立する．
- 要求差分§4の1→上の対応表，2→S07，3→M01．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

| ファイル | シナリオID | 種類 | 内容 | 要求ID |
|---|---|---|---|---|
| `m01-request-only-origin.jsonl` | T6-M01 | 期限監視 | SAMPLEが種類から外れた後の入力期限の起点 | LGT-004.2，LGT-004.4，LGT-004.1 |
| `s01r-manual-basic.jsonl` | T6-S01R | 判断 | MANUAL の点灯・確認・重複要求・消灯の正常系（改訂） | LGT-001.1，LGT-001.2，LGT-005.1，LGT-005.2 |
| `s02r-brightness-boundaries.jsonl` | T6-S02R | 判断 | 要求輝度の境界値（0・100・101・255）（改訂） | LGT-002.1，LGT-002.2，LGT-004.4，LGT-006.1 |
| `s03-input-timeout.jsonl` | T6-S03 | 判断 | MANUAL・OFFでの入力期限切れと入力回復後に戻らないこと | LGT-004.1，LGT-004.3，LGT-005.2 |
| `s04-fault-reject-reset.jsonl` | T6-S04 | 判断 | FAULT中の拒否・エラー・消灯の再試行と復帰 | LGT-003.1，LGT-003.2，LGT-003.3，LGT-003.4，LGT-002.1，LGT-004.4，LGT-005.4，LGT-004.1 |
| `s05-fault-entry.jsonl` | T6-S05 | 判断 | OFF・MANUALからのFAULT遷移（失敗応答・応答期限切れ） | LGT-003.3，LGT-005.4，LGT-005.6，LGT-003.2，LGT-001.1 |
| `s06-stale-invalid-acks.jsonl` | T6-S06 | 判断 | 重複・遅延・順序違いの応答と範囲外の指令ID（OFF・MANUAL・FAULT） | LGT-005.3，LGT-005.5，LGT-004.4，LGT-003.2，LGT-002.1，LGT-005.1 |
| `s07-pending-not-replaced.jsonl` | T6-S07 | 判断 | MANUALで要求輝度が変わり続け，機器が応答しない | LGT-005.6，LGT-005.2，LGT-003.3 |
| `s08-wide-out-of-range-values.jsonl` | T6-S08 | 判断 | 言語間境界で表現できない可能性がある範囲外値（OFF・MANUAL） | LGT-002.1，LGT-002.2，LGT-005.5，LGT-004.4，LGT-006.1 |
| `s09-follow-after-ack.jsonl` | T6-S09 | 判断 | 保留中の間の要求変化に，成功応答の後で追従する（MANUAL） | LGT-005.1，LGT-005.2，LGT-001.2 |
| `s12r-command-id-wrap.jsonl` | T6-S12R | 判断 | 指令IDの巡回（65535の次は1，0を使わない）（改訂） | LGT-005.2，LGT-005.5 |

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 除外 | `m01-request-only-origin.jsonl` | SAMPLEで起点を更新する．要求イベントだけの起点で書き直した |
| `m02-error-does-not-refresh.jsonl` | 除外 | `m01-request-only-origin.jsonl` | SAMPLE・REQ_AUTOを含む．書き直した |
| `m03-ack-deadline-boundary.jsonl` | 再利用 | — | 削除した要素を含まないため，変更なしで成立する |
| `s01-manual-basic.jsonl` | 改訂 | `s01r-manual-basic.jsonl` | 状態変数 last_lux（最終環境光）が削除された |
| `s02-brightness-boundaries.jsonl` | 改訂 | `s02r-brightness-boundaries.jsonl` | 状態変数 last_lux が削除された |
| `s03-auto-conversion-boundaries.jsonl` | 除外 | — | 自動輝度の換算だけを検証するシナリオであり，換算が削除された |
| `s04-mode-switching.jsonl` | 除外 | `s09-follow-after-ack.jsonl` | AUTO・SAMPLEを含む．OFF・MANUAL間の切替はS01R・S09で扱う |
| `s05-input-timeout.jsonl` | 除外 | `s03-input-timeout.jsonl` | AUTO・SAMPLEを含む．意図をMANUALで書き直した |
| `s06-fault-reject-and-reset.jsonl` | 除外 | `s04-fault-reject-reset.jsonl` | REQ_AUTO・SAMPLEを含む．意図を書き直した |
| `s07-fault-off-retry.jsonl` | 除外 | `s04-fault-reject-reset.jsonl` | REQ_AUTO・SAMPLEを含む．意図を書き直した |
| `s08-fault-entry-each-state.jsonl` | 除外 | `s05-fault-entry.jsonl` | AUTOからのFAULT遷移を含む．OFF・MANUALの分を書き直した |
| `s09-stale-duplicate-invalid-acks.jsonl` | 除外 | `s06-stale-invalid-acks.jsonl` | AUTOでの応答を含む．3状態で書き直した |
| `s10-pending-not-replaced-no-response.jsonl` | 除外 | `s07-pending-not-replaced.jsonl` | AUTO・SAMPLEで入力を変え続ける．MANUALで書き直した（要求差分§4の2） |
| `s11-follow-after-ack.jsonl` | 除外 | `s09-follow-after-ack.jsonl` | 後半にAUTO・SAMPLEを含む．前半をMANUALで書き直した |
| `s12-command-id-wrap.jsonl` | 改訂 | `s12r-command-id-wrap.jsonl` | 状態変数 last_lux が削除された |
| `s13-wide-out-of-range-values.jsonl` | 除外 | `s08-wide-out-of-range-values.jsonl` | SAMPLEを含む．照度以外の範囲外値で書き直した |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task eval-t6-removal` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `902a2b0eb092c1c9720d06b4c1bd4614b22caa253c074c12de35e13d33175fa0` |
| `m01-request-only-origin.jsonl` | `be94a619bce87870fb31215968f4d1a46c2e8ab9ae20a42a1232b608db41c13f` |
| `oracle-config.json` | `a1908daff586d35b0f5b2c544b9e06dcc173fc4b672aa01d63f926efd39fb1fa` |
| `s01r-manual-basic.jsonl` | `6bb6cc7c8f146ed834a2f991fd4b4390f0bd796199c40c1598707286b75b6fa9` |
| `s02r-brightness-boundaries.jsonl` | `3ffd9936832b0e6edaf91f33ff036af7a04e0cf8bd5c1de5302e4a8e0a185a5b` |
| `s03-input-timeout.jsonl` | `ae10281f595cf6ae120a106993de4fb9358943c8efa759799b9932a93a65ab41` |
| `s04-fault-reject-reset.jsonl` | `ba4214f5bde9c935a833cc8ee001e902998b4d435b86bd7a83150b333a85d620` |
| `s05-fault-entry.jsonl` | `41fa808f801a56009bdcb597b2c86a4fc5ffd54c62d14146ccfd1a060611a3b1` |
| `s06-stale-invalid-acks.jsonl` | `c34b2e2a8966fc0d73006ecb9237fb735e193274dc5b7ccf7c34c656626ac0bb` |
| `s07-pending-not-replaced.jsonl` | `7fd0da6a2e30118ff26260c19354a2e61458e47ee1273f1609dde112daafdbdf` |
| `s08-wide-out-of-range-values.jsonl` | `8fbdab992af87e68cc5caa04cf6c904ad4a83f9fb8bfc60a2cebe442ca1eba8a` |
| `s09-follow-after-ack.jsonl` | `14a9eaf7e0f975a3a7ff53ffa3e323b75e9059bcf1e243f3aad728f8944800a2` |
| `s12r-command-id-wrap.jsonl` | `cb8b6e015a186cce76c96836b3e36ffd9d8bb8c49bfdd9ec6cf30516a9c83b89` |
<!-- hashes:end -->
