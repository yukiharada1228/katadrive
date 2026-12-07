# ベースラインA: 照明例題のC実装

状態: 初版（2026-12-07）．Issue: E05-02（#60）．要求ID: `EXP-01`，`LGT-001`〜`LGT-005`（枝番は `docs/requirements/lighting.md` §8）．

比較実験の比較対象A（「良く設計されたC」）である．照明例題の仕様（`docs/requirements/lighting.md` 確定版 v1，遷移表 `docs/requirements/lighting-transitions.csv`）だけを根拠に，C11で判断関数と期限監視を実装した．比較対象を弱く作らないこと（`EXP-01`）を目的に，tagged union・純粋関数・範囲検査付きの値型・警告の最大化・4種類のOSS静的解析・テスト階層（unit・境界値・property・compile-fail・ゴールデン）を適用した．

研究用の例題の実装であり，量産品・安全関連の部品ではない．MISRA C等のコーディング規約への準拠は主張しない（Issue E05-02のNon-goals．有償ツールなしでは検証できない）．

## 1. 構成

| パス | 内容 |
|---|---|
| `include/kd_lighting.h`，`src/kd_lighting.c` | 照明制御の判断関数 `kd_lighting_decide` と型（状態・イベント・判断・指令） |
| `include/kd_deadline.h`，`src/kd_deadline.c` | 期限監視（仕様§5.4・§7.4）．時刻を引数で受け取る |
| `adapter/kdh_adapter.c` | 共通ハーネス `kd-harness`（E05-01）の規約 `KDH/1` のアダプタ．入出力の変換だけを行う |
| `tests/test_lighting.c`，`tests/kd_test.h` | unit・境界値・propertyのテスト（外部のテストフレームワークを使わない） |
| `tests/compile_fail/` | compile-failテスト（4件） |
| `tests/object_check_negative/`，`tests/analyzer_negative/` | 検査自体の負例（グローバル変数・malloc，NULL参照）．ベースラインの一部ではない |
| `scripts/check_objects.py` | オブジェクトの記号表から動的メモリと書込み可能な静的データを検査する |
| `scripts/mutation_smoke.py` | 手で選んだ10個の欠陥を1つずつ入れ，テストが失敗することを確かめる |
| `Makefile` | ビルド・テスト・解析・ゴールデンの全ターゲット（§7） |
| `.clang-tidy`，`cppcheck-suppressions.txt`，`.clang-format` | 静的解析と整形の設定 |

KataDriveのワークスペース（ルートの `Cargo.toml`）には含めない（ADR-0005 §1．`benchmarks` は除外済み）．生成物はルートの `target/baseline-c/` に置く（git管理外）．

## 2. 設計判断

