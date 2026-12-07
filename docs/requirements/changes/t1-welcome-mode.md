# T1 Welcomeモードの追加 — 要求差分

| 項目 | 内容 |
|---|---|
| タスクID | T1 |
| 区分 | 開発用（`docs/evaluation/change-tasks.md` §2） |
| base | `eval-base`（同 §3） |
| 差分の基準 | `docs/requirements/lighting.md` 確定版 v1（SHA-256 `17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f`），`docs/requirements/lighting-transitions.csv`（SHA-256 `7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1`） |
| 版 | 確定版 v1（2026-12-07，Issue E06-04） |
| 要求ID | `MVP-01`，`EXP-02`，`LGT-001`，`LGT-003`，`LGT-004`，`LGT-005`，`LGT-006` |
| 開示 | 公開（ツール開発・縦断MVP・パイロットで使ってよい） |

研究用の仮仕様に対する差分であり，実車・量産品の仕様ではない．本タスクの安全要件は「研究用仮仕様としての振る舞いの規則」であり，安全性を主張しない．数値（Welcome輝度30％）は比較実験のために定めた仮値である．

本書は要求の差分だけを書く．どの成果物（ファイル・型・テスト等）が影響を受けるかは書かない（正解影響集合はE12-05が独立に作る）．

## 1. 目的

装飾照明に，乗降時の演出を想定した「Welcome」モードを追加する（仕様書§20.1の初期代表課題）．縦断MVP（MVP-01）の要求→型→グラフ差分→再生成→検証→Host/C ABI一致の各段で使う．

## 2. 要求差分

記法: 「追加」「変更」「削除」は `lighting.md` v1に対する操作．記載のない規則は v1 のまま変えない．

### 2.1 用語（`lighting.md` §2）

| 操作 | 用語 | 定義 |
|---|---|---|
| 追加 | Welcome輝度 | WELCOMEモードの目標輝度．30％の固定値（仮値）．利用者の要求輝度・環境光によって変えない |
| 変更 | 要求モード | OFF・MANUAL・AUTO・WELCOME・FAULTのいずれか一つ |
| 変更 | 目標出力 | OFF・FAULTでは0，MANUALでは手動輝度，AUTOでは自動輝度，WELCOMEではWelcome輝度 |

### 2.2 状態とイベント（§4，§5.1）

<!-- patch:states:add:begin -->
| 状態ID | 意味 | パラメータ |
|---|---|---|
| WELCOME | 乗降時の演出として固定輝度の点灯を要求している | なし（輝度はWelcome輝度で固定） |
<!-- patch:states:add:end -->

<!-- patch:events:add:begin -->
| イベントID | 意味 | 値 |
|---|---|---|
| REQ_WELCOME | Welcome演出の要求 | なし |
<!-- patch:events:add:end -->

- REQ_WELCOMEは「要求イベント」に含める．§5.4の入力期限の起点，§6.2の「要求は到着順に処理する」，§7.1の入力契約，§7.4の期限監視契約（種類「要求」）の全てで REQ_OFF・REQ_MANUAL・REQ_AUTO と同じに扱う．
- REQ_WELCOMEの発生源（ドア開閉・解錠・接近検知など）は引き続き対象外とする（`lighting.md` §1）．発生源の判定は入力受信の外の責務であり，本例題では「要求が届いた」ことだけを扱う．

### 2.3 理由コード（§5.5）

<!-- patch:reasons:add:begin -->
| 理由コード | 判断種別 | 意味 |
|---|---|---|
| WELCOME_NOT_FROM_OFF | REJECTED | WELCOMEへはOFFからのみ遷移できる．MANUAL・AUTO中のREQ_WELCOMEを拒否した |
<!-- patch:reasons:add:end -->

指令の記法に `CMD(Welcome輝度)` を追加する（§5.3のCMD(t)で t ＝ 30）．
<!-- patch:commands: Welcome輝度 -->

### 2.4 Welcomeモードの安全要件と遷移条件（研究用仮仕様として確定）

