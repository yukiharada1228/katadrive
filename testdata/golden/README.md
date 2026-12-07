# 照明例題 ゴールデン入力列と期待値オラクル（v1.0.0）

Issue: E06-02（#58）．要求ID: VFY-01，LGT-001〜LGT-005（枝番は§6），EXP-01．

本ディレクトリは，照明例題の全実装（ベースラインA・B・D，KataDrive）が共通に使う，言語非依存の入力イベント列と期待される判断・指令の列である．期待値は仕様（`docs/requirements/lighting.md` 確定版 v1）と遷移表（`docs/requirements/lighting-transitions.csv`）だけを根拠に手で導出した．どの実装も実行していない（実装は本版の凍結時点で存在しない．§7）．

研究用の仮仕様に対するテストデータであり，実車・量産品の振る舞いや安全性を示すものではない．

## 1. ファイル

| ファイル | 種類 | 内容 |
|---|---|---|
| `s01-manual-basic.jsonl` | 判断 | MANUALの点灯・確認・重複要求・消灯の正常系 |
| `s02-brightness-boundaries.jsonl` | 判断 | 要求輝度の境界値（0・100・101・255） |
| `s03-auto-conversion-boundaries.jsonl` | 判断 | 自動輝度の換算境界（照度0・16・17・999・1000・100000）と照度の範囲外（100001） |
| `s04-mode-switching.jsonl` | 判断 | OFF・MANUAL・AUTO間の切替と最終環境光の保持 |
| `s05-input-timeout.jsonl` | 判断 | 入力期限切れによる消灯，入力回復後に点灯へ戻らないこと，保留中SETの後の消灯 |
| `s06-fault-reject-and-reset.jsonl` | 判断 | 失敗応答によるFAULT，FAULT中の拒否・エラー，復帰条件付きリセット |
| `s07-fault-off-retry.jsonl` | 判断 | 応答期限切れによるFAULT，FAULT中の消灯失敗・無応答，INPUT_TIMEOUTで指令が出ないこと，REQ_OFFによる再消灯 |
| `s08-fault-entry-each-state.jsonl` | 判断 | OFF・MANUAL・AUTOの各状態からのFAULT遷移 |
| `s09-stale-duplicate-invalid-acks.jsonl` | 判断 | 重複・遅延・順序違いの応答と指令ID 0（全状態） |
| `s10-pending-not-replaced-no-response.jsonl` | 判断 | 入力が変わり続けても保留中指令を置き換えず，無応答でFAULTへ遷移する |
| `s11-follow-after-ack.jsonl` | 判断 | 保留中の間の要求変化に，成功応答の後で追従する |
| `s12-command-id-wrap.jsonl` | 判断 | 指令IDの巡回（65535→1）．状態の注入が必要 |
| `s13-wide-out-of-range-values.jsonl` | 判断 | 256以上の輝度，65536以上の指令IDなど，言語間境界で表現できない可能性がある範囲外値 |
| `m01-input-deadline-boundary.jsonl` | 期限監視 | 入力期限の境界（499 ms・500 ms）と1回だけの生成 |
| `m02-error-does-not-refresh.jsonl` | 期限監視 | ERRORの入力は入力期限の起点を更新しない |
| `m03-ack-deadline-boundary.jsonl` | 期限監視 | 応答期限の境界（199 ms・200 ms），応答による停止，再生成しないこと |

`s` で始まるファイルは照明制御（純粋な判断関数）のオラクル，`m` で始まるファイルは期限監視アダプタ（§5.4・§7.4）のオラクルである．判断関数は時刻を受け取らないため，入力期限切れ・応答期限切れは `s` ファイルでは期限監視が生成したイベント（INPUT_TIMEOUT・ACK_TIMEOUT）として与える．期限の境界（LGT-004.2）は `m` ファイルで扱う．

## 2. データ形式（版 1.0.0）

共通: UTF-8，改行LF，1行に1つのJSONオブジェクト（JSON Lines）．1行目は `kind: "header"`，2行目以降は `seq` が1からの連番．整数はJSONの数値で表す．`why` は導出の説明であり，比較対象ではない．

版は `format_version`（SemVer）で表す．項目の意味や期待値の解釈が変わる変更は major を上げる．シナリオの追加は minor，説明文の修正は patch とする．期待値を変更した場合は §7 の凍結の記録を更新する．

