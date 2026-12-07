# 照明例題 ユビキタス言語（用語集）

状態: 初版（2026-12-07）．Issue E07-01（#71）の成果物．要求ID: `DDD-01`（枝番 `DDD-01.1`）．研究用の仮仕様（`docs/requirements/lighting.md` 確定版 v1）に対する用語集であり，実車・量産品の用語や仕様ではない．

対になる文書: [`lighting-context-map.md`](lighting-context-map.md)（境界づけられたコンテキスト，不変条件の所有者，外部契約）．本書の「所有」列のコンテキストIDはその§2で定義する．

## 1. 位置付けと規則

- 本書は，要求文書（`docs/requirements/lighting.md`，遷移表 `lighting-transitions.csv`）の語と，コード識別子（Rust）・C ABI名・ゴールデン入力列（`testdata/golden/`）の項目名との対応を定める．
- **用語の正本は要求文書である．** 本書は要求文書の定義を言い換えず参照し（「定義」列の多くは `lighting.md` §2の要約），要求文書に定義のない語（例: 「イベント処理手順」）だけを本書で定義する．要求文書と本書が食い違う場合は要求文書を正とし，本書を直す．
- **コード識別子（Rust）とC ABI名は提案である（事実: 2026-12-07時点でコードは存在しない）．** 実装（E07-02，E07-03，E08-01）とC ABI契約（E16-01）はこの名前を出発点とする．別の名前を採る場合は，そのPRで本書の対応を更新する．C ABIの型の幅・タグ値・エラーコード・版管理はE16-01で決め，本書は名前の対応だけを置く．
- ゴールデン入力列の項目名（`testdata/golden/README.md` §2，形式版 1.0.0）は既に存在する事実であり，本書はそれに合わせる．
- 命名の規則（提案）:
  - Rust: 型と列挙子は `UpperCamelCase`，関数とフィールドは `snake_case`，要求文書の英大文字ID（`REQ_MANUAL`，`INVALID_BRIGHTNESS` 等）は `UpperCamelCase` の列挙子へ機械的に対応させる（`REQ_MANUAL` → `ReqManual`）．
  - C ABI: 型・関数は `katadrive_lighting_` で始め（型は `_t` で終える），定数は `KATADRIVE_LIGHTING_<分類>_<要求文書のID>` とする（例: `KATADRIVE_LIGHTING_EVENT_REQ_MANUAL`）．公開ヘッダ名 `include/katadrive_lighting.h` と接頭辞 `katadrive_` は `docs/adoption/adoption-gates.md`（AG-02）と `docs/adoption/adoption-path.md`（R6）の記載に合わせた．
- 「要求文中の形」列は，`lighting.md` §8の要求文に現れる表記（活用形を含む）を `／` で区切って並べる．§3の対応表と機械検査はこの列を使う．要求文に現れない語は「—」とする．
- 「所有」列は，その語を定義し変更を決めるコンテキストである．他のコンテキストはその語を同じ意味で使う．

## 2. 用語集

### 2.1 値・単位・範囲

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-001 | 輝度 | 輝度 | 照明の出力の強さ．単位は％，0〜100の整数（両端を含む）．0は消灯を意味する（`lighting.md` §2，§5.2） | BC-LC | `Brightness` | 値はイベント・指令・状態の各フィールドで運ぶ（独立した型名はE16-01） | `brightness`，`mode_param`，`confirmed_output` の値 |
| UL-002 | 要求輝度 | 要求輝度 | REQ_MANUALが運ぶ輝度の値．範囲検査の前の非負整数であり，101以上もそのまま照明制御へ届く（§5.2） | BC-LC | `LightingEvent::ReqManual { brightness }`（検査前の整数） | `katadrive_lighting_event_t` の `brightness` | `event.brightness` |
| UL-003 | 手動輝度 | 手動輝度 | MANUALで利用者が指定した輝度．MANUALのパラメータ | BC-LC | `RequestedMode::Manual(Brightness)` | `katadrive_lighting_state_t` の `mode_param` | `mode_param`（MANUAL） |
| UL-004 | 自動輝度 | 自動輝度 | AUTOで照度から換算式で求めた輝度．20〜80の整数．AUTOのパラメータ | BC-LC | `AutoBrightness`，`RequestedMode::Auto(AutoBrightness)` | `katadrive_lighting_state_t` の `mode_param` | `mode_param`（AUTO） |
| UL-005 | 換算式 | 換算式 | 自動輝度 ＝ 20 ＋ ⌊60 × min(照度, 1000) ÷ 1000⌋（整数演算のみ．§5.2） | BC-LC | `auto_brightness(Lux) -> AutoBrightness` | — | — |
| UL-006 | 切り捨て | 切り捨て | 0以上の値の小数部を除くこと．換算式で使う唯一の丸め | BC-LC | `AutoBrightness::from_lux` の `checked_div`（`numeric-spec.md` NUM-06） | — | — |
| UL-007 | 丸め | 丸め | 範囲外や小数の値を近い値へ変えること．輝度・照度・指令IDでは禁止（LGT-002.2） | BC-LC | （該当する関数を作らない） | — | — |
| UL-008 | 飽和 | 飽和 | 範囲外の値を上限・下限へ置き換えること．禁止（LGT-002.2） | BC-LC | （`clamp`・`saturating_*` を値の構築に使わない） | — | — |
| UL-009 | 範囲 | 範囲／範囲内／範囲外 | 値域（両端を含む）．輝度0〜100，照度0〜100000，指令ID1〜65535，自動輝度20〜80．範囲外の非負整数はERRORの判断を受ける | BC-LC | 各値型の `TryFrom`（`Brightness::try_from` 等．E07-02） | — | — |
| UL-010 | 整数 | 整数 | 0以上の整数．負値・小数・欠損は入力受信の受信エラーとし照明制御へ渡さない（§7.1） | BC-IN | 符号なし整数型．イベントの値は `u32`（`numeric-spec.md` §3） | 固定幅の符号なし整数（幅はE16-01） | JSONの数値 |
| UL-011 | 照度 | 照度 | 環境光の明るさ．単位はlx，0〜100000の整数 | BC-LC | `Lux` | `katadrive_lighting_event_t` の `lux` | `event.lux`，`last_lux` |
| UL-012 | 環境光サンプル | — | 照度センサーの値1件．SAMPLEイベントとして届く | BC-IN | `LightingEvent::Sample { lux }` | `KATADRIVE_LIGHTING_EVENT_SAMPLE` | `event.type: "SAMPLE"` |
| UL-013 | 最終環境光 | — | 最後に受理した照度，または未受信 | BC-LC | `LightingState::last_lux: Option<Lux>` | `katadrive_lighting_state_t` の `last_lux` と有無の表現（E16-01） | `last_lux` |
| UL-014 | 未受信 | — | 最終環境光が無いこと．AUTOへの遷移では照度0とみなし自動輝度20とする | BC-LC | `None`（`last_lux`） | 有無の表現はE16-01 | `last_lux: null` |
| UL-015 | ms | ms | 時刻・経過時間・期限の単位（ミリ秒）．0以上の整数 | BC-DL | 名前の接尾辞 `_ms`（例: `now_ms`），型 `TimestampMs`（時刻）・`DurationMs`（経過時間・期限）（`kd-lighting-app`，`numeric-spec.md` §3） | 名前の接尾辞 `_ms` | `t_ms`，`input_deadline_ms`，`ack_deadline_ms` |
| UL-016 | 値 | 値 | イベントが運ぶ数値（要求輝度・照度・指令ID）．LGT-006.1では「両方の経路で表現できる値」を比較対象とする | BC-LC | イベントのフィールド | イベントのフィールド | `event` のフィールド |

