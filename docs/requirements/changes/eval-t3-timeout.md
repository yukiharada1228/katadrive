# T3 タイムアウトの追加 — 要求差分（評価用）

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本書は評価用タスクの要求差分である．影響分析ツールの実装・レビューの担当（同 §4.2の制限対象）は，凍結タグ `impact-eval-freeze`（E12-09）が付くまで本書を開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

| 項目 | 内容 |
|---|---|
| タスクID | T3 |
| 区分 | 評価用（`docs/evaluation/change-tasks.md` §2） |
| base | `eval-base`（同 §3） |
| 差分の基準 | `docs/requirements/lighting.md` 確定版 v1（SHA-256 `17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f`），`docs/requirements/lighting-transitions.csv`（SHA-256 `7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1`） |
| 版 | 確定版 v1（2026-12-07，Issue E06-04） |
| 要求ID | `EXP-02`，`LGT-004`，`H6` |
| 開示 | 制限（`change-tasks.md` §4） |

研究用の仮仕様に対する差分である．期限1000 msは比較実験のために定めた仮値である．本書は影響を受ける成果物を書かない（正解影響集合はE12-05が独立に作る）．

## 1. 目的

照度センサーだけが途絶えた場合を検出する期限（環境光期限）を追加する．v1 の入力期限は要求とSAMPLEのどちらかが届けば更新されるため，要求が届き続ける間は照度センサーの途絶を検出できない．

## 2. 要求差分

### 2.1 期限（`lighting.md` §5.4）

| 操作 | 名称 | 値 | 起点 | 生成するイベント |
|---|---|---|---|---|
| 追加 | 環境光期限 T_LUX | 1000 ms | 起動時刻，または判断種別がERROR以外となった最後のSAMPLEの時刻 | 経過時間 ≥ 1000 ms になったとき SAMPLE_TIMEOUT を1回だけ生成する．次の起点の更新まで再生成しない |

- 同じ時刻に複数の期限切れが成立した場合は，INPUT_TIMEOUT，SAMPLE_TIMEOUT，ACK_TIMEOUTの順に生成する．入力イベントを先に処理する規則（§5.4）は変えない．
- 起点の更新に必要な情報（イベントの種類がSAMPLEであること，判断種別）は v1 の期限監視契約（§7.4）で既に渡されている．

### 2.2 イベント・理由コード（§5.1，§5.5）

<!-- patch:events:add:begin -->
| イベントID | 意味 | 値 |
|---|---|---|
| SAMPLE_TIMEOUT | 環境光期限切れ（照度センサーの途絶） | なし |
<!-- patch:events:add:end -->

<!-- patch:reasons:add:begin -->
| 理由コード | 判断種別 | 意味 |
|---|---|---|
| SAMPLE_TIMEOUT_SAFE_OFF | SAFE_SIDE | AUTO中に環境光期限切れを検出したため消灯を目標とした |
| SAMPLE_STALE | ACCEPTED | AUTO以外で環境光期限切れを受け，最終環境光を未受信に戻した |
<!-- patch:reasons:add:end -->

### 2.3 振る舞い

- AUTO中のSAMPLE_TIMEOUTは，判断種別SAFE_SIDE，要求モードOFF，最終環境光を未受信，CMD(0)とする．入力が回復しても自動でAUTOに戻らない（v1 のLGT-004.3と同じ考え方）．
- OFF・MANUAL・FAULT中のSAMPLE_TIMEOUTは，判断種別ACCEPTED，要求モードを変えず，最終環境光を未受信に戻し，指令を出さない．その後のREQ_AUTOでは自動輝度が20（未受信の値）になる．
- FAULT中に指令を発行するのはREQ_OFFだけ，という規則（LGT-003.4）を維持する．

### 2.4 遷移表の差分（§6）

新しい行は T-301〜T-304．既存の行は変更しない．変更後は4状態×10イベント＝40組，73行．

<!-- patch:transitions:begin -->
```csv
op,row_id,state,event,priority,guard,decision,next_state,updates,command,reason,requirements
add,T-301,OFF,SAMPLE_TIMEOUT,1,ALWAYS,ACCEPTED,OFF,最終環境光:=未受信,NO_CHANGE,SAMPLE_STALE,LGT-004.6
add,T-302,MANUAL,SAMPLE_TIMEOUT,1,ALWAYS,ACCEPTED,MANUAL,最終環境光:=未受信,NO_CHANGE,SAMPLE_STALE,LGT-004.6
add,T-303,AUTO,SAMPLE_TIMEOUT,1,ALWAYS,SAFE_SIDE,OFF,最終環境光:=未受信,CMD(0),SAMPLE_TIMEOUT_SAFE_OFF,LGT-004.6;LGT-004.4
add,T-304,FAULT,SAMPLE_TIMEOUT,1,ALWAYS,ACCEPTED,FAULT,最終環境光:=未受信,NO_CHANGE,SAMPLE_STALE,LGT-004.6;LGT-003.4
```
<!-- patch:transitions:end -->

