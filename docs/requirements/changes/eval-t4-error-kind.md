# T4 エラー種類の追加 — 要求差分（評価用）

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本書は評価用タスクの要求差分である．影響分析ツールの実装・レビューの担当（同 §4.2の制限対象）は，凍結タグ `impact-eval-freeze`（E12-09）が付くまで本書を開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

| 項目 | 内容 |
|---|---|
| タスクID | T4 |
| 区分 | 評価用（`docs/evaluation/change-tasks.md` §2） |
| base | `eval-base`（同 §3） |
| 差分の基準 | `docs/requirements/lighting.md` 確定版 v1（SHA-256 `17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f`），`docs/requirements/lighting-transitions.csv`（SHA-256 `7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1`） |
| 版 | 確定版 v2（2026-12-07，Issue E06-04．v1からの変更は `change-tasks.md` §8） |
| 要求ID | `EXP-02`，`LGT-003`，`LGT-005`，`H6` |
| 開示 | 制限（`change-tasks.md` §4） |

研究用の仮仕様に対する差分である．失敗種別の符号（1・2）は比較実験のために定めた仮値である．本書は影響を受ける成果物を書かない（正解影響集合はE12-05が独立に作る）．

## 1. 目的

機器の失敗応答に失敗種別を加え，過熱による失敗を別の故障理由として区別する．あわせて，範囲外の失敗種別を新しいエラー種類として扱う．

## 2. 要求差分

### 2.1 イベントの値と数値（`lighting.md` §5.1，§5.2）

| 操作 | 対象 | v1 | 変更後 |
|---|---|---|---|
| 変更 | ACK_FAILの値 | 指令ID | 指令ID，失敗種別コード |
| 追加 | 失敗種別コード | — | 整数．1＝一般の失敗（GENERIC），2＝過熱（OVERHEAT）．0と3以上はエラー INVALID_FAILURE_KIND．負値・小数はアダプタの受信エラー（§7.1と同じ扱い）．ホスト直接呼出しと言語間境界で同じ判断とする |

<!-- patch:events:change:begin -->
| イベントID | 意味 | 値 |
|---|---|---|
| ACK_FAIL | 指令の失敗応答 | 指令ID（整数），失敗種別コード（整数） |
<!-- patch:events:change:end -->

### 2.2 状態（§4）

<!-- patch:states:change:begin -->
| 状態ID | 意味 | パラメータ |
|---|---|---|
| FAULT | アクチュエータの故障を検出し，消灯を要求している | 故障理由（ACTUATOR_FAILED／ACTUATOR_NO_RESPONSE／ACTUATOR_OVERHEAT） |
<!-- patch:states:change:end -->

### 2.3 条件・理由コード（§5.5，§6.3）

<!-- patch:guards:add:begin -->
| 条件ID | 意味 |
|---|---|
| FAILURE_KIND_OUT_OF_RANGE | イベントの失敗種別コードが1・2のいずれでもない |
| MATCHES_PENDING_OVERHEAT | 保留中指令があり，イベントの指令IDがその指令IDと等しく，失敗種別コードが2（OVERHEAT） |
<!-- patch:guards:add:end -->

<!-- patch:reasons:add:begin -->
| 理由コード | 判断種別 | 意味 |
|---|---|---|
| ACTUATOR_OVERHEAT | SAFE_SIDE | 保留中指令の過熱による失敗応答を受け，FAULTへ遷移した |
| FAULT_OFF_OVERHEAT | SAFE_SIDE | FAULT中の消灯指令が過熱により失敗した．自動再送しない |
| INVALID_FAILURE_KIND | ERROR | 失敗種別コードが範囲外（1・2以外） |
<!-- patch:reasons:add:end -->

### 2.4 振る舞い