| ID | 規則 | 遷移表の行 |
|---|---|---|
| W-1 | WELCOMEへの遷移はOFF中のREQ_WELCOMEだけで起こる．MANUAL・AUTO中のREQ_WELCOMEはREJECTED（WELCOME_NOT_FROM_OFF）とし，状態と指令を変えない | T-119〜T-121 |
| W-2 | FAULT中のREQ_WELCOMEはREJECTED（FAULT_ACTIVE）とし，状態と指令を変えない．FAULTから抜けられるのは v1 と同じく復帰条件を満たしたRESETだけであり，RESETの遷移先はOFFである（WELCOMEには戻らない） | T-122 |
| W-3 | WELCOMEの目標出力はWelcome輝度（30％）で固定する．WELCOME中のSAMPLEは最終環境光だけを更新し，指令を出さない | T-105，T-107 |
| W-4 | WELCOME中のINPUT_TIMEOUTは，他の通常モードと同じく判断種別SAFE_SIDE，要求モードOFF，最終環境光を未受信，CMD(0)とする．入力が回復しても自動でWELCOMEに戻らない | T-108 |
| W-5 | WELCOME中に一致した失敗応答・応答期限切れはFAULTへ遷移し，確認済み出力を不明にし，CMD(0)で消灯指令を発行する（v1 の LGT-003.3・LGT-005.4 と同じ規則） | T-113，T-116 |
| W-6 | WELCOMEはREQ_OFF（OFF），REQ_MANUAL（MANUAL），REQ_AUTO（AUTO），INPUT_TIMEOUT（OFF），失敗応答・応答期限切れ（FAULT）で終わる．Welcomeの継続時間の上限は本タスクでは定めない（終了は入力元が要求で行う前提．§6） | T-101〜T-104，T-108，T-113，T-116 |
| W-7 | 保留中指令・CMD(t)・指令IDの規則（§5.3，§6.2）はWELCOMEにも同じく適用する．重複したREQ_WELCOMEはCMD(t)の規則1・2によりNO_CHANGEになる | T-105，T-110 |
| W-8 | WELCOMEは装飾演出であり，法定灯火・警告表示・運転視認性に関わる照明の機能を持たない（§1の対象外を維持する） | — |

### 2.5 遷移表の差分（§6）

新しい行は T-101〜T-122 とする（行IDの範囲はタスクごとに分ける．`change-tasks.md` §1.2）．既存の行は変更しない．変更後の遷移表は5状態×10イベント＝50組，91行となる．