### 2.2 状態

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-020 | 状態 | 状態 | 照明制御の状態．要求モード・確認済み出力・保留中指令・最終環境光・次の指令IDの組（§4） | BC-LC | `LightingState` | `katadrive_lighting_state_t` | `state`，`initial_state` |
| UL-021 | 状態変数 | 状態変数 | 状態を構成する5つの変数の各々 | BC-LC | `LightingState` のフィールド | `katadrive_lighting_state_t` のフィールド | `state` のキー |
| UL-022 | 要求モード | 要求モード | 照明制御が目標とする運転モード．OFF・MANUAL・AUTO・FAULTのちょうど一つ．物理的な出力ではない | BC-LC | `RequestedMode` | `katadrive_lighting_mode_t` | `mode` |
| UL-023 | OFF（要求モード） | OFF | 消灯を要求している要求モード．パラメータを持たない．指令のOFF（UL-103）・イベントREQ_OFF（UL-053）と区別する（§4） | BC-LC | `RequestedMode::Off` | `KATADRIVE_LIGHTING_MODE_OFF` | `mode: "OFF"` |
| UL-024 | MANUAL | MANUAL | 手動輝度を要求している要求モード | BC-LC | `RequestedMode::Manual` | `KATADRIVE_LIGHTING_MODE_MANUAL` | `mode: "MANUAL"` |
| UL-025 | AUTO | AUTO | 自動輝度を要求している要求モード | BC-LC | `RequestedMode::Auto` | `KATADRIVE_LIGHTING_MODE_AUTO` | `mode: "AUTO"` |
| UL-026 | FAULT | FAULT | アクチュエータの故障を検出し，消灯を要求している要求モード．故障理由を持つ．本例題の「故障」は機器の失敗応答・無応答の検出を指し，機能安全上の故障の扱いを意味しない | BC-LC | `RequestedMode::Fault(FaultReason)` | `KATADRIVE_LIGHTING_MODE_FAULT` | `mode: "FAULT"` |
| UL-027 | パラメータ | パラメータ | 要求モードが持つ値（手動輝度・自動輝度・故障理由）．OFFは持たない | BC-LC | 列挙子のフィールド | `katadrive_lighting_state_t` の `mode_param` | `mode_param` |
| UL-028 | 故障理由 | 故障理由 | FAULTのパラメータ．ACTUATOR_FAILED（失敗応答）またはACTUATOR_NO_RESPONSE（応答期限切れ） | BC-LC | `FaultReason::{ActuatorFailed, ActuatorNoResponse}` | `katadrive_lighting_fault_reason_t`，`KATADRIVE_LIGHTING_FAULT_ACTUATOR_FAILED` 等 | `mode_param`（FAULT） |
| UL-029 | 確認済み出力 | 確認済み出力 | アクチュエータの成功応答で確認できた輝度，または不明．要求モードとは別の状態変数（LGT-005.1） | BC-LC | `LightingState::confirmed_output: Option<Brightness>` | `katadrive_lighting_state_t` の `confirmed_output` と有無の表現 | `confirmed_output` |
| UL-030 | 不明 | 不明 | 確認済み出力が無いこと．初期値，および一致した失敗応答・応答期限切れの後の値 | BC-LC | `None`（`confirmed_output`） | 有無の表現はE16-01 | `confirmed_output: null` |
| UL-031 | 保留中指令 | 保留中指令 | 発行済みで，応答も応答期限切れもまだ処理していない指令．最大1件．指令IDと目標輝度の組 | BC-LC | `PendingCommand { id, brightness }`，`LightingState::pending: Option<PendingCommand>` | `katadrive_lighting_state_t` の `pending` | `pending` |
| UL-032 | 保留中 | 保留中 | 保留中指令がある状態．この間は新しい指令を発行しない | BC-LC | `pending.is_some()` | — | `pending` が非null |
| UL-033 | なし | なし | 保留中指令が無いこと（`lighting.md` §4）．指令の「指令IDなし」（0）とは別の語として扱う | BC-LC | `None`（`pending`） | 有無の表現はE16-01 | `pending: null` |
| UL-034 | 指令ID | 指令ID | 発行した指令を識別する1〜65535の整数．0は使わない．65535の次は1 | BC-LC | `CommandId` | 各構造体の `command_id` | `command_id` |
| UL-035 | 次の指令ID | — | 次に発行する指令に割り当てる指令ID．初期値1 | BC-LC | `LightingState::next_command_id: CommandId` | `katadrive_lighting_state_t` の `next_command_id` | `next_command_id` |
| UL-036 | 目標出力 | 目標出力 | 要求モードから決まる輝度．OFF・FAULTでは0，MANUALでは手動輝度，AUTOでは自動輝度 | BC-LC | `RequestedMode::target_output() -> Brightness`（0を含む） | — | — |
| UL-037 | 目標 | 目標 | 要求モードが目指す出力．「消灯を目標とする」は目標出力を0にすること | BC-LC | （`target_output` の値） | — | — |
| UL-038 | 消灯 | 消灯 | 輝度0の出力，またはそれを目標とすること | BC-LC | 輝度0 | — | — |
| UL-039 | 点灯 | 点灯 | 輝度1以上の出力，またはそれを目標とすること | BC-LC | 輝度1〜100．SETの輝度は `OnBrightness`（1〜100．E07-02） | — | — |
| UL-040 | 復帰条件 | 復帰条件 | 保留中指令がなく，確認済み出力が0（消灯を確認済み）であること．遷移表の条件 RECOVERY_CONDITION | BC-LC | `LightingState::recovery_condition_met() -> bool` | — | — |