- ACK_FAILの判定順: (1) 指令IDが範囲外ならERROR（INVALID_COMMAND_ID），(2) 失敗種別コードが範囲外ならERROR（INVALID_FAILURE_KIND），(3) 保留中指令と一致し過熱ならOVERHEATの行，(4) 保留中指令と一致すれば v1 の失敗応答の行，(5) それ以外はIGNORED．指令IDと失敗種別の両方が範囲外ならINVALID_COMMAND_IDとする．
- 過熱による失敗では，FAULT以外ならFAULT（故障理由ACTUATOR_OVERHEAT）へ遷移し，確認済み出力を不明，保留中指令をなしにしてCMD(0)を判定する．FAULT中なら故障理由をACTUATOR_OVERHEATへ更新し，確認済み出力を不明，保留中指令をなしにし，指令を出さない．
- 一般の失敗（GENERIC）の扱いは v1 の失敗応答と同じ．FAULT中の一般の失敗では故障理由を変えない．
- 復帰条件（保留中指令がなく確認済み出力が0）は故障理由によらず v1 のまま変えない．
- 失敗種別コードが範囲外のACK_FAIL（INVALID_FAILURE_KIND）は，指令IDが保留中指令と一致していても保留中指令を解消しない．応答期限は止めない（§2.6）．その後，同じ指令IDの有効な応答（ACK_OK，または失敗種別1・2のACK_FAIL）が応答期限内に届けば v1 または本書の行で解消し，届かなければ発行から200 msのACK_TIMEOUTが保留中指令と一致して v1 の行（FAULT以外ではFAULT（ACTUATOR_NO_RESPONSE）へ遷移して消灯指令を判定，FAULT中は指令を出さない）で解消する．これにより `lighting.md` v1 §5.3の「発行した指令は必ず解消される」とLGT-005.6を保つ．

### 2.5 遷移表の差分（§6）

新しい行は T-401〜T-408．既存のACK_FAILの行は優先順位だけを変える（行IDは変えない）．変更後は4状態×9イベント＝36組，77行．

<!-- patch:transitions:begin -->
```csv
op,row_id,state,event,priority,guard,decision,next_state,updates,command,reason,requirements
add,T-401,OFF,ACK_FAIL,2,FAILURE_KIND_OUT_OF_RANGE,ERROR,OFF,-,NO_CHANGE,INVALID_FAILURE_KIND,LGT-005.8;LGT-004.4
add,T-402,OFF,ACK_FAIL,3,MATCHES_PENDING_OVERHEAT,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_OVERHEAT;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_OVERHEAT,LGT-003.3;LGT-005.4;LGT-005.7
change,T-012,OFF,ACK_FAIL,4,MATCHES_PENDING,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_FAILED;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_FAILED,LGT-003.3;LGT-005.4
change,T-013,OFF,ACK_FAIL,5,OTHERWISE,IGNORED,OFF,-,NO_CHANGE,STALE_OR_DUPLICATE_ACK,LGT-005.3
add,T-403,MANUAL,ACK_FAIL,2,FAILURE_KIND_OUT_OF_RANGE,ERROR,MANUAL,-,NO_CHANGE,INVALID_FAILURE_KIND,LGT-005.8;LGT-004.4
add,T-404,MANUAL,ACK_FAIL,3,MATCHES_PENDING_OVERHEAT,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_OVERHEAT;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_OVERHEAT,LGT-003.3;LGT-005.4;LGT-005.7
change,T-029,MANUAL,ACK_FAIL,4,MATCHES_PENDING,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_FAILED;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_FAILED,LGT-003.3;LGT-005.4
change,T-030,MANUAL,ACK_FAIL,5,OTHERWISE,IGNORED,MANUAL,-,NO_CHANGE,STALE_OR_DUPLICATE_ACK,LGT-005.3
add,T-405,AUTO,ACK_FAIL,2,FAILURE_KIND_OUT_OF_RANGE,ERROR,AUTO,-,NO_CHANGE,INVALID_FAILURE_KIND,LGT-005.8;LGT-004.4
add,T-406,AUTO,ACK_FAIL,3,MATCHES_PENDING_OVERHEAT,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_OVERHEAT;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_OVERHEAT,LGT-003.3;LGT-005.4;LGT-005.7
change,T-046,AUTO,ACK_FAIL,4,MATCHES_PENDING,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_FAILED;確認済み出力:=不明;保留中指令:=なし,CMD(0),ACTUATOR_FAILED,LGT-003.3;LGT-005.4
change,T-047,AUTO,ACK_FAIL,5,OTHERWISE,IGNORED,AUTO,-,NO_CHANGE,STALE_OR_DUPLICATE_ACK,LGT-005.3
add,T-407,FAULT,ACK_FAIL,2,FAILURE_KIND_OUT_OF_RANGE,ERROR,FAULT,-,NO_CHANGE,INVALID_FAILURE_KIND,LGT-005.8;LGT-004.4
add,T-408,FAULT,ACK_FAIL,3,MATCHES_PENDING_OVERHEAT,SAFE_SIDE,FAULT,故障理由:=ACTUATOR_OVERHEAT;確認済み出力:=不明;保留中指令:=なし,NO_CHANGE,FAULT_OFF_OVERHEAT,LGT-005.4;LGT-005.7;LGT-003.4
change,T-063,FAULT,ACK_FAIL,4,MATCHES_PENDING,SAFE_SIDE,FAULT,確認済み出力:=不明;保留中指令:=なし,NO_CHANGE,FAULT_OFF_FAILED,LGT-005.4;LGT-003.4
change,T-064,FAULT,ACK_FAIL,5,OTHERWISE,IGNORED,FAULT,-,NO_CHANGE,STALE_OR_DUPLICATE_ACK,LGT-005.3
```
<!-- patch:transitions:end -->