| # | 判断 | 理由・代替案 |
|---|---|---|
| D1 | 要求モードは `enum` のタグと `union` のペイロードの組（tagged union）とし，MANUAL・AUTOは輝度，FAULTは故障理由，OFFはペイロードなしとする．構築は `kd_mode_off/manual/auto/fault` の関数で行う | LGT-001．Cでは不正な組合せを型で禁止できないため，`kd_state_is_valid` で表現の不変条件（タグの範囲，AUTOの輝度20〜80，指令ID≠0など）を検査し，テストとpropertyで全ての判断の後に確かめる |
| D2 | 輝度・照度・指令IDは1メンバーの構造体（`kd_brightness_t` 等）で包み，`kd_*_from_raw` だけが範囲を検査して作る．範囲外は `false` を返し，丸め・飽和・剰余をしない | LGT-002・LGT-005.5．整数をそのまま渡すと範囲検査を飛ばせるため．構造体で包むと，生の整数や別の量（照度）を渡すコードはコンパイルできない（compile-failテストで確認） |
| D3 | 判断関数 `kd_lighting_decide(const kd_state_t *, const kd_event_t *)` は入力をconstポインタで受け，判断（判断種別・理由・指令・次状態）を値で返す純粋関数とする．I/O・時刻・グローバル変数・静的変数・動的メモリを持たない | 仕様§3（照明制御は純粋な判断関数）．呼出し側が状態を持つため，テストで同じ入力を2回与えて結果が同じこと（決定性）を確かめられる |
| D4 | イベントは生の値（`uint32_t`）を持ち，範囲の判定は判断関数が行う | 仕様§7.1（範囲外の非負整数は照明制御へ渡しERRORの判断を受ける）．32ビットはゴールデン入力の最大値（4294967295）を含む．32ビットに収まらない値はアダプタが `ERROR` 応答を返す（切り詰めない．`harness.md` §3.6） |
| D5 | 遷移表の各組を，イベントごとの関数（`on_req_manual` 等）で条件の優先順に判定する．各分岐に対応する行ID（T-001〜T-069）を注釈で書く | 遷移表と1対1に対応させ，レビューで行の抜けを確かめやすくするため．表駆動（遷移表を配列で持つ）も検討したが，状態更新と CMD(t) の適用順（仕様§6.1）を関数で書く方が誤りにくいと判断した（推測．比較はしていない） |
| D6 | 指令の決定規則 CMD(t)（仕様§5.3）は1つの関数 `cmd` にまとめ，保留中指令の有無→確認済み出力との一致→発行の順で判定する．指令IDは65535の次を1にする | LGT-005.2．保留中指令の置き換え禁止を1か所で保証する |
| D7 | ERRORとSAFE_SIDEは別の判断種別とし，ERROR・REJECTED・IGNOREDは共通の関数 `unchanged` で状態を変えず指令を出さない | LGT-004.4 |
| D8 | 列挙外のイベントタグには，仕様v1にない理由コード `KD_REASON_INVALID_EVENT_TAG`（判断種別ERROR，状態不変）を返す | コンストラクタでは作れない値であり，ゴールデン入力では発生しない．`switch` の後に何も返さないのはC11で未定義動作になるため防御として置いた．タグの検査は本来言語間境界（INT-03，E16-01）の責務である |
| D9 | 期限監視も，前の監視状態をconstポインタで受け，次の状態を出力引数に書く形にした．応答期限は4枠の固定配列で持ち，空きがない場合は `KD_DEADLINE_ERR_CAPACITY` を返す（黙って捨てない）．時刻の巻き戻りは `KD_DEADLINE_ERR_TIME_REVERSED` とし期限切れを生成しない | 仕様§5.4・§7.4．照明制御は保留中指令を最大1件に保つため，結合時に使う枠は1つである．期限監視は照明制御の状態を見ないため（§7.4），その不変条件に依存しない大きさにした．同時刻に複数の期限切れがある場合の順序（入力期限を先，次に枠の順）は仕様にないため本実装の仮定である |
| D10 | 型はすべて固定幅整数（`uint8_t`・`uint16_t`・`uint32_t`・`uint64_t`）と `bool`．浮動小数点を使わない | 自動輝度の換算は整数演算（途中の最大値60000） |
| D11 | アダプタは1行ずつ `fgets` で読み，固定長のバッファ（1024バイト）とスタック上の変数だけを使う．判断をしない | `harness.md` §3.6（公平性の取り決め）．能力は `decision deadline state inject wide` を全て宣言する |

## 3. 仕様との対応

- 遷移表の69行は `src/kd_lighting.c` の分岐の注釈と，`tests/test_lighting.c` の `transition_rows_T001_T069`（行ごとに初期状態・イベント・期待する判断・指令・次状態を手で書いた表．69行がT-001から順に並ぶことも検査する）で対応付けた．
- テストの期待値は遷移表から手で導出した．実装の出力から期待値を作っていない．
- 仕様と本実装の解釈が分かれうる箇所: D8（列挙外のタグ），D9（同時刻の期限切れの順序，枠の数）．いずれもゴールデン入力には現れない．

## 4. コンパイラ警告と静的解析

### 4.1 指定フラグとツール