### 2.3 イベント

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-050 | イベント | イベント | 照明制御へ1つずつ渡す入力．9種類（§5.1） | BC-LC | `LightingEvent` | `katadrive_lighting_event_t`，種別は `katadrive_lighting_event_kind_t` | `event`，`event.type` |
| UL-051 | イベント列 | イベント列 | 同じ初期状態から順に渡すイベントの並び．ゴールデン入力列の1シナリオ | BC-LC | イベントのスライス | イベントの配列（所有と寿命はE16-01） | `kind: "step"` の行の並び |
| UL-052 | 要求 | 要求 | REQ_OFF・REQ_MANUAL・REQ_AUTOの総称．入力期限の起点を更新しうる | BC-LC | `LightingEvent::{ReqOff, ReqManual, ReqAuto}` | — | `event_kind: "REQUEST"` |
| UL-053 | REQ_OFF | REQ_OFF | 消灯の要求 | BC-LC | `LightingEvent::ReqOff` | `KATADRIVE_LIGHTING_EVENT_REQ_OFF` | `"REQ_OFF"` |
| UL-054 | REQ_MANUAL | REQ_MANUAL | 手動点灯の要求．要求輝度を運ぶ | BC-LC | `LightingEvent::ReqManual` | `KATADRIVE_LIGHTING_EVENT_REQ_MANUAL` | `"REQ_MANUAL"` |
| UL-055 | REQ_AUTO | REQ_AUTO | 自動点灯の要求 | BC-LC | `LightingEvent::ReqAuto` | `KATADRIVE_LIGHTING_EVENT_REQ_AUTO` | `"REQ_AUTO"` |
| UL-056 | SAMPLE | SAMPLE | 環境光サンプルの受信．照度を運ぶ | BC-LC | `LightingEvent::Sample` | `KATADRIVE_LIGHTING_EVENT_SAMPLE` | `"SAMPLE"`，`event_kind: "SAMPLE"` |
| UL-057 | INPUT_TIMEOUT | INPUT_TIMEOUT | 入力期限切れ．期限監視が生成する | BC-LC | `LightingEvent::InputTimeout` | `KATADRIVE_LIGHTING_EVENT_INPUT_TIMEOUT` | `"INPUT_TIMEOUT"` |
| UL-058 | ACK_OK | — | 指令の成功応答．指令IDを運ぶ | BC-LC | `LightingEvent::AckOk { command_id }` | `KATADRIVE_LIGHTING_EVENT_ACK_OK` | `"ACK_OK"` |
| UL-059 | ACK_FAIL | — | 指令の失敗応答．指令IDを運ぶ | BC-LC | `LightingEvent::AckFail { command_id }` | `KATADRIVE_LIGHTING_EVENT_ACK_FAIL` | `"ACK_FAIL"` |
| UL-060 | ACK_TIMEOUT | — | 応答期限切れ．指令IDを運ぶ．期限監視が生成する | BC-LC | `LightingEvent::AckTimeout { command_id }` | `KATADRIVE_LIGHTING_EVENT_ACK_TIMEOUT` | `"ACK_TIMEOUT"` |
| UL-061 | RESET | RESET | 故障からの復帰要求 | BC-LC | `LightingEvent::Reset` | `KATADRIVE_LIGHTING_EVENT_RESET` | `"RESET"` |
| UL-062 | 入力 | 入力 | 要求とSAMPLEの総称．入力期限の監視対象であり，入力受信が受け取る | BC-IN | — | — | `event_kind` が REQUEST・SAMPLE |
| UL-063 | 最後の有効入力 | 最後の有効入力 | 判断種別がERROR以外となった最後の要求またはSAMPLE．入力期限の起点（§5.4，§7.4） | BC-DL | `DeadlineMonitor` の入力起点 | — | m系オラクルの `notify` |
| UL-064 | 入力回復 | 入力回復 | 入力期限切れの後に入力が再び届くこと．自動では点灯に戻らない（LGT-004.3） | BC-LC | — | — | — |
| UL-065 | 応答 | 応答 | アクチュエータが指令IDごとに1回返す結果．成功応答または失敗応答 | BC-ACT | （照明制御側では ACK_OK・ACK_FAIL のイベント） | — | — |
| UL-066 | 成功応答 | 成功応答 | 「その指令の目標輝度を出力した」ことを示す応答．ACK_OK | BC-ACT | `LightingEvent::AckOk` | `KATADRIVE_LIGHTING_EVENT_ACK_OK` | `"ACK_OK"` |
| UL-067 | 失敗応答 | 失敗応答 | 指令の実行に失敗したことを示す応答．ACK_FAIL | BC-ACT | `LightingEvent::AckFail` | `KATADRIVE_LIGHTING_EVENT_ACK_FAIL` | `"ACK_FAIL"` |
| UL-068 | 失敗 | 失敗 | 機器が失敗応答を返すこと．判断種別のERROR（UL-086）とは別の語 | BC-ACT | — | — | — |
| UL-069 | 無応答 | 無応答 | 機器が応答期限内に応答を返さないこと．応答期限切れとして観測される | BC-ACT | — | — | — |
| UL-070 | 期限切れ | — | 決められた時間内に入力または応答が届かなかったこと．期限監視が検出しイベントとして通知する | BC-DL | — | — | `expect_generated` |
| UL-071 | 応答期限切れ | 応答期限切れ | 応答期限内に応答が無かったこと．ACK_TIMEOUT | BC-DL | `LightingEvent::AckTimeout` | `KATADRIVE_LIGHTING_EVENT_ACK_TIMEOUT` | `"ACK_TIMEOUT"` |
| UL-072 | 入力期限切れ | — | 入力期限内に有効な入力が無かったこと．INPUT_TIMEOUT | BC-DL | `LightingEvent::InputTimeout` | `KATADRIVE_LIGHTING_EVENT_INPUT_TIMEOUT` | `"INPUT_TIMEOUT"` |
| UL-073 | 重複 | 重複 | 同じ応答・要求が2回以上届くこと．応答の重複は一致しない応答としてIGNOREDになる | BC-LC | — | — | — |
| UL-074 | 遅延 | 遅延 | 応答が解消済みの指令に対して後から届くこと．一致しない応答としてIGNOREDになる | BC-LC | — | — | — |
| UL-075 | 順序違い | 順序違い | 応答の到着順が指令の発行順と異なること．一致しない応答としてIGNOREDになる | BC-LC | — | — | — |