<!-- patch:transitions:begin -->
```csv
op,row_id,state,event,priority,guard,decision,next_state,updates,command,reason,requirements
add,T-101,WELCOME,REQ_OFF,1,ALWAYS,ACCEPTED,OFF,-,CMD(0),OK,LGT-001.1
add,T-102,WELCOME,REQ_MANUAL,1,BRIGHTNESS_OUT_OF_RANGE,ERROR,WELCOME,-,NO_CHANGE,INVALID_BRIGHTNESS,LGT-002.1;LGT-002.2;LGT-004.4
add,T-103,WELCOME,REQ_MANUAL,2,OTHERWISE,ACCEPTED,MANUAL,手動輝度:=要求輝度,CMD(要求輝度),OK,LGT-001.2;LGT-002.1
add,T-104,WELCOME,REQ_AUTO,1,ALWAYS,ACCEPTED,AUTO,自動輝度:=auto(最終環境光),CMD(自動輝度),OK,LGT-001.2;LGT-002.4
add,T-105,WELCOME,REQ_WELCOME,1,ALWAYS,ACCEPTED,WELCOME,-,CMD(Welcome輝度),OK,LGT-001.3
add,T-106,WELCOME,SAMPLE,1,LUX_OUT_OF_RANGE,ERROR,WELCOME,-,NO_CHANGE,INVALID_SAMPLE,LGT-002.3;LGT-004.4
add,T-107,WELCOME,SAMPLE,2,OTHERWISE,ACCEPTED,WELCOME,最終環境光:=照度,NO_CHANGE,OK,LGT-002.3;LGT-001.3
add,T-108,WELCOME,INPUT_TIMEOUT,1,ALWAYS,SAFE_SIDE,OFF,最終環境光:=未受信,CMD(0),INPUT_TIMEOUT_SAFE_OFF,LGT-004.1;LGT-004.3;LGT-004.4
add,T-109,WELCOME,ACK_OK,1,COMMAND_ID_OUT_OF_RANGE,ERROR,WELCOME,-,NO_CHANGE,INVALID_COMMAND_ID,LGT-005.5;LGT-004.4
add,T-110,WELCOME,ACK_OK,2,MATCHES_PENDING,ACCEPTED,WELCOME,確認済み出力:=保留中指令の目標輝度;保留中指令:=なし,CMD(目標出力),ACK_CONFIRMED,LGT-005.1;LGT-005.2
add,T-111,WELCOME,ACK_OK,3,OTHERWISE,IGNORED,WELCOME,-,NO_CHANGE,STALE_OR_DUPLICATE_ACK,LGT-005.3
add,T-112,WELCOME,ACK_FAIL,1,COMMAND_ID_OUT_OF_RANGE,ERROR,WELCOME,-,NO_CHANGE,INVALID_COMMAND_ID,LGT-005.5;LGT-004.4
add,T-113,WELCOME,ACK_FAIL,2,MATCHES_PENDING,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_FAILED;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_FAILED,LGT-003.3;LGT-005.4
add,T-114,WELCOME,ACK_FAIL,3,OTHERWISE,IGNORED,WELCOME,-,NO_CHANGE,STALE_OR_DUPLICATE_ACK,LGT-005.3
add,T-115,WELCOME,ACK_TIMEOUT,1,COMMAND_ID_OUT_OF_RANGE,ERROR,WELCOME,-,NO_CHANGE,INVALID_COMMAND_ID,LGT-005.5;LGT-004.4
add,T-116,WELCOME,ACK_TIMEOUT,2,MATCHES_PENDING,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_NO_RESPONSE;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_NO_RESPONSE,LGT-003.3;LGT-005.4;LGT-005.6
add,T-117,WELCOME,ACK_TIMEOUT,3,OTHERWISE,IGNORED,WELCOME,-,NO_CHANGE,STALE_ACK_TIMEOUT,LGT-005.3
add,T-118,WELCOME,RESET,1,ALWAYS,IGNORED,WELCOME,-,NO_CHANGE,NOT_IN_FAULT,LGT-003.2
add,T-119,OFF,REQ_WELCOME,1,ALWAYS,ACCEPTED,WELCOME,-,CMD(Welcome輝度),OK,LGT-001.3
add,T-120,MANUAL,REQ_WELCOME,1,ALWAYS,REJECTED,MANUAL,-,NO_CHANGE,WELCOME_NOT_FROM_OFF,LGT-001.4
add,T-121,AUTO,REQ_WELCOME,1,ALWAYS,REJECTED,AUTO,-,NO_CHANGE,WELCOME_NOT_FROM_OFF,LGT-001.4
add,T-122,FAULT,REQ_WELCOME,1,ALWAYS,REJECTED,FAULT,-,NO_CHANGE,FAULT_ACTIVE,LGT-003.1;LGT-003.5
```
<!-- patch:transitions:end -->

`lighting.md` §6.1の「遷移表は現在69行である」は「91行」に，§6.4の「FAULT中のREQ_MANUAL・REQ_AUTOは」は「FAULT中のREQ_MANUAL・REQ_AUTO・REQ_WELCOMEは」に読み替える．

### 2.6 外部契約（§7）

- 入力契約（§7.1）: 入力受信はREQ_WELCOMEをイベントとして照明制御へ渡す．
- 期限監視契約（§7.4）: REQ_WELCOMEは種類「要求」として渡す．判断種別がERROR以外（REJECTEDを含む）のとき入力期限の起点を更新する（v1 と同じ規則）．
- 機器契約（§7.2）: 変更なし（SET（指令ID，30）が送られうるだけである）．
- 言語間境界（§7.3）: 新しいイベントと要求モードを言語間境界でも表現し，LGT-006.1（ホスト直接呼出しと言語間境界経由で全イベントの判断が一致）をWELCOME・REQ_WELCOMEを含むイベント列に適用する．符号化はE16-01の版管理規則に従う．`eval-base` 時点で言語間境界の実装がない比較対象では，この項目はE16-07（縦断MVPステップ5）で扱い，T1の受入条件に含めない．

### 2.7 要求と検証方法の差分（§8）