| 項目 | 内容 |
|---|---|
| 言語 | C11（`-std=c11`） |
| 警告 | ADR-0006 §4 のフラグ（`-Wall -Wextra -Wpedantic -Werror`，`-O2 -g`）に加え，`-Wconversion -Wsign-conversion -Wshadow -Wswitch-enum -Wswitch-default -Wcast-qual -Wcast-align -Wstrict-prototypes -Wmissing-prototypes -Wold-style-definition -Wundef -Wwrite-strings -Wpointer-arith -Wformat=2 -Wnull-dereference -Wvla -Wdouble-promotion -Wfloat-equal` と `-fno-common`．全ての警告をエラーにする |
| 静的解析1 | Clang Static Analyzer（`clang --analyze`，`-analyzer-werror`） |
| 静的解析2 | GCC static analyzer（`gcc -fanalyzer -Werror`） |
| 静的解析3 | cppcheck（`--enable=warning,style,performance,portability --inconclusive --check-level=exhaustive`，指摘があれば終了コード1） |
| 静的解析4 | clang-tidy（`bugprone-*`，`cert-*`，`clang-analyzer-*`，`misc-*`，`performance-*`，`portability-*`，`readability-*`．全てエラー．除外は§4.2） |
| 整形 | clang-format（`.clang-format`．差分があれば失敗） |

対象は判断関数・期限監視・アダプタ・テスト（`src/`，`adapter/`，`tests/test_lighting.c`）である．2026-12-07のローカル実行で使った版は証跡（§8）の `record.md` にある: Apple clang 21.0.0，GCC 16.2.0（Homebrew），cppcheck 2.22.0（Homebrew），clang-tidy 23.1.6（PyPIの `clang-tidy` パッケージ），clang-format 21.1.8（PyPIの `clang-format` パッケージ）．

各解析器が実際に指摘を出せることは，NULL参照を含む負例（`tests/analyzer_negative/null_deref.c`）で4つとも失敗し，出力にNULL参照の指摘が含まれることで確かめる（`make analyze-negative`）．

### 4.2 指摘の解決と抑制

ローカル実行で出た指摘と対応（全て2026-12-07）:

| ツール | 指摘 | 対応 |
|---|---|---|
| cppcheck | `variableScope`（変数の有効範囲を狭められる）2件 | コードを修正 |
| clang-tidy | `readability-trailing-comma` 7件 | コードを修正（列挙と初期化子の末尾にカンマ．指摘のなかったヘッダの列挙にも同じ修正を加えた） |
| clang-tidy | `clang-analyzer-optin.core.EnumCastOutOfRange` 3件（テストで列挙外の値を意図的に作る箇所） | 該当行だけ `NOLINT(clang-analyzer-optin.core.EnumCastOutOfRange)` で抑制し，理由を同じ行に書いた（`tests/test_lighting.c`．不正なタグ・故障理由の検出を試すため） |
| clang-tidy | `readability-implicit-bool-conversion` 9件（`&&`・`||` の結果を `bool` で返す箇所） | 検査を無効にした（下表） |
| clang-tidy | `clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling` 121件（`snprintf`・`fprintf`・`fputs` 等） | 検査を無効にした（下表） |
| Clang Static Analyzer，GCC `-fanalyzer` | なし | － |

`.clang-tidy` で無効にした検査と理由:

| 検査 | 理由 |
|---|---|
| `bugprone-easily-swappable-parameters` | 同じ型の引数を並べる関数（理由コードを3つ受ける `on_ack_negative` など）全てで出る．引数の取り違えはテストの遷移表で確かめる |
| `readability-identifier-length` | `t`（目標輝度）・`d`（判断）などの短い名前を仕様の記号に合わせて使うため |
| `readability-magic-numbers` | テストの期待値は遷移表から手で導出した数値であり，名前を付けると表との対応が読みにくくなる．実装側の定数は `#define` で名前を付けた |
| `readability-function-cognitive-complexity` | テストの表と `main` のアダプタの分岐で出る．複雑さの指標は比較実験（E06-06・E17）で別に測る |
| `readability-implicit-bool-conversion` | C11では `&&`・`||` の結果の型が `int` であり（C11 6.5.13，6.5.14），論理式を `bool` で返す全ての箇所で出る．意図しない縮小変換は `-Wconversion` で検出する |
| `misc-include-cleaner` | 標準ヘッダの細かな対応付け（`stdint.h` と `inttypes.h` の重複など）で出る．ヘッダの依存はビルドで確かめる |
| `cert-err33-c` | `snprintf`・`fputs` 等の戻り値を `(void)` で明示的に捨てる箇所で出る．出力の失敗はハーネスが応答なしとして `error` に数える（`harness.md` §3.5） |
| `clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling` | C11の附属書Kの関数（`snprintf_s` 等）への置き換えを求めるが，附属書Kは任意の機能であり，glibc・newlib・macOSのlibcは提供しない．`snprintf` は長さを引数に取る |