### 2.4 判断と理由コード

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-080 | 判断 | 判断 | 1つのイベントに対する照明制御の結果．判断種別・次状態・指令・理由コードの組 | BC-LC | `Decision` | `katadrive_lighting_decision_t` | `expect` |
| UL-081 | 判断種別 | 判断種別 | ACCEPTED・SAFE_SIDE・REJECTED・IGNORED・ERRORの5種（§5.5） | BC-LC | `DecisionKind` | `katadrive_lighting_decision_kind_t` | `expect.decision`，m系の `decision` |
| UL-082 | ACCEPTED | — | イベントを受理し通常の規則で処理した | BC-LC | `DecisionKind::Accepted` | `KATADRIVE_LIGHTING_DECISION_ACCEPTED` | `"ACCEPTED"` |
| UL-083 | SAFE_SIDE | SAFE_SIDE | 期限切れ・応答失敗を検出し，消灯を目標とした．エラーではない | BC-LC | `DecisionKind::SafeSide` | `KATADRIVE_LIGHTING_DECISION_SAFE_SIDE` | `"SAFE_SIDE"` |
| UL-084 | REJECTED | REJECTED | 値は正しいが現在の状態では許可しない．状態を変えず指令を出さない | BC-LC | `DecisionKind::Rejected` | `KATADRIVE_LIGHTING_DECISION_REJECTED` | `"REJECTED"` |
| UL-085 | IGNORED | IGNORED | 重複・遅延・不要なイベント．状態を変えず指令を出さない | BC-LC | `DecisionKind::Ignored` | `KATADRIVE_LIGHTING_DECISION_IGNORED` | `"IGNORED"` |
| UL-086 | ERROR | ERROR | イベントの値が仕様の範囲外．状態を変えず指令を出さない | BC-LC | `DecisionKind::Error` | `KATADRIVE_LIGHTING_DECISION_ERROR` | `"ERROR"` |
| UL-087 | 安全側判断 | 安全側判断／安全側の判断 | 判断種別SAFE_SIDEの判断．正常な判断でありエラーではない | BC-LC | `DecisionKind::SafeSide` の判断 | — | — |
| UL-088 | エラー | エラー／Error | 判断種別ERRORの判断．入力受信の受信エラー（UL-091）やRustの `Result::Err` 一般とは区別する | BC-LC | `DecisionKind::Error` の判断 | — | — |
| UL-089 | 拒否 | — | 判断種別REJECTEDの判断 | BC-LC | `DecisionKind::Rejected` の判断 | — | — |
| UL-090 | 無視 | — | 判断種別IGNOREDの判断 | BC-LC | `DecisionKind::Ignored` の判断 | — | — |
| UL-091 | 受信エラー | — | 負値・小数・欠損の値を受けた入力受信が，照明制御へ渡さずに記録すること．照明制御の判断ではない（§5.2，§7.1） | BC-IN | `InputReceiver` のエラー型（E15-01等で定める） | ABIの戻り値のエラーコード（E16-01） | — |
| UL-092 | 理由コード | — | 判断の理由を示すコード．17種（§5.5，下表） | BC-LC | `ReasonCode` | `katadrive_lighting_reason_t` | `expect.reason` |
| UL-093 | 遷移 | 遷移 | 要求モードの種類が変わること．遷移表の next_state 列 | BC-LC | `decide` が返す次状態 | — | `expect.state.mode` |
| UL-094 | 遷移表 | — | 全状態×全イベントの36組を網羅する表（69行）．`lighting-transitions.csv` | BC-LC | （E11系の抽出対象） | — | `expect.row` |
| UL-095 | 条件 | — | 遷移表の guard 列．ALWAYS・OTHERWISE・BRIGHTNESS_OUT_OF_RANGE・LUX_OUT_OF_RANGE・COMMAND_ID_OUT_OF_RANGE・MATCHES_PENDING・RECOVERY_CONDITION | BC-LC | `decide` 内の判定（関数として切り出す場合は `matches_pending` 等） | — | — |

理由コード（`lighting.md` §5.5の全17種）:

| ID | 用語 | 要求文中の形 | 判断種別 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-R01 | OK | — | ACCEPTED | BC-LC | `ReasonCode::Ok` | `KATADRIVE_LIGHTING_REASON_OK` | `"OK"` |
| UL-R02 | ACK_CONFIRMED | — | ACCEPTED | BC-LC | `ReasonCode::AckConfirmed` | `KATADRIVE_LIGHTING_REASON_ACK_CONFIRMED` | `"ACK_CONFIRMED"` |
| UL-R03 | FAULT_OFF_REQUEST | — | ACCEPTED | BC-LC | `ReasonCode::FaultOffRequest` | `KATADRIVE_LIGHTING_REASON_FAULT_OFF_REQUEST` | `"FAULT_OFF_REQUEST"` |
| UL-R04 | RESET_ACCEPTED | — | ACCEPTED | BC-LC | `ReasonCode::ResetAccepted` | `KATADRIVE_LIGHTING_REASON_RESET_ACCEPTED` | `"RESET_ACCEPTED"` |
| UL-R05 | INPUT_TIMEOUT_SAFE_OFF | — | SAFE_SIDE | BC-LC | `ReasonCode::InputTimeoutSafeOff` | `KATADRIVE_LIGHTING_REASON_INPUT_TIMEOUT_SAFE_OFF` | `"INPUT_TIMEOUT_SAFE_OFF"` |
| UL-R06 | ACTUATOR_FAILED | — | SAFE_SIDE | BC-LC | `ReasonCode::ActuatorFailed` | `KATADRIVE_LIGHTING_REASON_ACTUATOR_FAILED` | `"ACTUATOR_FAILED"` |
| UL-R07 | ACTUATOR_NO_RESPONSE | — | SAFE_SIDE | BC-LC | `ReasonCode::ActuatorNoResponse` | `KATADRIVE_LIGHTING_REASON_ACTUATOR_NO_RESPONSE` | `"ACTUATOR_NO_RESPONSE"` |
| UL-R08 | FAULT_OFF_FAILED | — | SAFE_SIDE | BC-LC | `ReasonCode::FaultOffFailed` | `KATADRIVE_LIGHTING_REASON_FAULT_OFF_FAILED` | `"FAULT_OFF_FAILED"` |
| UL-R09 | FAULT_OFF_NO_RESPONSE | — | SAFE_SIDE | BC-LC | `ReasonCode::FaultOffNoResponse` | `KATADRIVE_LIGHTING_REASON_FAULT_OFF_NO_RESPONSE` | `"FAULT_OFF_NO_RESPONSE"` |
| UL-R10 | FAULT_ACTIVE | FAULT_ACTIVE | REJECTED | BC-LC | `ReasonCode::FaultActive` | `KATADRIVE_LIGHTING_REASON_FAULT_ACTIVE` | `"FAULT_ACTIVE"` |
| UL-R11 | RECOVERY_CONDITION_NOT_MET | — | REJECTED | BC-LC | `ReasonCode::RecoveryConditionNotMet` | `KATADRIVE_LIGHTING_REASON_RECOVERY_CONDITION_NOT_MET` | `"RECOVERY_CONDITION_NOT_MET"` |
| UL-R12 | NOT_IN_FAULT | — | IGNORED | BC-LC | `ReasonCode::NotInFault` | `KATADRIVE_LIGHTING_REASON_NOT_IN_FAULT` | `"NOT_IN_FAULT"` |
| UL-R13 | STALE_OR_DUPLICATE_ACK | — | IGNORED | BC-LC | `ReasonCode::StaleOrDuplicateAck` | `KATADRIVE_LIGHTING_REASON_STALE_OR_DUPLICATE_ACK` | `"STALE_OR_DUPLICATE_ACK"` |
| UL-R14 | STALE_ACK_TIMEOUT | — | IGNORED | BC-LC | `ReasonCode::StaleAckTimeout` | `KATADRIVE_LIGHTING_REASON_STALE_ACK_TIMEOUT` | `"STALE_ACK_TIMEOUT"` |
| UL-R15 | INVALID_BRIGHTNESS | INVALID_BRIGHTNESS | ERROR | BC-LC | `ReasonCode::InvalidBrightness` | `KATADRIVE_LIGHTING_REASON_INVALID_BRIGHTNESS` | `"INVALID_BRIGHTNESS"` |
| UL-R16 | INVALID_SAMPLE | INVALID_SAMPLE | ERROR | BC-LC | `ReasonCode::InvalidSample` | `KATADRIVE_LIGHTING_REASON_INVALID_SAMPLE` | `"INVALID_SAMPLE"` |
| UL-R17 | INVALID_COMMAND_ID | INVALID_COMMAND_ID | ERROR | BC-LC | `ReasonCode::InvalidCommandId` | `KATADRIVE_LIGHTING_REASON_INVALID_COMMAND_ID` | `"INVALID_COMMAND_ID"` |

