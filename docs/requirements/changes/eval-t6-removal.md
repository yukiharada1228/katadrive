# T6 機能の削除 — 要求差分（評価用）

> **閲覧制限（`docs/evaluation/change-tasks.md` §4）．** 本書は評価用タスクの要求差分である．影響分析ツールの実装・レビューの担当（同 §4.2の制限対象）は，凍結タグ `impact-eval-freeze`（E12-09）が付くまで本書を開かない．開いてしまった場合は閲覧を中止し，同 §4.4の手順で記録する．

| 項目 | 内容 |
|---|---|
| タスクID | T6 |
| 区分 | 評価用（`docs/evaluation/change-tasks.md` §2） |
| base | `eval-base`（同 §3） |
| 差分の基準 | `docs/requirements/lighting.md` 確定版 v1（SHA-256 `17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f`），`docs/requirements/lighting-transitions.csv`（SHA-256 `7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1`） |
| 版 | 確定版 v1（2026-12-07，Issue E06-04） |
| 要求ID | `EXP-02`，`LGT-001`，`LGT-002`，`LGT-004`，`LGT-005`，`H6` |
| 開示 | 制限（`change-tasks.md` §4） |

研究用の仮仕様に対する差分である．本書は影響を受ける成果物を書かない（正解影響集合はE12-05が独立に作る）．

## 1. 目的

自動点灯（AUTO）の機能を削除する．照度センサーの入力（SAMPLE）と環境光に関する規則も，AUTOのほかに使い道がないため削除する．削除した要素の参照が残っていないことの確認を含む．

## 2. 要求差分

### 2.1 削除する要素（`lighting.md` §2，§4，§5）

| 区分 | 削除する要素 |
|---|---|
| 用語（§2） | 自動輝度，環境光サンプル，最終環境光 |
| 要求モード（§4） | AUTO |
| 状態変数（§4） | 最終環境光 |
| イベント（§5.1） | REQ_AUTO，SAMPLE |
| 数値（§5.2） | 照度の行，自動輝度の行，自動輝度の換算式と境界値 |
| 条件（§6.3） | LUX_OUT_OF_RANGE |
| 理由コード（§5.5） | INVALID_SAMPLE |
| 入力契約（§7.1） | 照度の受信と照明制御への受け渡し |
| 要求（§8） | LGT-002.3，LGT-002.4 |

<!-- patch:states:delete:begin -->
| 状態ID |
|---|
| AUTO |
<!-- patch:states:delete:end -->

<!-- patch:events:delete:begin -->
| イベントID |
|---|
| REQ_AUTO |
| SAMPLE |
<!-- patch:events:delete:end -->

<!-- patch:guards:delete:begin -->
| 条件ID |
|---|
| LUX_OUT_OF_RANGE |
<!-- patch:guards:delete:end -->

<!-- patch:reasons:delete:begin -->
| 理由コード |
|---|
| INVALID_SAMPLE |
<!-- patch:reasons:delete:end -->

削除した要求ID・理由コード・行IDは再利用しない（`lighting.md` §6.1，§8の規則）．

### 2.2 変更する要素

| 区分 | v1 | 変更後 |
|---|---|---|
| 要求モード（§2，§4） | OFF・MANUAL・AUTO・FAULT | OFF・MANUAL・FAULT |
| 目標出力（§2） | OFF・FAULTでは0，MANUALでは手動輝度，AUTOでは自動輝度 | OFF・FAULTでは0，MANUALでは手動輝度 |
| 入力期限の起点（§5.4） | 要求イベント（REQ_OFF・REQ_MANUAL・REQ_AUTO）またはSAMPLE | 要求イベント（REQ_OFF・REQ_MANUAL） |
| 入力期限切れ（§6.5） | 最終環境光を未受信に戻し，消灯を目標とする | 消灯を目標とする（最終環境光の更新はなくなる） |
| 期限監視契約（§7.4） | イベントの種類は要求・SAMPLE・その他 | 要求・その他 |
| 入力信号の前提（§5.4） | 要求・環境光サンプルが100 ms周期 | 要求が100 ms周期 |

- 照度センサーとその受信は例題の構成から外す（コンテキストマップの外部要素からも外れる）．
- 言語間境界（§7.3）: 削除したイベント・要求モードを言語間境界からも削除する．後方互換性のない変更として扱う（版の扱いはE16-01の規則）．`eval-base` 時点で言語間境界の実装がない比較対象では対象外．

### 2.3 遷移表の差分（§6）

AUTOの行（T-035〜T-051），REQ_AUTO・SAMPLEの行を削除し，入力期限切れの3行から最終環境光の更新を除く．変更後は3状態×7イベント＝21組，43行．