cppcheckの抑制（`cppcheck-suppressions.txt`）はない（空）．

## 5. 動的メモリ・グローバル可変状態を使わないことの確認

- コード上の規則: 判断関数・期限監視・アダプタは `malloc` 等を呼ばず，ファイルスコープの変数と関数内の `static` 変数（`static const` の表を除く）を持たない．全ての状態は呼出し側の自動変数（アダプタでは `main` のスタック）にある．
- 機械検査: `make no-heap-no-globals` が，`kd_lighting.o`・`kd_deadline.o`・`kdh_adapter.o` の記号表を `nm` で読み，(a) malloc族（`malloc`，`calloc`，`realloc`，`free`，`strdup`，`getline` など）の参照，(b) 書込み可能なデータ領域（初期化済みデータ，BSS，common）の記号，の両方がないことを確かめる．Mach-O（macOS）では `nm -m` で節の名前を見て `__DATA` 中の `__const` 以外を，ELF（Linux）では記号の種類 `b B d D C g G s S` を書込み可能とみなす．
- 検査の負例: グローバル変数・関数内の `static` 変数・`malloc` を含む `tests/object_check_negative/global_and_heap.c` を同じ検査にかけ，指摘が出ることを確かめる（`--expect-fail`）．
- 限界: 記号を持たない書込み可能データ（コンパイラが記号を出さない場合）は検出できない．標準ライブラリ内部（`stdio` のバッファ等）の動的メモリとグローバル状態は対象外である（アダプタの入出力に `stdin`・`stdout` を使う）．判断関数と期限監視は標準ライブラリの関数を呼ばない（`<stdbool.h>`・`<stdint.h>` の型だけを使う）．

## 6. テスト

### 6.1 テスト階層

区分はE24-01がKataDriveのコアに求める区分（unit・境界値・property・compile-fail）に合わせ，ゴールデンシナリオを加えた．E24-01（M2）は2026-12-07時点で未着手であり，区分の名前はE24-01のScopeの記述に合わせた（正式な対応付けの形式はE23-01で決まる）．

| 区分 | 件数 | 実体 | コマンド |
|---|---|---|---|
| unit | 7 | 遷移表の全69行（行ごと），表現の不変条件，列挙外タグ，短い列（入力回復後に点灯しない，保留中指令を置き換えない，FAULT中の再消灯，FAULT中の各行が保留中指令によらず指令を出さない） | `make test` |
| 境界値 | 9 | 輝度0/1/99/100/101/255/256/65535/65536/4294967295と0〜255の全値，照度0/100000/100001，換算0/16/17/999/1000/100000，指令ID 0/1/65535/65536/65537，指令IDの巡回65535→1，復帰条件，入力期限499/500 ms，応答期限199/200 ms，時刻の巻き戻り・枠の上限 | `make test` |
| property | 3 | 乱数のイベント列400系列×200イベントでの不変条件P1〜P12（下記），照度0〜100000の全値で自動輝度が20〜80かつ単調，期限監視の乱数列400系列×200操作 | `make test` |
| compile-fail | 4 | 生の整数を輝度として渡す，照度を輝度に代入する，生の整数を指令IDに代入する，constの状態を書き換える．各ファイルは `KD_COMPILE_FAIL_CONTROL` を定義すると通ることも確かめる（失敗の原因が対象の行であること） | `make compile-fail` |
| ゴールデン（シナリオ） | 16 | `testdata/golden/` の全シナリオ（判断13，期限監視3）を `kd-harness` で実行 | `make golden` |

propertyテストは固定のseed（既定 `20204881154`）の xorshift64* を使う．環境変数 `KD_PROP_SEED` でseedを変えられ，失敗時は seed・系列番号・ステップ・イベントを表示するため，同じ失敗を再現できる．外部のpropertyテスト用ライブラリは使っていない（C用の広く使われるライブラリを選定していないため．縮小（shrinking）の機能はない）．