理由コードの意味は `lighting.md` §5.5を正とし，本書では繰り返さない．理由コードのIDは `UL-R` で始める．

### 2.5 指令

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-120 | 指令 | 指令 | 照明制御がアクチュエータへ送る出力要求．NO_CHANGE・SET・OFFの3種 | BC-LC | `Command` | `katadrive_lighting_command_t`，種別は `katadrive_lighting_command_kind_t` | `expect.command` |
| UL-121 | NO_CHANGE | — | 指令を出さないこと．直前の指令による出力を維持する．アダプタは何も送らない | BC-LC | `Command::NoChange` | `KATADRIVE_LIGHTING_COMMAND_NO_CHANGE` | `{"kind":"NO_CHANGE"}` |
| UL-122 | SET | — | 輝度1〜100で点灯する指令．指令IDと輝度を運ぶ．0のSETは存在しない | BC-LC | `Command::Set { id, brightness }`（`brightness` は `OnBrightness`．E07-02） | `KATADRIVE_LIGHTING_COMMAND_SET` | `{"kind":"SET",...}` |
| UL-123 | OFF（指令） | — | 消灯する指令．指令IDを運ぶ．要求モードのOFF（UL-023）と区別する | BC-LC | `Command::Off { id }` | `KATADRIVE_LIGHTING_COMMAND_OFF` | `{"kind":"OFF",...}` |
| UL-124 | 消灯指令 | 消灯指令 | OFFの指令 | BC-LC | `Command::Off` | `KATADRIVE_LIGHTING_COMMAND_OFF` | `"kind":"OFF"` |
| UL-125 | 発行された指令 | — | SETまたはOFF（NO_CHANGE以外）．機器へ送る対象であり，指令IDを持つ | BC-LC | `IssuedCommand`（`Command` からNO_CHANGEを除いた型．出力Portの引数） | — | — |
| UL-126 | CMD(t) | CMD(0) | 目標輝度tについて指令を決める規則（§5.3の規則1〜3）．保留中ならNO_CHANGE，確認済み出力＝tならNO_CHANGE，それ以外は新しい指令を発行する | BC-LC | `command_for(&mut LightingState, target: Brightness) -> Command` | — | — |
| UL-127 | 自動再送 | 自動再送 | 失敗・無応答の指令を明示的な要求なしに再び送ること．禁止（RT-01，LGT-005.4） | BC-LC | （該当する処理を作らない） | — | — |
| UL-128 | 自動で | 自動で | 明示的な要求（REQ_OFF・REQ_MANUAL・REQ_AUTO）なしに，の意．「自動で発行しない」「自動では点灯に戻らない」．AUTOの自動輝度の「自動」とは別 | BC-LC | — | — | — |

### 2.6 期限と時刻

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-130 | 期限監視 | 期限監視 | 明示的に与えられた時刻で入力期限と応答期限を監視し，期限切れイベントを生成するコンテキストとその部品．照明制御の状態を参照しない | BC-DL | `DeadlineMonitor` | — | m系オラクル（`format: "katadrive.golden.lighting.deadline_monitor"`） |
| UL-131 | 入力期限 | — | T_IN＝500 ms（仮値）．最後の有効入力からの経過時間がこれ以上でINPUT_TIMEOUTを1回生成 | BC-DL | `DeadlineConfig::input_deadline_ms` | — | `input_deadline_ms` |
| UL-132 | 応答期限 | 応答期限 | T_ACK＝200 ms（仮値）．指令の発行からの経過時間がこれ以上で未応答ならACK_TIMEOUTを1回生成 | BC-DL | `DeadlineConfig::ack_deadline_ms` | — | `ack_deadline_ms` |
| UL-133 | 起点 | — | 期限の経過時間を数え始める時刻．入力期限では起動時刻または最後の有効入力の時刻，応答期限では指令の発行時刻 | BC-DL | `DeadlineMonitor` の内部状態 | — | `start_t_ms` |
| UL-134 | 時刻 | — | 単調増加の整数（ms）．時刻源アダプタが読み，期限監視へ引数で渡す．照明制御は受け取らない | BC-DL | `now_ms` 引数，`TimeSource::now_ms()` | — | `t_ms` |
| UL-135 | 経過 | 経過 | 起点からの時刻の差．「経過時間」 | BC-DL | `TimestampMs::elapsed_since`（`checked_sub`．巻き戻りは `TimeError::Reversed`．`numeric-spec.md` NUM-08） | — | — |
| UL-136 | 周期 | 周期 | 入力信号が届く間隔．100 ms（仮値）．照明制御は周期を前提にしない | BC-IN | （統合契約に記録．RT-03） | — | — |
| UL-137 | 期限監視への通知 | — | 各イベントの判断の後に，イベントの種類・時刻・判断種別・発行した指令IDを期限監視へ渡すこと（§7.4） | BC-DL | `DeadlineNotice`，`DeadlineMonitor::notify` | — | m系の `kind: "notify"` |

### 2.7 境界・構成・文書