<!-- patch:transitions:begin -->
```csv
op,row_id,state,event,priority,guard,decision,next_state,updates,command,reason,requirements
delete,T-004,,,,,,,,,,
delete,T-005,,,,,,,,,,
delete,T-006,,,,,,,,,,
change,T-007,OFF,INPUT_TIMEOUT,1,ALWAYS,SAFE_SIDE,OFF,-,CMD(0),INPUT_TIMEOUT_SAFE_OFF,LGT-004.1;LGT-004.3;LGT-004.4
delete,T-021,,,,,,,,,,
delete,T-022,,,,,,,,,,
delete,T-023,,,,,,,,,,
change,T-024,MANUAL,INPUT_TIMEOUT,1,ALWAYS,SAFE_SIDE,OFF,-,CMD(0),INPUT_TIMEOUT_SAFE_OFF,LGT-004.1;LGT-004.3;LGT-004.4
delete,T-035,,,,,,,,,,
delete,T-036,,,,,,,,,,
delete,T-037,,,,,,,,,,
delete,T-038,,,,,,,,,,
delete,T-039,,,,,,,,,,
delete,T-040,,,,,,,,,,
delete,T-041,,,,,,,,,,
delete,T-042,,,,,,,,,,
delete,T-043,,,,,,,,,,
delete,T-044,,,,,,,,,,
delete,T-045,,,,,,,,,,
delete,T-046,,,,,,,,,,
delete,T-047,,,,,,,,,,
delete,T-048,,,,,,,,,,
delete,T-049,,,,,,,,,,
delete,T-050,,,,,,,,,,
delete,T-051,,,,,,,,,,
delete,T-055,,,,,,,,,,
delete,T-056,,,,,,,,,,
delete,T-057,,,,,,,,,,
change,T-058,FAULT,INPUT_TIMEOUT,1,ALWAYS,SAFE_SIDE,FAULT,-,NO_CHANGE,INPUT_TIMEOUT_SAFE_OFF,LGT-004.1;LGT-004.3;LGT-004.4;LGT-003.4
```
<!-- patch:transitions:end -->

### 2.4 要求と検証方法の差分（§8）

<!-- patch:requirements:delete:begin -->
| 要求ID |
|---|
| LGT-002.3 |
| LGT-002.4 |
<!-- patch:requirements:delete:end -->

<!-- patch:requirements:change:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-001.1 | 要求モードはOFF・MANUAL・FAULTのちょうど一つであり，同時に二つを取らない | 型またはデータ表現のレビュー，表現できない組合せのcompile-fail（言語が対応する場合）または不正状態の構築失敗テスト |
| LGT-001.2 | MANUALは手動輝度を，FAULTは故障理由を必ず持ち，OFFはパラメータを持たない | 同上．遷移表の全行で次状態のパラメータが決まることを遷移表検査で確認 |
| LGT-003.1 | FAULT中のREQ_MANUALはREJECTED（FAULT_ACTIVE）とし，状態を変えない | 遷移表の行単位テスト，モデル検査（FAULTから復帰条件を満たすRESET以外でOFF・MANUALへ到達しない） |
| LGT-004.1 | INPUT_TIMEOUTではどの状態でも消灯を目標とし，判断種別をSAFE_SIDEとする．OFF・MANUALではCMD(0)を判定し，FAULTでは指令を出さない | 仮想時計を使ったシナリオテスト，障害注入（入力欠損） |
| LGT-004.2 | 期限監視は最後の有効な要求（判断種別がERROR以外．§7.4）から500 ms以上経過したときINPUT_TIMEOUTを1回生成する．499 msでは生成しない | 仮想時計による境界値テスト（499 ms，500 ms），ERRORの入力で起点が更新されないことのテスト |
| LGT-004.3 | 入力回復後も自動では点灯に戻らない | シナリオテスト（期限切れ→要求の再開前はOFFのまま） |
| LGT-005.6 | 発行した全ての指令は，一致する成功応答・失敗応答・応答期限切れのいずれかで解消される．入力が応答期限より短い周期で変わり続けても，無応答・失敗の機器ではFAULTへ遷移する | シナリオテスト（MANUALで100 msごとに要求輝度を変え，機器が応答しない→最初の指令の発行から200 msでFAULT），プロパティテスト（発行した指令IDの応答・期限切れがIGNOREDにならない） |
<!-- patch:requirements:change:end -->

## 3. 受入条件

共通の受入条件（`change-tasks.md` §5.1のCA-1〜CA-6）に加えて:

| ID | 受入条件 | 確認方法 |
|---|---|---|
| T6-AC1 | AUTO・REQ_AUTO・SAMPLE・最終環境光・自動輝度の換算・INVALID_SAMPLEが，実装・テスト・文書から削除されている（削除済みの要素を参照するテストが残っていない） | テスト一覧と要求IDの対応表，削除した識別子の検索結果を記録 |
| T6-AC2 | 変更後の21組・43行の全てで判断が遷移表と一致する | 更新後ゴールデン，行単位テスト |
| T6-AC3 | 入力期限の起点が要求イベントだけで更新される | 期限監視のテスト |
| T6-AC4 | LGT-005.6のシナリオがMANUALで成立する | シナリオテスト |

## 4. 追加ゴールデンシナリオの要否

**要．** E06-08が `testdata/golden/changes/eval-t6-removal/` に作る（閲覧制限の対象．`change-tasks.md` §4.1）．

1. 基本ゴールデンのうちAUTO・REQ_AUTO・SAMPLEを含むシナリオの扱い（削除または同じ意図のMANUALでの書き換え．どれが該当するかはE06-08が判定し，対応表を残す）
2. LGT-005.6の書き換えたシナリオ（MANUALで要求輝度が変わり続け，機器が応答しない）
3. 期限監視: SAMPLEが種類から外れた後の入力期限の起点

## 5. 偏りの事前予想

`docs/evaluation/preregistration.md` §4.1の4による事前予想（推測）．

| 観点 | 予想 | 理由 |
|---|---|---|
| Bのコンパイラで検出できる見込み | 高 | 列挙子・フィールドの削除により，参照箇所の多くがコンパイルエラーになる見込み |
| Cの独自機能で検出できる見込み | 中 | 削除ノードの旧グラフからの伝播（仕様書§17.1）で，要求・テスト・文書・入力受信の削除候補を辿れる見込み．テストデータやコメントに残る参照は抽出範囲による（未確認） |

## 6. 前提・未確認事項

- AUTOを削除しても，例題の残りの規則（保留中指令・FAULT・入力期限）は成立する．
- 削除は機能の縮小であり，削除の判断の妥当性（製品として不要か）は扱わない．