property P1〜P12（`tests/test_lighting.c` の `test_property_invariants` の注釈）: P1 決定性，P2 次状態の妥当性，P3 ERROR・REJECTED・IGNOREDで状態不変・指令なし，P4 未解消の保留中指令がある間は指令なし，P5 FAULT中に指令を出すのはREQ_OFFのみ，P6 FAULTから出るのは復帰条件を満たすRESETのみ，P7 FAULTへ入るのは一致した失敗応答・応答期限切れのみで消灯指令を伴う，P8 確認済み出力は一致した応答でのみ変わる，P9 発行する指令IDは0でなく次の指令IDと一致し65535の次は1，P10 保留中指令と一致する応答・期限切れはIGNOREDにならない，P11 SETの輝度は1〜100，P12 INPUT_TIMEOUTは常にSAFE_SIDEで要求モードをOFFまたはFAULTにする．

### 6.2 要求とテストの対応

| 要求ID | unit | 境界値 | property | compile-fail | ゴールデン |
|---|---|---|---|---|---|
| LGT-001.1 | 遷移表の行，`mode_tagged_union_and_validity` | － | P2 | － | S01，S04，S08 |
| LGT-001.2 | 遷移表の行，`mode_tagged_union_and_validity` | － | P2 | － | S01，S03，S04，S11 |
| LGT-002.1 | 遷移表の行 | `brightness_*` | P11 | `raw_int_as_brightness` | S02，S04，S06，S13 |
| LGT-002.2 | 遷移表の行（101→ERROR） | `brightness_*` | － | `raw_int_as_brightness` | S02，S13 |
| LGT-002.3 | 遷移表の行 | `lux_*` | － | `lux_as_brightness` | S03，S04，S06，S13 |
| LGT-002.4 | 遷移表の行 | `auto_conversion_*` | `auto_brightness_all_lux` | `lux_as_brightness` | S03，S04 |
| LGT-003.1 | 遷移表の行 | － | P6 | － | S06 |
| LGT-003.2 | 遷移表の行，`fault_off_retry_only_on_request` | `recovery_condition_boundaries` | P6 | － | S06，S07，S08 |
| LGT-003.3 | 遷移表の行 | － | P7 | － | S06，S07，S08，S10 |
| LGT-003.4 | 遷移表の行，`fault_off_retry_only_on_request`，`fault_rows_issue_nothing_for_any_pending` | － | P5 | － | S06，S07 |
| LGT-004.1 | 遷移表の行，`no_auto_relight_after_timeout` | － | P12 | － | M01，S05，S07 |
| LGT-004.2 | － | `input_deadline_499_500`，`ack_deadline_199_200`，`deadline_time_reversal_and_capacity` | `deadline_monitor_random_sequences` | － | M01，M02，M03 |
| LGT-004.3 | `no_auto_relight_after_timeout` | － | － | － | S05 |
| LGT-004.4 | 遷移表の行，`invalid_event_tag_is_error` | － | P3 | － | M02，S02〜S06，S09，S13 |
| LGT-005.1 | 遷移表の行 | － | P8 | `decide_mutates_input` | S01，S11 |
| LGT-005.2 | 遷移表の行，`pending_not_replaced_until_timeout` | `command_id_wrap_65535_to_1` | P4，P9 | `raw_int_as_command_id` | S01，S05，S10，S11，S12 |
| LGT-005.3 | 遷移表の行 | － | P3 | － | S09 |
| LGT-005.4 | 遷移表の行，`fault_off_retry_only_on_request` | － | P8 | － | M03，S06，S07，S08 |
| LGT-005.5 | 遷移表の行 | `command_id_0_1_65535_65536` | － | `raw_int_as_command_id` | S09，S12，S13 |
| LGT-005.6 | 遷移表の行，`pending_not_replaced_until_timeout` | `ack_deadline_199_200` | P10，`deadline_monitor_random_sequences` | － | M03，S07，S08，S10 |

LGT-006（言語間境界）は本Issueの範囲外である（C ABIはE16系）．

