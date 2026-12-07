# T5 外部契約（C ABI）の変更 — 更新後ゴールデン

Issue: E06-08（#170）．要求ID: `EXP-02`，`VFY-01`，`MVP-01`，`EXP-01`．形式と検査は `../README.md`．

| 項目 | 内容 |
|---|---|
| タスク | T5（`docs/evaluation/change-tasks.md` §1） |
| 要求差分 | `docs/requirements/changes/t5-abi-contract.md` |
| 要求差分のSHA-256 | `b0ab073473e6e4e51ca78877eb6ff6f796cd5fc76bd9d551ed7912a4bd6b27c0`（`change-tasks.md` §4.5の登録値と一致．検査器が照合する） |
| 本ディレクトリの版 | 1.0.0 |
| 作成時点の基底コミット | `90770808cadb717fd7de7ef286207a7a8e2e9a5b`（develop） |

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. 導出の根拠

期待値は要求差分と，それを `lighting.md` v1・遷移表v1に適用した結果だけを根拠に手で導出した．どの実装も実行していない．各判断ステップの `expect.row` は，要求差分を適用した後の遷移表の行IDである．期限監視のシナリオの期待値は `lighting.md` §5.4・§7.4と要求差分の期限の規則から導出した（遷移表の行は参照しない．E06-02と同じ）．

- 判断オラクルの追加シナリオは不要（要求差分§4）．判断の規則を変えないため，基本ゴールデン（E06-02）の16ファイルを全て変更なしで再利用する（`base-mapping.jsonl`）．
- 照合する項目（config の `compare`）: 判断種別・理由コード・指令（LGT-006.1，T5-AC1）と，観測情報として `expect.state.confirmed_output`・`expect.state.pending`（LGT-006.2，T5-AC2）．観測情報の「不明」「なし」はJSONの null に当たる．C ABIでの符号化は `abi-base` 付与時の読み替え（要求差分§2.4）で決まる．
- LGT-006.2・LGT-006.3は本検査器の対象外とし，理由を config の `requirements_out_of_scope` に書いた．

`oracle-config.json` は遷移表の文字列だけでは決まらない解釈（値域・イベントの項目・追加の条件・期限）を要求差分から手で転記したものである．検査器は config のイベント・条件が要求差分を適用した後のイベント表・条件表と一致することを確かめる．

## 2. シナリオ

なし（基本ゴールデンの再利用のみ）．

## 3. 基本ゴールデンとの対応（`base-mapping.jsonl`）

再利用・改訂・除外の別は，検査器が全ての基本ゴールデンを本タスクの規則で再導出した結果と一致することを確かめている（再利用は不一致ゼロ，改訂・除外は不一致あり）．

| 基本ゴールデン | 対応 | 置き換え先 | 理由 |
|---|---|---|---|
| `m01-input-deadline-boundary.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `m02-error-does-not-refresh.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `m03-ack-deadline-boundary.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s01-manual-basic.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s02-brightness-boundaries.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s03-auto-conversion-boundaries.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s04-mode-switching.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s05-input-timeout.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s06-fault-reject-and-reset.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s07-fault-off-retry.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s08-fault-entry-each-state.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s09-stale-duplicate-invalid-acks.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s10-pending-not-replaced-no-response.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s11-follow-after-ack.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s12-command-id-wrap.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |
| `s13-wide-out-of-range-values.jsonl` | 再利用 | — | 判断の規則を変えない．観測情報（LGT-006.2）は各stepの expect.state の confirmed_output・pending と照合する |

## 4. 版の記録

| 版 | 日付 | 内容 |
|---|---|---|
| 1.0.0 | 2026-12-07 | 初版（E06-08）．要求差分の版は `change-tasks.md` §8の v2（SHA-256は上表） |

期待値を変更する場合は，変更理由（要求差分の改訂，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない（`../README.md` §6）．

## 5. ファイルのSHA-256

`python3 scripts/golden/check_change_golden.py --print hashes --task t5-abi-contract` の出力（検査器が実ファイルと照合する）．

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `base-mapping.jsonl` | `cceacb5bbca173da3905b4d4f6192b0bed0b1d5d84fbae2b453b6341d8f5160b` |
| `oracle-config.json` | `c59ec06fcead75581a3edd328d692a436aa1987589b992084b5b9534a791ab51` |
<!-- hashes:end -->