T-012・T-029・T-046・T-063の条件MATCHES_PENDINGは，先に判定するMATCHES_PENDING_OVERHEATが不成立のときに評価されるため，一般の失敗（GENERIC）だけに適用される．

### 2.6 外部契約（§7）

- 機器契約（§7.2）: 機器の失敗応答は指令IDと失敗種別（一般・過熱）を返す．成功応答は変えない．
- 期限監視契約（§7.4）: 変更．v1の「ACK_OK・ACK_FAILを処理したときは，判断種別によらずその指令IDの応答期限を止める」を，「ACK_OKを処理したとき，およびACK_FAILを処理して判断種別がERROR以外のとき，その指令IDの応答期限を止める．判断種別がERRORのACK_FAILでは止めない」に改める．期限監視は引き続き判断種別と指令IDだけを受け取り，照明制御の状態を参照しない．判断種別がERRORのACK_FAILはv1ではINVALID_COMMAND_ID（範囲外の指令ID）だけであり，止める対象の応答期限が存在しないため，v1のイベント列に対する判断は変わらない．

<!-- deadline:keep-running: INVALID_FAILURE_KIND -->
- 言語間境界（§7.3）: 失敗種別コードと新しい故障理由を表現し，範囲外の失敗種別コードも境界で切り詰めずに照明制御へ渡す．LGT-006.1を適用する．`eval-base` 時点で言語間境界の実装がない比較対象では対象外．

### 2.7 要求と検証方法の差分（§8）

<!-- patch:requirements:add:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-005.7 | 保留中指令と一致した過熱による失敗応答は，FAULT以外ではFAULT（ACTUATOR_OVERHEAT）へ遷移して消灯指令を判定し，FAULT中は故障理由をACTUATOR_OVERHEATに更新して指令を出さない | 遷移表の行単位テスト，統合テスト（過熱を返す模擬機器） |
| LGT-005.8 | 失敗種別コードが1・2以外の失敗応答は，呼出し経路によらずERROR（INVALID_FAILURE_KIND）とし状態を変えない．指令IDも範囲外ならINVALID_COMMAND_IDを優先する．保留中指令と一致する指令IDでも応答期限を止めず，有効な応答または応答期限切れで保留中指令を解消する | 境界値テスト（0，1，2，3），仮想時計によるシナリオテスト（保留中指令と一致する範囲外の失敗種別の後，応答のない機器で発行から200 msにFAULTへ遷移する） |
<!-- patch:requirements:add:end -->

<!-- patch:requirements:change:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-003.3 | FAULTへは保留中指令の失敗応答（一般・過熱）または応答期限切れでのみ遷移し，遷移時に消灯指令を発行する．故障理由は失敗種別と応答期限切れを区別する | 遷移表の行単位テスト |
<!-- patch:requirements:change:end -->

## 3. 受入条件

共通の受入条件（`change-tasks.md` §5.1のCA-1〜CA-6）に加えて:

| ID | 受入条件 | 確認方法 |
|---|---|---|
| T4-AC1 | 失敗種別コード0・3はERROR（INVALID_FAILURE_KIND），1・2は受理される．指令ID 0と失敗種別0の組はINVALID_COMMAND_IDになる | 境界値テスト，更新後ゴールデン |
| T4-AC2 | 4状態それぞれで過熱による失敗応答の判断が遷移表どおりになる | 行単位テスト |
| T4-AC3 | 過熱によるFAULTからも，復帰条件を満たすRESETでOFFへ戻れる | シナリオテスト |
| T4-AC4 | 既存のACK_FAILを含むテスト・シナリオは，失敗種別1（一般）を与えたとき v1 と同じ判断になる | 更新後ゴールデン（既存シナリオの改訂版） |
| T4-AC5 | 保留中指令nがある状態でACK_FAIL（n，失敗種別3）を受けるとERROR（INVALID_FAILURE_KIND）となり保留中指令はnのまま残るが，応答期限は止まらない．(a) 機器がその後応答しなければ，nの発行から200 msでACK_TIMEOUT（n）が生成され，FAULT以外ではFAULT（ACTUATOR_NO_RESPONSE）へ遷移して消灯指令を発行する（FAULT中は指令を出さず保留中指令をなしにする）．その後，復帰条件を満たすRESETでOFFへ戻れる．(b) 応答期限内にACK_OK（n）が届けば v1 と同じく解消する | 仮想時計によるシナリオテスト（4状態），更新後ゴールデン |

## 4. 追加ゴールデンシナリオの要否

**要．** E06-08が `testdata/golden/changes/eval-t4-error-kind/` に作る（閲覧制限の対象．`change-tasks.md` §4.1）．

1. ACK_FAILのイベント形式の変更に伴う既存シナリオの改訂（失敗種別1を付ける．期待値は変えない）
2. 4状態での過熱による失敗応答（FAULT中の故障理由の更新を含む）
3. 失敗種別コードの境界（0，1，2，3）と指令IDの範囲外との組合せ
4. 過熱によるFAULTからの消灯・復帰
5. 保留中指令と一致する範囲外の失敗種別の後の応答期限切れによるFAULTと復帰，および応答期限内の有効な応答による解消（T4-AC5）

ゴールデンのイベント形式（`testdata/golden/README.md` §2.1）にACK_FAILの失敗種別の項目が加わるため，形式の版をmajorで上げる必要がある見込み（判断はE06-08）．

## 5. 偏りの事前予想

`docs/evaluation/preregistration.md` §4.1の4による事前予想（推測）．

| 観点 | 予想 | 理由 |
|---|---|---|
| Bのコンパイラで検出できる見込み | 高 | イベントの値と故障理由の直和型が変わるため，構築箇所と網羅的な分岐が指摘される見込み |
| Cの独自機能で検出できる見込み | 中 | 機器契約・言語間境界・テスト・要求IDの対応は辿れる見込み．ワイルドカードで受けている箇所の検出はLint（B-L1・B-L2）と重なる |

## 6. 前提・未確認事項

- 失敗種別を2種に限ったのは例題を小さく保つためである．実際の機器の診断情報と比べていない（未確認）．
- 過熱による故障でも復帰条件を変えない（冷却時間を待たない）．冷却待ちを入れると期限の追加（T3の型）と重なるため，本タスクでは扱わない．
- 保留中指令と一致する範囲外の失敗種別の扱い（v2で変更）: v1では期限監視契約を変えず，INVALID_FAILURE_KINDでも応答期限を止めていたため，保留中指令が解消されず以後の指令・FAULT遷移・復帰ができなくなる欠陥があった（独立レビューの指摘．`change-tasks.md` §8）．一致する範囲外の失敗種別をSAFE_SIDEとしてFAULTへ遷移させる案もあったが，「範囲外の値はERRORとし状態を変えない」というv1の入力検証の方針（LGT-005.5と同じ型）を保つため，応答期限を止めない案を選んだ．本書の規則から，機器が範囲外の失敗種別だけを返す場合のFAULTへの遷移は指令の発行から200 msの応答期限切れの時点となり，故障理由はACTUATOR_NO_RESPONSEになる．