### 6.3 テストの感度（ミューテーションのスモーク検査）

`make mutation-smoke` は，誤りやすいと判断した10個の欠陥（指令IDが65535の次に0になる，輝度・照度の上限の1ずれ，保留中指令の置き換え，復帰条件で保留中指令を見ない，FAULT中のINPUT_TIMEOUT・成功応答で指令を出す，自動輝度の上限処理の誤り，入力期限の `>=` を `>` にする，ERRORの入力で期限の起点を更新する）を1つずつソースの複製に入れ，テストが失敗することを確かめる．初回の実行で「FAULT中の成功応答で目標出力に追従する」欠陥が検出されなかったため，`fault_rows_issue_nothing_for_any_pending` を追加した（初期状態から到達する状態ではFAULT中の保留中指令は常に消灯であり，この欠陥が表に出ないため，保留中のSETを注入して仕様§6.4の規則そのものを確かめる）．10個は網羅的なミューテーション解析ではない．

## 7. 実行方法とCI

```sh
make -C benchmarks/c ci GCC_ANALYZER=gcc-16    # macOS（Homebrewの gcc-16 を使う例）
make -C benchmarks/c ci CC=gcc GCC_ANALYZER=gcc CLANG=clang   # Linux（CIと同じ）
```

`ci` は `format-check`，`test`，`compile-fail`，`no-heap-no-globals`，`analyze`（4種），`analyze-negative`，`mutation-smoke`，`golden` を順に実行する．前提の道具は C コンパイラ，`clang`，GCC，`cppcheck`，`clang-tidy`，`clang-format`，`python3`，`cargo`（`kd-harness` のビルド），`make`，`nm` である．macOSでPyPI版の `clang-tidy` を使う場合，Makefile が `xcrun --show-sdk-path` でSDKを渡す．

GitHub Actions の検査は `.github/workflows/ci-baseline-c.yml`（ジョブ `baseline-c`，Ubuntu 24.04）である．2026-12-07時点で，このアカウントのジョブにはランナーが割り当てられず，GitHub上では未実行である．同じ `make -C benchmarks/c ci` のローカル実行（macOS）の記録が§8の証跡にある．Ubuntu 24.04のGCC 13・cppcheck 2.13（Ubuntuのパッケージ版．ローカルの2.22と異なる）での結果は未確認である．

## 8. 実装工数と証跡

実装工数はE06-05の形式（`docs/evaluation/measurement-protocol.md`，`katadrive.effort-record` 1.0.0）で記録した: [`evidence/test/2026-12-07-e05-02-baseline-c/raw/effort-record.json`](../../evidence/test/2026-12-07-e05-02-baseline-c/raw/effort-record.json)（`data_status: reference`，`task: initial_implementation`，`comparison_target: A`，`actor_type: ai`）．AIエージェントによる実施であり，人時ではない（同 §6.1）．ビルド・テスト・解析・ゴールデンのローカル実行の記録は同じディレクトリの `record.md` にある．

## 9. 既知の制限と未確認事項

- 実装担当（AIエージェント）と別の担当によるレビューは未実施である（Issueの検証計画．ベースライン間の同等性レビューはE05-05）．Cとしての慣用性・品質の評価はレビュー担当の技量に依存する（Issueのリスク）．
- 未確認: GitHub Actions上での実行（ランナー未割当），Ubuntu 24.04のGCC 13・clang 18・cppcheck 2.13での警告・解析の結果，ELF（Linux）での `check_objects.py` の判定．
- ターゲット（`arm-none-eabi-gcc`，Cortex-M4．ADR-0006 §4）でのビルドは行っていない．性能・ROM/RAMの測定はE06-06・E17の範囲である．
- propertyテストは自作の乱数列で，縮小の機能を持たない．乱数列の分布（どの行をどれだけ踏むか）は測っていない．
- `KD_REASON_INVALID_EVENT_TAG`（D8）は仕様v1にない理由コードである．仕様に取り込むかはE16-01（言語間境界の符号化）の判断に委ねる．
- 静的解析の結果は使ったツールの版と検査の選択に依存する．指摘がないことは欠陥がないことを意味しない．