### 2.1 判断オラクル（`format: "katadrive.golden.lighting.decision"`）

header:

| キー | 内容 |
|---|---|
| `scenario_id`，`title`，`note` | シナリオの識別子と説明 |
| `requirements` | このシナリオが対応する要求ID（`lighting.md` §8 の枝番） |
| `initial_state` | 開始状態（下の state と同じ形）．仕様の初期値（§4）と異なる場合は `requires_state_injection: true` |
| `requires_wide_values` | 1オクテットで表現できない輝度（256以上）や65536以上の指令IDを含む場合 true（§7.3．LGT-006.1の比較対象から除外しうる） |

step:

| キー | 内容 |
|---|---|
| `event.type` | REQ_OFF・REQ_MANUAL・REQ_AUTO・SAMPLE・INPUT_TIMEOUT・ACK_OK・ACK_FAIL・ACK_TIMEOUT・RESET |
| `event.brightness` | REQ_MANUAL の要求輝度（％） |
| `event.lux` | SAMPLE の照度（lx） |
| `event.command_id` | ACK_OK・ACK_FAIL・ACK_TIMEOUT の指令ID |
| `expect.row` | 適用される遷移表の行（`row_id`）．期待値の導出根拠 |
| `expect.decision`，`expect.reason` | 判断種別と理由コード（§5.5） |
| `expect.command` | `{"kind":"NO_CHANGE"}`，`{"kind":"SET","command_id":n,"brightness":b}`，`{"kind":"OFF","command_id":n}` |
| `expect.state` | イベント処理後の状態（下表） |

state:

| キー | 内容 |
|---|---|
| `mode` | 要求モード OFF・MANUAL・AUTO・FAULT |
| `mode_param` | MANUAL・AUTOでは輝度（整数），FAULTでは故障理由（ACTUATOR_FAILED・ACTUATOR_NO_RESPONSE），OFFでは null |
| `confirmed_output` | 確認済み出力．null は「不明」 |
| `pending` | 保留中指令 `{"command_id":n,"brightness":b}`．null は「なし」 |
| `last_lux` | 最終環境光．null は「未受信」 |
| `next_command_id` | 次の指令ID |

各実装は `initial_state` から始め，各 step の `event` を順に判断関数へ渡し，判断種別・理由コード・指令・次状態が `expect` と一致することを確認する．`expect.row` は実装が出力する必要はない．状態を外部へ公開しない実装は，比較できる項目（判断種別・理由コード・指令）と，比較できなかった項目を結果に記録する．

### 2.2 期限監視オラクル（`format: "katadrive.golden.lighting.deadline_monitor"`）

header の `start_t_ms` は起動時刻（入力期限の最初の起点），`input_deadline_ms`・`ack_deadline_ms` は§5.4の値である．

| kind | キー | 内容 |
|---|---|---|
| `notify` | `t_ms`，`event`，`event_kind`，`decision`，`issued_command_id`，`event_command_id` | §7.4でアダプタが期限監視へ渡す入力．`event_kind` は REQUEST・SAMPLE・OTHER．`issued_command_id` は発行した指令ID（なしは null）．`event_command_id` はACK系イベントの指令ID |
| `tick` | `t_ms`，`expect_generated` | 時刻を `t_ms` まで進めたとき，前回の tick 以降に生成されるべき期限切れイベントの列（期限の時刻順） |

同じ時刻の notify と tick は，記載順（入力を先に処理）に適用する（§5.4）．時刻の巻き戻りはE15-01で扱うため含めない．

## 3. 期待値の導出方法

1. 遷移表の各組から，検証したい行（正常系・境界値・異常系）を選び，そこへ到達するイベント列を設計した
2. 各イベントについて，遷移前の状態とイベントの値で遷移表の条件を優先順位順に判定し，最初に成立した行を `expect.row` に記録した
3. その行の判断種別・理由コード・次状態，状態更新（左から順に適用），指令（§5.3 の CMD(t) 規則1〜3）を手で適用し，`expect` に記録した．自動輝度は§5.2の換算式で手計算した
4. 各 step に導出の要点を `why` として記録した

期待値の作成に実装（ベースライン・KataDrive）を使っていない．作成補助として，手で書いた期待値（判断・指令・状態の変化分）をJSON Linesへ書き出すだけの使い捨てスクリプトを使った．このスクリプトは遷移表を読まない．