| ID | 用語 | 要求文中の形 | 定義 | 所有 | Rust（提案） | C ABI（提案） | ゴールデン形式 |
|---|---|---|---|---|---|---|---|
| UL-140 | 機器 | 機器 | 指令を受けて出力し，応答を返すアクチュエータ（卓上LED）．システムの外部 | BC-ACT | `ActuatorDriver` が扱う外部 | — | — |
| UL-141 | 照度センサー | — | 照度を測る外部の機器 | BC-IN | `InputReceiver` が扱う外部 | — | — |
| UL-142 | 判断関数 | — | 状態とイベントから判断を返す純粋な関数．時刻・I/O・待ち時間を持たない | BC-LC | `decide(&LightingState, LightingEvent) -> Decision` | `katadrive_lighting_decide`（関数名の案．引数の形はE16-01） | — |
| UL-143 | イベント処理手順 | — | 1イベントを処理する手順．判断関数を呼び，発行された指令を出力Portへ渡し，期限監視へ通知する．`lighting.md` §7.4の「照明制御を呼び出すアダプタ（各実装の組立て部分）」を本書ではこの名前で呼ぶ（[`lighting-context-map.md`](lighting-context-map.md) §4） | BC-LC | `LightingShell`（`application` 層．メソッド `step`） | — | — |
| UL-144 | 出力Port | — | イベント処理手順が発行された指令を渡す口．`application` 層が所有する `trait`（ADR-0004） | BC-LC | `ActuatorPort`，`DeadlinePort` | — | — |
| UL-145 | ホスト直接呼出し | ホスト直接呼出し | Rustのホストから判断関数（またはイベント処理手順）を直接呼ぶ経路 | BC-LC | `decide` の直接呼出し | — | — |
| UL-146 | 言語間境界 | 言語間境界 | 判断関数を他言語（C）のホストから呼べる形で公開する境界．C ABI | BC-ABI | `adapter` 層のC ABI境界モジュール | `katadrive_lighting_*` 全体，公開ヘッダ `include/katadrive_lighting.h` | — |
| UL-147 | 呼出し経路 | 呼出し経路／経路 | ホスト直接呼出しと言語間境界経由の別 | BC-ABI | — | — | `requires_wide_values` |
| UL-148 | 比較対象 | 比較対象 | LGT-006.1で両経路の判断を比べるイベント列．両方の経路で表現できる値のものに限る | BC-ABI | — | — | `requires_wide_values: false` のシナリオと境界で表現できる範囲外値 |
| UL-149 | 仕様書 | 仕様書 | 最上位仕様 `docs/katadrive_agent_spec_v0.2.md` | — | — | — | — |
| UL-150 | 例題 | 例題 | 照明例題．車室内の装飾用アンビエント照明（単一の調光チャネル）の指令判断．研究用の仮仕様 | — | 例題のcrateは `examples/<例題名>/`（ADR-0004 §2．名前はE04-02） | `katadrive_lighting` | `spec` |
| UL-151 | 判断記録 | — | 判断・指令・応答を区別して記録すること（SIM-01） | BC-REC | `DecisionRecorder`（E15-01） | — | — |

### 2.8 DDDの用語

本書で使うDDDの用語の意味は次のとおりとする．出典の要約は§6．

| ID | 用語 | 要求文中の形 | 本書での意味 | 所有 |
|---|---|---|---|---|
| UL-160 | ユビキタス言語 | ユビキタス言語 | 要求文書・コード・テスト・C ABIで同じ意味で使う語の集合．本書 | — |
| UL-161 | 境界づけられたコンテキスト | 境界づけられたコンテキスト | 同じ語が同じ意味を持つ範囲と，その範囲の責務．`lighting-context-map.md` §2 | — |
| UL-162 | 不変条件 | 不変条件 | 状態・値・判断が常に満たすべき条件．`lighting-context-map.md` §5 | — |
| UL-163 | 所有者 | 所有者 | 不変条件を検査・保証する唯一のコンテキストと型・関数．他のコンテキストはそれを前提にし，重ねて検査しない | — |
| UL-164 | 外部契約 | 外部契約 | コンテキストと外部（機器・センサー・Cホスト・時刻源），またはコンテキスト同士の間で受け渡す値・順序・方向の約束．`lighting-context-map.md` §6 | — |

### 2.9 動詞

| ID | 用語 | 要求文中の形 | 本例題での意味 | 主体 | Rust（提案） |
|---|---|---|---|---|---|
| UL-170 | 受理する | 受理し／受理する | イベントの値を範囲内と判定し，ACCEPTED等の通常の処理へ進めること | BC-LC | `decide` |
| UL-171 | 拒否する | — | REJECTEDの判断を返すこと | BC-LC | `decide` |
| UL-172 | 無視する | — | IGNOREDの判断を返すこと | BC-LC | `decide` |
| UL-173 | とする | とし／とする | 判断・値の結果をそれと決めて返すこと（例:「ERRORとする」＝判断種別ERRORの判断を返す） | BC-LC | `decide` |
| UL-174 | 変える | 変え | 状態または指令を前と異なるものにすること | BC-LC | `decide` |
| UL-175 | 取る | 取ら | 要求モードがある値になること | BC-LC | — |
| UL-176 | 持つ | 持ち／持た | 要求モードがパラメータを伴うこと | BC-LC | 列挙子のフィールド |
| UL-177 | 変換する | 変換し | 値を別の値・表現へ写すこと．輝度の丸め・飽和による変換は禁止．外部表現⇄ドメインの型の変換はアダプタが行う | BC-LC | `Brightness::try_from` 等（変換しないことを保証） |
| UL-178 | 求める | 求め | 換算式で自動輝度を計算すること | BC-LC | `auto_brightness` |
| UL-179 | 収まる | 収まる | 値が範囲の中にあること | BC-LC | — |
| UL-180 | 満たす | 満たす／満たさ | 条件が成立すること | BC-LC | `recovery_condition_met` |
| UL-181 | 許可する | 許可し | 遷移を受理すること | BC-LC | `decide` |
| UL-182 | 遷移する | 遷移し／遷移する | 要求モードの種類が変わること | BC-LC | `decide` |
| UL-183 | 発行する | 発行する／発行し／発行した | CMD(t)の規則3により，新しい指令IDを割り当てたSET・OFFを判断に含め，保留中指令とすること | BC-LC | `command_for`，`CommandId::next` |
| UL-184 | 出す | 出さ | 判断にNO_CHANGE以外の指令を含めること．「発行する」と同義 | BC-LC | `command_for` |
| UL-185 | 判定する | 判定し／判定する | CMD(t)の規則を順に当てはめて指令を決めること．遷移表の条件を当てはめること | BC-LC | `command_for`，`decide` |
| UL-186 | 経過する | 経過した | 起点からの時刻の差が増えること | BC-DL | `DeadlineMonitor::poll` |
| UL-187 | 生成する | 生成する／生成し | 期限監視が期限切れイベント（INPUT_TIMEOUT・ACK_TIMEOUT）を作り，照明制御へ渡す経路に出すこと | BC-DL | `DeadlineMonitor::poll` |
| UL-188 | 戻る | 戻ら | 要求モードが以前の点灯の状態になること | BC-LC | — |
| UL-189 | 保持する | 保持し | 状態変数として持ち続けること | BC-LC | `LightingState` |
| UL-190 | 一致する | 一致した／一致する／一致し | (1) 応答・応答期限切れの指令IDが保留中指令の指令IDと等しいこと（条件MATCHES_PENDING）．(2) LGT-006.1では両経路の判断の全項目が等しいこと | BC-LC | `PendingCommand::matches(CommandId)` |
| UL-191 | 更新する | 更新する | 状態変数を新しい値にすること | BC-LC | `decide` |
| UL-192 | 置き換える | 置き換え | 保留中指令を別の指令で上書きすること．禁止 | BC-LC | （該当する処理を作らない） |
| UL-193 | 解消する | 解消した／解消される | 一致した成功応答・失敗応答・応答期限切れにより保留中指令をなしにすること | BC-LC | `decide` |
| UL-194 | 巡回する | 巡回し | 指令IDが65535の次に1へ戻ること．0を使わない | BC-LC | `CommandId::next` |
| UL-195 | 使う | 使わ | 指令IDとして割り当てること | BC-LC | `CommandId::next` |
| UL-196 | 変わり続ける | 変わり続け | 入力の値が周期ごとに変化すること | BC-IN | — |
| UL-197 | 観測する | 観測した | 照明制御がイベントとして受け取ること | BC-LC | `decide` |
| UL-198 | 再送する | — | 同じ目的の指令を再び送ること．自動再送は禁止（UL-127） | BC-LC | （該当する処理を作らない） |
| UL-199 | 表現する | 表現できる | 言語間境界の符号化で値を表せること．表せない値は境界を通過できない | BC-ABI | — |
| UL-200 | 区別する | 区別し | 別の判断種別・別の語として扱うこと | BC-LC | `DecisionKind` |
| UL-201 | 混同する | 混同し | 区別すべきもの（ERRORとSAFE_SIDE）を同じに扱うこと．禁止 | BC-LC | — |
| UL-202 | 明示する | 明示する | 文書・型・名前に書き表すこと | — | — |
| UL-203 | 送る | — | アクチュエータ駆動が発行された指令を機器へ伝えること．NO_CHANGEでは何も送らない | BC-ACT | `ActuatorPort::send(IssuedCommand)` |
| UL-204 | 受信する | — | 入力受信が外部から値を受け取り，イベントへ変換すること | BC-IN | `InputReceiver` |

