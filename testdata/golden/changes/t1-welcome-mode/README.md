# T1 Welcomeモードの追加 — 更新後ゴールデン

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T1（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/t1-welcome-mode.md` |
| 要求差分のSHA-256 | `6714438dfd806989e6f08638b262113f0941cf84380184bf11a3d1454cbc0735`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 遷移表: 要求差分§2.5の22行（T-101〜T-122）を v1 の69行に加えた91行．
- 解釈の補足（config）: Welcome輝度は30（`command_constants`），WELCOMEはパラメータを持たない（`paramless_modes`），目標出力はWelcome輝度（`target_output`），REQ_WELCOMEは要求イベント（`request_events`．期限監視の種類REQUEST）．
- 要求差分§4の最低限のシナリオとの対応: 1→S01，2→S02，3→S03，4→S04，5→S02（失敗応答）・S05（応答期限切れ・重複・範囲外），6→S03（REQ_AUTO）・S06（REQ_MANUAL），7→M01．
- 基本ゴールデンは全て変更なしで成立する（`base-mapping.jsonl`．検査器が更新後の遷移表で再導出して確認する）．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

| ファイル | シナリオID | 種類 | 内容 | 要求ID |
|---|---|---|---|---|
| `m01-welcome-request-deadline.jsonl` | T1-M01 | 期限監視 | REQ_WELCOMEによる入力期限の起点の更新（REJECTEDを含む） | LGT-004.2，LGT-001.3，LGT-001.4 |
| `s01-welcome-basic.jsonl` | T1-S01 | 判断 | OFFからWelcome・確認・重複要求・消灯 | LGT-001.3，LGT-001.1，LGT-005.1，LGT-005.2，LGT-003.2 |
| `s02-welcome-rejections.jsonl` | T1-S02 | 判断 | MANUAL・AUTO・FAULTでのREQ_WELCOMEの拒否とRESET後の遷移先 | LGT-001.4，LGT-003.5，LGT-001.3，LGT-003.2，LGT-003.3 |
| `s03-welcome-sample-auto.jsonl` | T1-S03 | 判断 | WELCOME中のSAMPLE（範囲内・範囲外）とREQ_AUTOでの最終環境光の使用 | LGT-001.3，LGT-002.3，LGT-002.4，LGT-004.4 |
| `s04-welcome-input-timeout.jsonl` | T1-S04 | 判断 | WELCOME中のINPUT_TIMEOUTと入力回復後に戻らないこと | LGT-004.1，LGT-004.3，LGT-001.3 |
| `s05-welcome-acks.jsonl` | T1-S05 | 判断 | WELCOMEの保留中SETに対する範囲外・不一致・期限切れの応答 | LGT-005.3，LGT-005.4，LGT-005.5，LGT-005.6，LGT-003.3，LGT-004.4 |
| `s06-welcome-switch.jsonl` | T1-S06 | 判断 | WELCOMEからREQ_MANUAL（範囲外を含む）への切替と保留中の追従 | LGT-001.2，LGT-002.1，LGT-002.2，LGT-005.2，LGT-001.3 |

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `m02-error-does-not-refresh.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `m03-ack-deadline-boundary.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s01-manual-basic.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s02-brightness-boundaries.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s03-auto-conversion-boundaries.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s04-mode-switching.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s05-input-timeout.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s06-fault-reject-and-reset.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s07-fault-off-retry.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s08-fault-entry-each-state.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s09-stale-duplicate-invalid-acks.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s10-pending-not-replaced-no-response.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s11-follow-after-ack.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s12-command-id-wrap.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |
| `s13-wide-out-of-range-values.jsonl` | 再利用 | — | 既存の状態・イベントの組の行を変えないため（要求差分§4），変更なしで成立する |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task t1-welcome-mode` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `17c1bcac35c109625d84ecf5659d8451ff089fe689601c80a6f86e2afca96704` |
| `m01-welcome-request-deadline.jsonl` | `efef8a50370263c63bd9ac2f948422faf8f0c2a3d62de3ce3f6a85359a11f4a6` |
| `oracle-config.json` | `329692b9b3ec6418b0dfb0ce469b4fa67b8b2a7f9ebc7bf93e80e03bc07a3cc0` |
| `s01-welcome-basic.jsonl` | `bcf57952aea60aeec9bd1c6bbf2231e6953405397a9fe0d884a70c5546f85e88` |
| `s02-welcome-rejections.jsonl` | `1af3b09303cbe3e19093f6a98f25163d73337f390c843aa27d5860431d7eaa57` |
| `s03-welcome-sample-auto.jsonl` | `9b667f6a92d0ce8d6d6a2b0923ff5dbcc5803fab107c9124ebd705fff24895e2` |
| `s04-welcome-input-timeout.jsonl` | `a4614676bb5de3aa38ec1d7409f4047ff81df7a623d4b48b265dc18906500daf` |
| `s05-welcome-acks.jsonl` | `416ccbaf803f50c4856b31b98a541f11796d5fae53c56312406a9be529fc70e5` |
| `s06-welcome-switch.jsonl` | `95966ec43c9582a719050188704433727a5d36a9fbfed266f6f67334bd883fb1` |
<!-- hashes:end -->