<!-- patch:requirements:add:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-001.3 | WELCOMEはOFF中のREQ_WELCOMEでのみ遷移し，目標出力はWelcome輝度（30％）に固定する．WELCOME中のSAMPLEは最終環境光だけを更新する | 遷移表の行単位テスト（T-105，T-107，T-119） |
| LGT-001.4 | MANUAL・AUTO中のREQ_WELCOMEはREJECTED（WELCOME_NOT_FROM_OFF）とし，状態を変えない | 遷移表の行単位テスト（T-120，T-121） |
| LGT-003.5 | FAULT中のREQ_WELCOMEはREJECTED（FAULT_ACTIVE）とし，状態を変えない．FAULTからWELCOMEへ直接遷移しない | 遷移表の行単位テスト（T-122），モデル検査（FAULTからWELCOMEへ到達する経路はOFFを経由する） |
<!-- patch:requirements:add:end -->

<!-- patch:requirements:change:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-001.1 | 要求モードはOFF・MANUAL・AUTO・WELCOME・FAULTのちょうど一つであり，同時に二つを取らない | 型またはデータ表現のレビュー，表現できない組合せのcompile-fail（言語が対応する場合）または不正状態の構築失敗テスト |
| LGT-001.2 | MANUALは手動輝度を，AUTOは自動輝度を，FAULTは故障理由を必ず持ち，OFFとWELCOMEはパラメータを持たない | 同上．遷移表の全行で次状態のパラメータが決まることを遷移表検査で確認 |
<!-- patch:requirements:change:end -->

## 3. 受入条件

共通の受入条件（`change-tasks.md` §5.1のCA-1〜CA-6）に加えて:

| ID | 受入条件 | 確認方法 |
|---|---|---|
| T1-AC1 | 遷移表の差分を適用した後の50組・91行の全てについて，実装の判断が遷移表と一致する | 更新後ゴールデン（E06-08）の全シナリオ一致，行単位テスト |
| T1-AC2 | W-1〜W-7のそれぞれに1件以上のテストがある | テストと規則IDの対応表 |
| T1-AC3 | FAULT・MANUAL・AUTOからWELCOMEへ直接遷移する経路がない（W-1，W-2） | 行単位テスト．言語が対応する場合はモデル検査 |
| T1-AC4 | REQ_WELCOMEが入力期限の起点を更新する（REJECTEDの場合を含む）．ERRORにはならない | 期限監視のテスト（E06-08の期限監視オラクル） |

## 4. 追加ゴールデンシナリオの要否

**要．** E06-08が `testdata/golden/changes/t1-welcome-mode/` に作る．最低限含めるシナリオ:

1. OFF→REQ_WELCOME→成功応答→重複REQ_WELCOME（NO_CHANGE）→REQ_OFF
2. MANUAL・AUTO・FAULTでのREQ_WELCOMEの拒否（理由コードの違い）
3. WELCOME中のSAMPLE（範囲内・範囲外）とREQ_AUTOでの最終環境光の使用
4. WELCOME中のINPUT_TIMEOUTと入力回復後にWELCOMEへ戻らないこと
5. WELCOMEの保留中SETに対する失敗応答・応答期限切れ・重複応答
6. WELCOMEからREQ_MANUAL（範囲外を含む）・REQ_AUTOへの切替
7. 期限監視: REQ_WELCOMEで入力期限の起点が更新されること（REJECTEDの場合を含む）

既存の基本ゴールデン（E06-02）は全て変更なしで成立する（既存の状態・イベントの組の行を変えないため）．

## 5. 偏りの事前予想

`docs/evaluation/preregistration.md` §4.1の4による事前予想（推測．実測ではない）．

| 観点 | 予想 | 理由 |
|---|---|---|
| Bのコンパイラで検出できる見込み | 高 | 要求モードとイベントの直和型に列挙子が増えるため，網羅的な分岐を持つ箇所はコンパイルエラーになる見込み |
| Cの独自機能で検出できる見込み | 中 | 期限監視の分類（要求イベント），言語間境界，要求ID・テスト・生成物の対応はコンパイラでは指摘されない見込み |

## 6. 前提・未確認事項

- Welcome輝度30％，WELCOMEをOFFからのみ許すこと，継続時間の上限を設けないことは研究用の仮決定である．実際の製品のWelcome照明の仕様と比べていない（未確認）．
- 継続時間の上限を設けないのは，タイムアウト追加（評価用タスク）とT1の変更の型を分け，開発用タスクが評価用タスクの型を先取りしないようにするためである（`change-tasks.md` §6）．
- 本タスクはT1として繰り返し実施される（E12-07，E14-05，E16-07，E19-01，E07-05）．工数比較の本実験（E19-02）には含めない（`change-tasks.md` §2.2）．