## 4. 独立チェック（再導出）

`scripts/golden/check_golden.py` は，遷移表の文字列（条件・状態更新・指令）を解釈して各 step の判断を再導出し，手書きの期待値と全項目を比較する．期限監視は§5.4・§7.4 の規則から再導出する．併せて網羅（§5・§6）と本書の表（§5・§6・§7）が実データと一致することを検査する．

```sh
python3 scripts/golden/check_golden.py
python3 -m unittest discover -s scripts/golden -p 'test_*.py'
```

同じコマンドを `.github/workflows/golden-oracle.yml` が実行する．

この検査器は本オラクルと同じ作成者（同じエージェントのセッション）が書いた．導出の経路（手による導出と遷移表の機械的な解釈）は別だが，作成者の独立性はない．Issue の検証計画にある「別担当または別エージェントによる独立チェック」はPRレビューで行う（未実施．PR に記録する）．

不一致を見つけた場合は，仕様・遷移表・オラクル・実装のどれが誤りかを判定し，PRまたはIssueのコメントに記録する（Risks and Assumptions）．

## 5. 遷移表の行の網羅

全69行のそれぞれを踏む step の数と例（`check_golden.py --print coverage` の出力）．

<!-- coverage:begin -->
| 行 | 状態 | イベント | 判断種別 | 理由コード | 踏んだステップ（シナリオ#seq） |
|---|---|---|---|---|---|
| T-001 | OFF | REQ_OFF | ACCEPTED | OK | 3回: S01#8，S08#1，S08#5 |
| T-002 | OFF | REQ_MANUAL | ERROR | INVALID_BRIGHTNESS | 4回: S02#1，S02#2，S13#1，S13#2 |
| T-003 | OFF | REQ_MANUAL | ACCEPTED | OK | 11回: S01#1，S02#3，S04#3，S05#1，… |
| T-004 | OFF | REQ_AUTO | ACCEPTED | OK | 7回: S03#1，S05#8，S06#12，S07#2，… |
| T-005 | OFF | SAMPLE | ERROR | INVALID_SAMPLE | 2回: S04#1，S13#3 |
| T-006 | OFF | SAMPLE | ACCEPTED | OK | 4回: S04#2，S05#6，S07#1，S11#14 |
| T-007 | OFF | INPUT_TIMEOUT | SAFE_SIDE | INPUT_TIMEOUT_SAFE_OFF | 1回: S05#7 |
| T-008 | OFF | ACK_OK | ERROR | INVALID_COMMAND_ID | 2回: S09#1，S13#4 |
| T-009 | OFF | ACK_OK | ACCEPTED | ACK_CONFIRMED | 7回: S01#7，S04#16，S05#5，S05#12，… |
| T-010 | OFF | ACK_OK | IGNORED | STALE_OR_DUPLICATE_ACK | 2回: S09#4，S09#7 |
| T-011 | OFF | ACK_FAIL | ERROR | INVALID_COMMAND_ID | 2回: S09#2，S13#5 |
| T-012 | OFF | ACK_FAIL | SAFE_SIDE | ACTUATOR_FAILED | 1回: S08#2 |
| T-013 | OFF | ACK_FAIL | IGNORED | STALE_OR_DUPLICATE_ACK | 1回: S09#5 |
| T-014 | OFF | ACK_TIMEOUT | ERROR | INVALID_COMMAND_ID | 2回: S09#3，S13#6 |
| T-015 | OFF | ACK_TIMEOUT | SAFE_SIDE | ACTUATOR_NO_RESPONSE | 1回: S08#12 |
| T-016 | OFF | ACK_TIMEOUT | IGNORED | STALE_ACK_TIMEOUT | 1回: S09#6 |
| T-017 | OFF | RESET | IGNORED | NOT_IN_FAULT | 1回: S06#11 |
| T-018 | MANUAL | REQ_OFF | ACCEPTED | OK | 2回: S01#6，S08#11 |
| T-019 | MANUAL | REQ_MANUAL | ERROR | INVALID_BRIGHTNESS | 3回: S02#6，S02#7，S13#11 |
| T-020 | MANUAL | REQ_MANUAL | ACCEPTED | OK | 8回: S01#3，S01#4，S02#5，S11#2，… |
| T-021 | MANUAL | REQ_AUTO | ACCEPTED | OK | 4回: S04#7，S04#13，S09#18，S11#10 |
| T-022 | MANUAL | SAMPLE | ERROR | INVALID_SAMPLE | 1回: S04#4 |
| T-023 | MANUAL | SAMPLE | ACCEPTED | OK | 2回: S04#5，S05#3 |
| T-024 | MANUAL | INPUT_TIMEOUT | SAFE_SIDE | INPUT_TIMEOUT_SAFE_OFF | 1回: S05#4 |
| T-025 | MANUAL | ACK_OK | ERROR | INVALID_COMMAND_ID | 2回: S09#12，S13#8 |
| T-026 | MANUAL | ACK_OK | ACCEPTED | ACK_CONFIRMED | 15回: S01#2，S01#5，S02#4，S02#8，… |
| T-027 | MANUAL | ACK_OK | IGNORED | STALE_OR_DUPLICATE_ACK | 2回: S09#9，S09#16 |
| T-028 | MANUAL | ACK_FAIL | ERROR | INVALID_COMMAND_ID | 2回: S09#13，S13#9 |
| T-029 | MANUAL | ACK_FAIL | SAFE_SIDE | ACTUATOR_FAILED | 1回: S06#2 |
| T-030 | MANUAL | ACK_FAIL | IGNORED | STALE_OR_DUPLICATE_ACK | 2回: S09#10，S09#17 |
| T-031 | MANUAL | ACK_TIMEOUT | ERROR | INVALID_COMMAND_ID | 2回: S09#14，S13#10 |
| T-032 | MANUAL | ACK_TIMEOUT | SAFE_SIDE | ACTUATOR_NO_RESPONSE | 1回: S08#7 |
| T-033 | MANUAL | ACK_TIMEOUT | IGNORED | STALE_ACK_TIMEOUT | 1回: S09#11 |
| T-034 | MANUAL | RESET | IGNORED | NOT_IN_FAULT | 1回: S06#16 |
| T-035 | AUTO | REQ_OFF | ACCEPTED | OK | 2回: S04#15，S11#11 |
| T-036 | AUTO | REQ_MANUAL | ERROR | INVALID_BRIGHTNESS | 1回: S04#10 |
| T-037 | AUTO | REQ_MANUAL | ACCEPTED | OK | 2回: S04#11，S06#15 |
| T-038 | AUTO | REQ_AUTO | ACCEPTED | OK | 1回: S04#9 |
| T-039 | AUTO | SAMPLE | ERROR | INVALID_SAMPLE | 1回: S03#12 |
| T-040 | AUTO | SAMPLE | ACCEPTED | OK | 12回: S03#3，S03#4，S03#5，S03#7，… |
| T-041 | AUTO | INPUT_TIMEOUT | SAFE_SIDE | INPUT_TIMEOUT_SAFE_OFF | 1回: S05#11 |
| T-042 | AUTO | ACK_OK | ERROR | INVALID_COMMAND_ID | 1回: S09#19 |
| T-043 | AUTO | ACK_OK | ACCEPTED | ACK_CONFIRMED | 11回: S03#2，S03#6，S03#8，S03#10，… |
| T-044 | AUTO | ACK_OK | IGNORED | STALE_OR_DUPLICATE_ACK | 1回: S09#22 |
| T-045 | AUTO | ACK_FAIL | ERROR | INVALID_COMMAND_ID | 1回: S09#20 |
| T-046 | AUTO | ACK_FAIL | SAFE_SIDE | ACTUATOR_FAILED | 2回: S08#16，S09#26 |
| T-047 | AUTO | ACK_FAIL | IGNORED | STALE_OR_DUPLICATE_ACK | 1回: S09#23 |
| T-048 | AUTO | ACK_TIMEOUT | ERROR | INVALID_COMMAND_ID | 1回: S09#21 |
| T-049 | AUTO | ACK_TIMEOUT | SAFE_SIDE | ACTUATOR_NO_RESPONSE | 2回: S07#3，S10#4 |
| T-050 | AUTO | ACK_TIMEOUT | IGNORED | STALE_ACK_TIMEOUT | 1回: S09#24 |
| T-051 | AUTO | RESET | IGNORED | NOT_IN_FAULT | 1回: S06#14 |
| T-052 | FAULT | REQ_OFF | ACCEPTED | FAULT_OFF_REQUEST | 4回: S07#7，S07#9，S07#11，S08#18 |
| T-053 | FAULT | REQ_MANUAL | ERROR | INVALID_BRIGHTNESS | 1回: S06#4 |
| T-054 | FAULT | REQ_MANUAL | REJECTED | FAULT_ACTIVE | 1回: S06#3 |
| T-055 | FAULT | REQ_AUTO | REJECTED | FAULT_ACTIVE | 1回: S06#5 |
| T-056 | FAULT | SAMPLE | ERROR | INVALID_SAMPLE | 1回: S06#7 |
| T-057 | FAULT | SAMPLE | ACCEPTED | OK | 1回: S06#8 |
| T-058 | FAULT | INPUT_TIMEOUT | SAFE_SIDE | INPUT_TIMEOUT_SAFE_OFF | 1回: S07#5 |
| T-059 | FAULT | ACK_OK | ERROR | INVALID_COMMAND_ID | 1回: S09#27 |
| T-060 | FAULT | ACK_OK | ACCEPTED | ACK_CONFIRMED | 7回: S06#9，S07#10，S08#3，S08#8，… |
| T-061 | FAULT | ACK_OK | IGNORED | STALE_OR_DUPLICATE_ACK | 1回: S09#30 |
| T-062 | FAULT | ACK_FAIL | ERROR | INVALID_COMMAND_ID | 1回: S09#28 |
| T-063 | FAULT | ACK_FAIL | SAFE_SIDE | FAULT_OFF_FAILED | 2回: S07#4，S08#17 |
| T-064 | FAULT | ACK_FAIL | IGNORED | STALE_OR_DUPLICATE_ACK | 1回: S09#31 |
| T-065 | FAULT | ACK_TIMEOUT | ERROR | INVALID_COMMAND_ID | 1回: S09#29 |
| T-066 | FAULT | ACK_TIMEOUT | SAFE_SIDE | FAULT_OFF_NO_RESPONSE | 1回: S07#8 |
| T-067 | FAULT | ACK_TIMEOUT | IGNORED | STALE_ACK_TIMEOUT | 2回: S09#32，S09#34 |
| T-068 | FAULT | RESET | ACCEPTED | RESET_ACCEPTED | 7回: S06#10，S07#12，S08#4，S08#9，… |
| T-069 | FAULT | RESET | REJECTED | RECOVERY_CONDITION_NOT_MET | 2回: S06#6，S07#6 |
<!-- coverage:end -->