### 2.10 検証方法の語

`lighting.md` §8の「検証方法」列に現れる語．意味の正本はテスト・検証の各Issueであり，本書は所在だけを示す．

| ID | 用語 | 意味 | 担当Issue |
|---|---|---|---|
| UL-210 | 境界値テスト | 値域の端と端の外側（例: 0，100，101）で判断を確かめるテスト | E07-03，E06-02 |
| UL-211 | プロパティテスト | 任意の入力・イベント列で性質が成り立つことを確かめるテスト | VFY-01の各Issue |
| UL-212 | compile-fail | 表現できない組合せがコンパイルに失敗することを確かめるテスト | E07-02 |
| UL-213 | 遷移表検査 | 遷移表の網羅・完結性・規則を機械的に確かめること（`scripts/requirements/check_lighting_spec.py`） | E06-01 |
| UL-214 | 行単位テスト | 遷移表の各行（row_id）に対応するテスト | E06-02 |
| UL-215 | シナリオテスト | イベント列（ゴールデン入力列）による判断の比較 | E06-02，E15-01 |
| UL-216 | 仮想時計 | 時刻をテストから与える時刻源アダプタ | E15-01 |
| UL-217 | 障害注入 | 欠損・遅延・重複・順序違い・失敗を意図的に起こすこと | SIM-02 |
| UL-218 | モデル検査 | 状態空間を探索して性質を確かめること（Kani等） | E24系 |
| UL-219 | 統合テスト・模擬機器 | 失敗を返す模擬のアクチュエータを使ったテスト | E15-01 |
| UL-220 | 差分テスト | ホスト直接呼出しと言語間境界経由の判断を比べるテスト | E16-04 |
| UL-221 | ゴールデン入力列 | 言語非依存の入力イベント列と期待値（`testdata/golden/`） | E06-02 |

## 3. 要求文の語の対応（受入条件1の根拠）

`lighting.md` §8の全要求（22件）の「要求」列の文から，名詞と動詞を要求文中の形のまま抜き出し，§2の見出し語に対応させた表である．各語は§2のいずれかの「要求文中の形」列にある．

範囲: 「要求」列の文を対象とする．「検証方法」列の語は§2.10に置いたが，下の機械検査の対象にしていない．

<!-- req-terms:begin -->
| 要求ID | 名詞（要求文中の形） | 動詞（要求文中の形） |
|---|---|---|
| LGT-001.1 | 要求モード／OFF／MANUAL／AUTO／FAULT | 取ら |
| LGT-001.2 | MANUAL／手動輝度／AUTO／自動輝度／FAULT／故障理由／OFF／パラメータ | 持ち／持た |
| LGT-002.1 | 要求輝度／整数／ERROR／INVALID_BRIGHTNESS／状態 | 受理し／とし／変え |
| LGT-002.2 | 輝度／丸め／飽和／範囲内 | 変換し |
| LGT-002.3 | 照度／整数／範囲外／ERROR／INVALID_SAMPLE | 受理し／とする |
| LGT-002.4 | 自動輝度／換算式／切り捨て／範囲 | 求め／収まる |
| LGT-003.1 | FAULT／REQ_MANUAL／REQ_AUTO／REJECTED／FAULT_ACTIVE／状態 | とし／変え |
| LGT-003.2 | FAULT／遷移／復帰条件／保留中指令／なし／確認済み出力／RESET／REJECTED | 満たす／満たさ／許可し／とする |
| LGT-003.3 | FAULT／保留中指令／失敗応答／応答期限切れ／遷移／消灯指令 | 遷移し／発行する |
| LGT-003.4 | FAULT／指令／REQ_OFF／INPUT_TIMEOUT／応答／応答期限切れ／自動で | 発行する／とし／発行し |
| LGT-004.1 | INPUT_TIMEOUT／状態／消灯／目標／判断種別／SAFE_SIDE／OFF／MANUAL／AUTO／CMD(0)／FAULT／指令 | とし／とする／判定し／出さ |
| LGT-004.2 | 期限監視／最後の有効入力／判断種別／ERROR／要求／SAMPLE／ms／INPUT_TIMEOUT | 経過した／生成する／生成し |
| LGT-004.3 | 入力回復／自動で／点灯 | 戻ら |
| LGT-005.1 | 要求モード／確認済み出力／状態変数／成功応答 | 保持し／一致した／更新する |
| LGT-005.2 | 保留中指令／保留中／指令／成功応答／目標出力／指令ID | とし／発行し／置き換え／解消した／判定する／巡回し／使わ |
| LGT-005.6 | 指令／成功応答／失敗応答／応答期限切れ／入力／応答期限／周期／無応答／失敗／機器／FAULT | 発行した／一致する／解消される／変わり続け／遷移する |
| LGT-005.3 | 保留中指令／応答／応答期限切れ／IGNORED／状態／重複／遅延／順序違い | 一致し／とし／変え |
| LGT-005.4 | 失敗応答／応答期限切れ／確認済み出力／不明／自動再送 | 一致した／観測した |
| LGT-005.5 | 指令ID／応答／応答期限切れ／呼出し経路／ERROR／INVALID_COMMAND_ID | とする |
| LGT-006.1 | ホスト直接呼出し／言語間境界／イベント列／イベント／判断／比較対象／経路／値 | 一致する／表現できる／とする |
| LGT-004.4 | 安全側判断／SAFE_SIDE／エラー／ERROR／判断種別／状態／指令／仕様書／Error／安全側の判断 | 区別し／変え／混同し |
| DDD-01.1 | ユビキタス言語／境界づけられたコンテキスト／不変条件／所有者／外部契約／例題 | 明示する |
<!-- req-terms:end -->

用語として扱わなかった語（機能語）: 要求文から上表の語を除いた残りは，次の語と，数値・単位記号以外の記号・節番号（§5.2等）だけである．機械検査（§3.1）はこの一覧を使う．