### 2.5 外部契約（§7）

- 期限監視契約（§7.4）: 出力にSAMPLE_TIMEOUTを加える．入力は変えない．SAMPLE_TIMEOUTの判断も他の期限切れと同じ経路で期限監視へ渡す（種類「その他」）．
- 言語間境界（§7.3）: 新しいイベントを表現し，LGT-006.1を適用する．`eval-base` 時点で言語間境界の実装がない比較対象では対象外．
- 入力契約・機器契約: 変更なし．

### 2.6 要求と検証方法の差分（§8）

<!-- patch:requirements:add:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-004.5 | 期限監視は起動時刻または最後の有効なSAMPLE（判断種別がERROR以外）から1000 ms以上経過したときSAMPLE_TIMEOUTを1回生成する．999 msでは生成しない．要求イベントでは起点を更新しない | 仮想時計による境界値テスト（999 ms，1000 ms），ERRORのSAMPLEと要求イベントで起点が更新されないことのテスト |
| LGT-004.6 | SAMPLE_TIMEOUTではAUTOならSAFE_SIDEで消灯を目標とし（CMD(0)），AUTO以外では要求モードを変えずに最終環境光を未受信に戻す．FAULTでは指令を出さない | 遷移表の行単位テスト，シナリオテスト（要求は届き続けSAMPLEだけが止まる） |
<!-- patch:requirements:add:end -->

## 3. 受入条件

共通の受入条件（`change-tasks.md` §5.1のCA-1〜CA-6）に加えて:

| ID | 受入条件 | 確認方法 |
|---|---|---|
| T3-AC1 | 要求が100 ms周期で届き続け，SAMPLEだけが止まった場合に，最後の有効なSAMPLEから1000 msでSAMPLE_TIMEOUTが1回生成される | 期限監視の仮想時計テスト（更新後ゴールデンの期限監視オラクル） |
| T3-AC2 | AUTO中のSAMPLE_TIMEOUTでOFFへ遷移し，消灯指令が判定される．保留中指令がある場合はCMD(t)の規則1によりNO_CHANGEになる | 行単位テスト，更新後ゴールデン |
| T3-AC3 | 範囲外のSAMPLE（ERROR）は環境光期限の起点を更新しない | 期限監視のテスト |
| T3-AC4 | INPUT_TIMEOUTとSAMPLE_TIMEOUTが同じ時刻に成立した場合の生成順が§2.1のとおりである | 期限監視のテスト |

## 4. 追加ゴールデンシナリオの要否

**要．** E06-08が `testdata/golden/changes/eval-t3-timeout/` に作る（同ディレクトリも閲覧制限の対象．`change-tasks.md` §4.1）．

1. 判断オラクル: 4状態それぞれでのSAMPLE_TIMEOUT，AUTOでの保留中SETがある場合，その後のREQ_AUTOで自動輝度が20になること
2. 期限監視オラクル: 999 ms・1000 msの境界，1回だけの生成，ERRORのSAMPLE・要求イベントで起点が更新されないこと，INPUT_TIMEOUTとの同時成立の順序

既存の基本ゴールデンは全て変更なしで成立する見込みである．ただし既存の期限監視オラクルで時刻が1000 msを超えるシナリオは，SAMPLE_TIMEOUTの生成が新たに期待値に加わりうる．該当の有無はE06-08が再導出して判定する．

## 5. 偏りの事前予想

`docs/evaluation/preregistration.md` §4.1の4による事前予想（推測）．

| 観点 | 予想 | 理由 |
|---|---|---|
| Bのコンパイラで検出できる見込み | 中 | イベントの直和型に列挙子が増えるため判断関数の分岐は指摘される見込み．期限監視の新しい計時と生成順は指摘されない |
| Cの独自機能で検出できる見込み | 中 | 期限監視契約・要求ID・テストの対応は辿れる見込み．期限監視の内部（計時の追加）を辿れるかは抽出器の範囲による（未確認） |

## 6. 前提・未確認事項

- 1000 ms は仮値であり，センサーの実際の周期・故障検出の要件と比べていない（未確認）．
- AUTO以外でSAMPLE_TIMEOUTをACCEPTEDとするのは，消灯を目標としないためSAFE_SIDEの定義（§5.5）に当たらないからである．