## 6. 要求IDとシナリオの対応

`lighting.md` §8 の全LGT要求ID（`check_golden.py --print requirements` の出力）．

<!-- requirements:begin -->
| 要求ID | シナリオ |
|---|---|
| LGT-001.1 | S01，S04，S08 |
| LGT-001.2 | S01，S03，S04，S11 |
| LGT-002.1 | S02，S04，S06，S13 |
| LGT-002.2 | S02，S13 |
| LGT-002.3 | S03，S04，S06，S13 |
| LGT-002.4 | S03，S04 |
| LGT-003.1 | S06 |
| LGT-003.2 | S06，S07，S08 |
| LGT-003.3 | S06，S07，S08，S10 |
| LGT-003.4 | S06，S07 |
| LGT-004.1 | M01，S05，S07 |
| LGT-004.2 | M01，M02，M03 |
| LGT-004.3 | S05 |
| LGT-005.1 | S01，S11 |
| LGT-005.2 | S01，S05，S10，S11，S12 |
| LGT-005.6 | M03，S07，S08，S10 |
| LGT-005.3 | S09 |
| LGT-005.4 | M03，S06，S07，S08 |
| LGT-005.5 | S09，S12，S13 |
| LGT-006.1 | S02，S09 |
| LGT-004.4 | M02，S02，S03，S04，S05，S06，S09，S13 |
<!-- requirements:end -->