<!-- non-terms:begin -->
| 分類 | 語 |
|---|---|
| 助詞・助動詞・活用語尾 | は／が／を／に／で／て／と／の／へ／も／から／より／のみ／だけ／ない／ず／し／する／される／た／る／であり／として／により／によらず／に対し／にする／または |
| 形式名詞・接尾辞 | とき／場合／間／後／中／時／件／回／全／以上／以外／経由 |
| 数量・副詞・連体詞・形容詞 | ちょうど／一つ／二つ／同時に／必ず／どの／全ての／いずれか／両方／同じ／別の／新しい／最大／最後の／短い |
<!-- non-terms:end -->

「最後の」は「最後の有効入力」（UL-063）の一部として名詞に含めた．「経由」は「言語間境界経由」の後置詞として機能語に分類し，「言語間境界」を名詞として対応させた．「別の」「新しい」「短い」は名詞・動詞でない（連体詞・形容詞）．

### 3.1 機械検査

次の手順で検査し，PR（E07-01）に実行結果を記録した．検査スクリプトは本Issueの成果物（Deliverables）に含まれないため，リポジトリには置かずPR本文に全文を載せた．

1. `lighting.md` の `<!-- requirements:begin -->`〜`<!-- requirements:end -->` の表から，要求IDと「要求」列の文を読む
2. 上の対応表の要求IDの集合が，`lighting.md` §8の要求IDの集合と一致することを確かめる
3. 対応表の各語が，(a) その要求の文に部分文字列として現れ，(b) §2のいずれかの表の「要求文中の形」列にあることを確かめる
4. その要求の文から，対応表の語と機能語を長いものから順に取り除き，数値・記号・空白・節番号を除いた残りが空であることを確かめる

この検査は，抜き出した語が用語集にあることと，要求文に抜き出し漏れの文字列が残っていないことを確かめる．品詞の判定（名詞・動詞・機能語の分類）が妥当かは機械的に確かめておらず，レビューで判断する．1文字の機能語（「し」「た」等）を取り除くため，未登録の語の一部がそれに一致して消える偽陰性があり得る．

## 4. 表記の規則と区別する語

| 混同しやすい語 | 規則 |
|---|---|
| OFF | 要求モードのOFF（UL-023），指令のOFF（UL-123），イベントREQ_OFF（UL-053）の3つがある．コードでは必ず型名で修飾する（`RequestedMode::Off`，`Command::Off`，`LightingEvent::ReqOff`）．C ABIでは分類名を含める（`KATADRIVE_LIGHTING_MODE_OFF`，`KATADRIVE_LIGHTING_COMMAND_OFF`，`KATADRIVE_LIGHTING_EVENT_REQ_OFF`）．文書で単に「OFF」と書く場合は要求モードを指す |
| エラー・ERROR・受信エラー・失敗 | 「エラー」「ERROR」は照明制御の判断種別ERRORだけを指す．入力受信が照明制御へ渡さない入力は「受信エラー」（UL-091）．機器が返す結果は「失敗応答」「失敗」（UL-067，UL-068）．Rustの `Result::Err` を判断種別ERRORの表現に使うかはE07-02で決めるが，名前は `DecisionKind::Error` に揃える |
| SAFE_SIDE・ERROR | 別の判断種別である（LGT-004.4）．SAFE_SIDEは正常な判断であり，エラーと書かない |
| 出力 | 「確認済み出力」（UL-029），「目標出力」（UL-036），物理的な出力の3つを区別する．単に「出力」と書かない．照明制御が知り得る物理的な出力は確認済み出力だけである |
| 要求・要求モード・要求輝度 | 「要求」はイベントの総称（UL-052），「要求モード」は状態変数（UL-022），「要求輝度」はREQ_MANUALの値（UL-002）．仕様書・要求文書の「要求（requirement，LGT-xxx）」とは文脈で区別し，コードでは要求IDを `requirement` と書く |
| 応答・ack | 文書では「応答」と書く．コードとC ABIのイベント名は要求文書のID（ACK_OK・ACK_FAIL）に合わせ `Ack` を使う |
| 期限切れ・timeout | 文書では「期限切れ」と書く．コードとC ABIのイベント名は要求文書のID（INPUT_TIMEOUT・ACK_TIMEOUT）に合わせ `Timeout` を使う |
| 自動 | 「自動輝度」「AUTO」のモードの意味と，「自動で（明示的な要求なしに）」（UL-128）の意味がある．後者のコード識別子は作らない |
| なし・不明・未受信 | 保留中指令が無い＝「なし」，確認済み出力が無い＝「不明」，最終環境光が無い＝「未受信」．いずれも値が無いことだが，語を混ぜない．指令IDの「指令IDなし」（0）は判断の指令がNO_CHANGEであることを表す外部表現であり，期限監視への通知（§7.4）で使う |
| 故障・FAULT | 本例題の「故障」は失敗応答・無応答の検出による要求モードの名前であり，機能安全上の故障や安全機能を意味しない（`lighting.md` §1） |

## 5. 未確認事項・仮定

- コード識別子とC ABI名は提案であり，コンパイラ・cbindgen・Cコンパイラで確かめていない（未確認）．E07-02・E16-01で名前が衝突・不適切と分かった場合は，そのPRで本書を更新する．
- 理由コード等の英大文字IDからRustの `UpperCamelCase` への機械的な対応は，E11系のグラフ抽出が識別子を要求文書のIDへ戻せることを前提にしている．抽出方式（ADR-0011，E11-02）で別の対応表が必要になるかは未確認．
- 「品詞」の分類は作成者（実装担当）の判断であり，独立レビュー担当の確認はPRのレビューで行う（未実施）．
- ゴールデン形式の項目名は形式版 1.0.0 に対応する．形式の major 版が上がった場合は対応を見直す．

## 6. 参考

- `docs/requirements/lighting.md` §2（ユビキタス言語の初版），§3，§4，§5，§7，§8（確定版 v1，E06-01）
- `docs/requirements/lighting-transitions.csv`（69行）
- `testdata/golden/README.md` §2（形式版 1.0.0，E06-02）
- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4（DDD-01），§5
- [ADR-0004](../adr/0004-architecture-and-dependency-rules.md)，[`docs/architecture/overview.md`](../architecture/overview.md)（層と出力Port）
- Martin Fowler, "UbiquitousLanguage", 2006-10-31 — https://martinfowler.com/bliki/UbiquitousLanguage.html （確認日: 2026-12-07．開発者と利用者が共有する厳密な語彙をドメインモデルに基づいて作る，というEric Evansの用語の説明を読んだ）
- Martin Fowler, "BoundedContext", 2014-01-15 — https://martinfowler.com/bliki/BoundedContext.html （確認日: 2026-12-07．大きなシステムを内部で一貫したモデルを持つ部分に分け，部分ごとに語彙を持ち，部分の間で対応付ける，という説明を読んだ）
- Eric Evans, "DDD Reference" — https://www.domainlanguage.com/ddd/reference/ （確認日: 2026-12-07．配布ページがCC BY 4.0で要約を提供していることだけを確認した．PDFの本文は読んでいない）