LGT-006.1（ホスト直接呼出しと言語間境界の一致）は，本オラクルの全シナリオを差分テスト（E16-04）の入力として使う．表ではそのうち範囲外値を含むシナリオだけを対応付けた．`requires_wide_values` のシナリオ（S13）のうち，E16-01の符号化で表現できない値のイベントは§7.3により比較対象から除く．

## 7. 凍結の記録

- 凍結した版: 1.0.0
- 作成時点の基底コミット: `a22c88f970bb07309200261018f0fc9b656ac100`（develop）
- 根拠とした仕様: `docs/requirements/lighting.md` SHA-256 `17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f`，`docs/requirements/lighting-transitions.csv` SHA-256 `7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1`
- 凍結時点で，リポジトリに照明例題の実装（ベースラインA・B・D，KataDrive）は存在しない（`git ls-files` で `docs/`・`scripts/`・`.github/` と最上位の文書以外のファイルがないことを確認した）．実装より先に凍結した
- 期待値を変更する場合は，変更理由（仕様・遷移表の変更，またはオラクルの誤り）を記録し，版と下のハッシュを更新する．実装の出力に合わせて期待値を変えない

各ファイルのSHA-256（`check_golden.py --print hashes` の出力．検査器が実ファイルと照合する）:

<!-- hashes:begin -->
| ファイル | SHA-256 |
|---|---|
| `m01-input-deadline-boundary.jsonl` | `5b7dffb3875c940318628d87c87d4ea9f2484c0f7cef79f6fc0f664fa11d02dd` |
| `m02-error-does-not-refresh.jsonl` | `8dd0975a03c486be7f68031fcc9fdde18a64ce336b310036671037afe566b08d` |
| `m03-ack-deadline-boundary.jsonl` | `1d173ff22ff6494605d52f4d37848d11ae285d62ff4a3427b0d89276370269f4` |
| `s01-manual-basic.jsonl` | `7b384f8aaa78dac8e7b531289412ba0aa8cee61baf4f1fd010a798e6c2c4cbd7` |
| `s02-brightness-boundaries.jsonl` | `9a9a4c2cbfaf75ad9217f00513998c0a500cfcf6c9970fea54eb1b5b15feef18` |
| `s03-auto-conversion-boundaries.jsonl` | `1b9ff52c02baadb32c8f39dcf4aad6a99188619c543164d7e4f20d994da610a9` |
| `s04-mode-switching.jsonl` | `ac0d827fcf2ade136fa9077bf84d5df4f4ae3ea380eecc595f693bd377a1061e` |
| `s05-input-timeout.jsonl` | `310fdc014f9c760427fcd097561e0dbafc97c1640f39d07ac4fae094eb21c2cc` |
| `s06-fault-reject-and-reset.jsonl` | `10676d5c6e47c45d73a0961ded14fbbb0547f95510ae4e972483eb8564243ef6` |
| `s07-fault-off-retry.jsonl` | `3d02baf59a4cb6535183dae852085ca4692d94b71e57c4b9dc90dbde455e41dc` |
| `s08-fault-entry-each-state.jsonl` | `32c925a3f68810b22eaad7eba54bd37c09264406cfd18c63c38ba9d22f4b42de` |
| `s09-stale-duplicate-invalid-acks.jsonl` | `1c199d4165f31a8a7021cf557d60fa4049b7d7a7e8b679a2fe225d90799b03eb` |
| `s10-pending-not-replaced-no-response.jsonl` | `1cf8b471c143e82296d8a47ef73e37949e1b215cadff424f4d7fb25524f983c0` |
| `s11-follow-after-ack.jsonl` | `46f75158460f60854b3b3b068de2481d0808ae101f4505d62fafbb42c58bfdb1` |
| `s12-command-id-wrap.jsonl` | `fcac45d93267b2d1658d16b05a2a3ccfd645a1d3392159e369ed853cd9d87da3` |
| `s13-wide-out-of-range-values.jsonl` | `da748d2ce04c10ffeb6c0188121f015ed05b9cfffdaae8ec17d77e1068812f69` |
<!-- hashes:end -->

## 8. 既知の制限・未確認事項

- S12（指令IDの巡回）は `initial_state` の注入を必要とする．注入できない実装では65534回の発行が必要になり，本版には含めていない
- 判断オラクルは時刻を扱わない．期限監視と判断関数を組み合わせた時刻付きの統合シナリオ（例: S10 の時刻の目安）は，テスト実行器（E05-01）と再生器（E15-01）で扱う
- 時刻の巻き戻り，負値・小数・欠損値（アダプタの受信エラー）は対象外である（仕様§5.2・§7.1でアダプタの責務）
- 言語間境界の符号化（E16-01）が未確定のため，S13のどの値が境界で表現できるかは未確定である
- 期待値の誤りの可能性は残る．再導出による一致は，手の導出と遷移表の解釈が同じ誤りを持たないことを示すだけで，仕様自体の誤りは検出しない
