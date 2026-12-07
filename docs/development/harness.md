# 共通テストハーネスとシナリオ実行器（kd-harness）

状態: 初版（2026-12-07）．Issue: E05-01（#59）．要求ID: `EXP-01`，`VFY-01`，`LGT-006`．

本書は，照明例題のゴールデン入力列と期待値オラクル（`testdata/golden/`，E06-02）を，言語によらず同じ手順で各実装に与え，期待値との差分を報告する実行器 `kd-harness` と，実装側が用意するアダプタの規約を定める．比較対象A（C）・B（Rust）・C（KataDrive）・D（既存状態機械OSS）とC ABI（E16-04）は，本書のアダプタ規約に従うアダプタを用意して同じコマンドで実行する．

対象外: 仮想時計・障害注入を含むシミュレータ（E15），各ベースラインとC ABIのアダプタ本体（E05-02〜E05-04，E16-04），ベースライン間の同等性レビュー（E05-05）．

## 1. 構成

| パス | 内容 |
|---|---|
| `tools/harness/src/main.rs`，`src/cli.rs` | コマンド `kd-harness`（`run`，`list`） |
| `tools/harness/src/golden.rs` | ゴールデンファイル（形式 1.x）の読込みと検査．期待値の導出や変更はしない |
| `tools/harness/src/protocol.rs` | アダプタ規約 `KDH/1`（§3）とアダプタのプロセス管理（応答の時間制限を含む） |
| `tools/harness/src/runner.rs` | シナリオの実行，比較，テキスト報告とJSON報告（§5） |
| `tools/harness/src/json.rs`，`src/sha256.rs` | 標準ライブラリだけで書いたJSONの読み書きとSHA-256（外部crateに依存しないため） |
| `tools/harness/src/bin/kd-harness-dummy.rs` | 実行器自体を試すRustのダミーアダプタ（§6）．照明の実装ではない |
| `tools/harness/c/src/dummy_adapter.c`，`c/Makefile` | 同じ挙動のCのダミーアダプタ（§6） |
| `tools/harness/tests/fixtures/toy/` | ダミーの挙動（トイ挙動）に対するフィクスチャ．照明のオラクルではない |
| `tools/harness/tests/harness_cli.rs` | Rustダミーによる実行器の結合テスト（`cargo test`） |
| `tools/harness/selftest.sh`，`check_selftest.py` | CとRustの両ダミーによる実行器の自己テスト（CIの検査 `harness`．§8） |

`kd-harness` は `host-tool` 層のcrateであり（ADR-0004，ADR-0005），外部crateにもワークスペース内の他のcrateにも依存しない．

## 2. 実行方法

```sh
make -C tools/harness/c dummy                  # Cのダミーアダプタをビルド
cargo build -p kd-harness --locked --bins      # 実行器とRustのダミーアダプタをビルド

# C実装とRust実装を同じコマンドで実行する（-- の後ろがアダプタの起動コマンド）
target/debug/kd-harness run --golden testdata/golden --out target/h/c.json    -- target/c-harness/dummy_adapter
target/debug/kd-harness run --golden testdata/golden --out target/h/rust.json -- target/debug/kd-harness-dummy

# ゴールデンファイルの検査と一覧
target/debug/kd-harness list --golden testdata/golden
```

| 引数 | 意味 |
|---|---|
| `--golden <ファイル|ディレクトリ>` | 入力．複数指定できる．ディレクトリは直下の `*.jsonl` を名前順に読む．シナリオIDの重複は誤り |
| `--out <パス>` | JSON報告の出力先（§5）．省略時はテキスト報告だけ |
| `--timeout-ms <n>` | アダプタの1応答・終了待ちの制限時間（既定10000）．超えたシナリオは `error` |
| `--source-commit <SHA>` | 報告に記録する被検査ソースのコミット（`EVD-01`）．実行器は自分でgitを読まない |
| `--max-diffs <n>` | テキスト報告に出す差分の上限（シナリオごと，既定20）．JSON報告は全件 |
| `--quiet` | テキスト報告を出さない |

終了コード: 0 = 全シナリオが `passed`，1 = `failed`・`error`・`not_run` のいずれかがある（未実行を成功として扱わない），2 = 引数またはゴールデン入力の誤り．

## 3. アダプタ規約 `KDH/1`

### 3.1 方式

- 被検査の実装ごとに，アダプタ（実行ファイル）を1つ用意する．実行器はシナリオごとにアダプタを1回起動し，標準入力へ要求を1行書き，標準出力から応答を1行読む．どの言語の実装にも同じテキストの規約を使う．Rustのライブラリ関数やC ABIのような関数呼出しの実装は，その関数を呼ぶ小さなアダプタ実行ファイルで包む．
- 行はASCII，改行はLF（CRLFも受け付ける）．フィールドは半角空白1個で区切る．`-` は「なし」（JSONの `null`）を表す．整数は10進表記（先頭の0なし）で，実行器は整数として比較する．
- 標準エラー出力は自由に使ってよい．実行器は末尾4096バイトまでを報告の `adapter_stderr` に記録する．
- アダプタはゴールデンファイルを読まない．期待値を見ずに，受け取った入力だけから応答する．

### 3.2 起動時の挨拶と能力

アダプタは起動直後に1行を出す．

```
KDH 1 <アダプタ名> <能力>...
```

| 能力 | 意味 | ない場合 |
|---|---|---|
| `decision` | 判断オラクル（`katadrive.golden.lighting.decision`）を実行できる | 判断シナリオは `not_run` |
| `deadline` | 期限監視オラクル（`katadrive.golden.lighting.deadline_monitor`）を実行できる | 期限監視シナリオは `not_run` |
| `state` | 各イベント後の状態を応答に含める | 状態の7項目を比較せず，報告の `not_compared` に列挙する |
| `inject` | 初期状態の注入（`INIT`）を受け付ける | `requires_state_injection: true` のシナリオ（S12）は `not_run`．それ以外は注入せず，実装の初期値（仕様§4）から始める |
| `wide` | 1オクテット・16ビットを超える値（`requires_wide_values: true` のシナリオ．S13）を受け付ける | そのシナリオは `not_run` |

能力のない項目を一部だけ実行して成功と数えることはしない．比較できなかった範囲は `not_run` または `not_compared` として報告に残す（`testdata/golden/README.md` §2.1）．

### 3.3 判断シナリオ

| 方向 | 行 | 応答 |
|---|---|---|
| 実行器→ | `BEGIN decision <シナリオID>` | `OK` |
| 実行器→ | `INIT <mode> <mode_param> <confirmed_output> <pending.command_id> <pending.brightness> <last_lux> <next_command_id>`（`inject` がある場合だけ，常に送る） | `OK` |
| 実行器→ | `EVENT <seq> <type> <引数>`（引数は `brightness`・`lux`・`command_id` のどれか，ない場合は `-`） | 下記 |
| 実行器→ | `END` | 応答なし．アダプタは終了コード0で終わる |

`EVENT` への応答は次のどちらか．

```
RESULT <seq> <decision> <reason> <command.kind> <command.command_id> <command.brightness> [<状態7項目>]
ERROR <seq> <説明>
```

- 状態7項目は `INIT` と同じ順で，`state` がある場合は必ず付け，ない場合は付けない．
- `command.command_id`・`command.brightness` は，該当しない指令（`NO_CHANGE`，`OFF` の輝度）では `-`．`pending` がない場合は2項目とも `-`．
- `ERROR` は，アダプタがその入力を実装へ渡せなかった場合（例: 型に収まらない値）に使う．そのステップは差分（項目名 `adapter_error`）として `failed` に数える．

### 3.4 期限監視シナリオ

| 方向 | 行 | 応答 |
|---|---|---|
| 実行器→ | `BEGIN deadline <シナリオID> <start_t_ms> <input_deadline_ms> <ack_deadline_ms>` | `OK` |
| 実行器→ | `NOTIFY <seq> <t_ms> <event> <event_kind> <decision> <issued_command_id> <event_command_id>` | `OK <seq>` |
| 実行器→ | `TICK <seq> <t_ms>` | `GENERATED <seq> <件数> (<type> <command_id>)...` |
| 実行器→ | `END` | 応答なし |

`GENERATED` の `command_id` は，INPUT_TIMEOUTのように指令IDを持たない場合 `-` とする．生成されたイベントの列は，順序を含めて `expect_generated` と比較する．

### 3.5 異常の扱い

| 状況 | シナリオの結果 |
|---|---|
| アダプタを起動できない，挨拶がない・形式が違う・版が `1` でない，未知の能力 | `error` |
| 応答が制限時間内に来ない，標準出力が閉じた（異常終了を含む） | `error`（それまでのステップの結果は残す） |
| 応答の種類・`seq`・項目数が規約と違う | `error`（以降のステップは実行しない） |
| `END` の後に終了コード0で終わらない | `error` |
| 全ステップの全項目が一致した | `passed` |
| 1項目でも異なる，または `ERROR` 応答がある | `failed`．差分があっても後続のステップは実行し，全差分を記録する |

### 3.6 公平性のための取り決め（Issueのリスク「アダプタが実装ごとに異なり比較の公平性を損なう」）

- 全ての実装に同じ規約・同じ入力・同じ比較規則を使う．実装ごとに比較項目や許容差を変えない．
- アダプタは入力の受け渡しと出力の書き出しだけを行い，判断をしない．値の切り詰め・丸め・範囲外値の補正をしない（例: 256を0へ切り詰めない．`testdata/golden/README.md` S13）．受け渡せない値は `ERROR` を返す．
- 能力の違い（`state`・`inject`・`wide` の有無）は，報告の `adapter.capabilities`・`not_run`・`not_compared` に残る．比較の際は能力の差を結果と併せて示す．
- アダプタの差がないことの確認（アダプタのコードのレビュー）は，ベースライン間の同等性レビュー（E05-05）で行う．本Issueでは確認していない．

## 4. 比較の規則

- 判断シナリオの比較項目は12項目である: `decision`，`reason`，`command.kind`，`command.command_id`，`command.brightness`，`state.mode`，`state.mode_param`，`state.confirmed_output`，`state.pending.command_id`，`state.pending.brightness`，`state.last_lux`，`state.next_command_id`．
- 期限監視シナリオは `TICK` ごとに生成イベントの列（項目名 `generated`）を比較する．`NOTIFY` は入力であり，`OK <seq>` の応答だけを確かめる．
- `why`，`expect.row`，`title`，`note`，`requirements` は比較しない（`testdata/golden/README.md` §2）．
- 値は `null`・整数・文字列の3種で比較する．整数として書かれたフィールドは整数として扱うため，`50` と `050` は別の値（後者は文字列）になる．
- 実行器はオラクルを書き換えず，期待値を導出しない．ゴールデンファイルは形式の主版（`format_version` の先頭）が `1` であること，`seq` が1からの連番であること，値が規約で運べること（空白を含まない等）を検査し，満たさない場合は終了コード2で止まる．

## 5. 結果のJSON形式（`katadrive.harness.result` 1.0.0）

`--out` で書く．1回の実行につき1ファイル，全シナリオを含む．

| キー | 内容 |
|---|---|
| `format`，`format_version` | `katadrive.harness.result`，`1.0.0` |
| `harness` | 実行器の名前・版と規約の版（`KDH/1`） |
| `source_commit` | `--source-commit` の値（ない場合は `null`） |
| `adapter` | 起動コマンド（`argv`），挨拶で得たアダプタ名と能力 |
| `timeout_ms` | 応答の制限時間 |
| `inputs` | 入力ファイルのパスとSHA-256 |
| `overall` | 全体の結果．全シナリオが `passed` の場合だけ `passed`．それ以外は `failed` > `error` > `not_run` の順で優先 |
| `summary` | シナリオ数，結果ごとのシナリオ数，ステップ数（全体・実行・不一致） |
| `scenarios[]` | シナリオごとの結果（下表） |

| `scenarios[]` のキー | 内容 |
|---|---|
| `scenario_id`，`title`，`file`，`sha256`，`kind` | シナリオの識別（`kind` は `decision` または `deadline`） |
| `status` | `passed`・`failed`・`not_run`・`error` |
| `reason` | `not_run`・`error` の理由 |
| `steps_total`，`steps_run`，`steps_failed` | ステップ数 |
| `not_compared` | 比較しなかった項目 |
| `adapter_exit`，`adapter_stderr` | アダプタの終了状態と標準エラー出力の末尾 |
| `steps[]` | `seq`，送った要求行 `request`，`status`，差分 `diffs[]`（`field`・`expected`・`actual`） |

差分は「シナリオ・ステップ（`seq` と要求行）・項目・期待値・実測値」の組で記録する．テキスト報告も同じ組を1行ずつ出す．

```
FAIL    TOY-02 (decision kind, 3/3 steps run, 3 failed) tools/harness/tests/fixtures/toy/toy02-id-wrap.jsonl
        TOY-02 step 1 [EVENT 1 REQ_MANUAL 10] state.next_command_id: expected 1 actual 0
```

報告には日時を含めない（同じ入力と実装から同じ報告が得られるようにするため）．実行日時・環境・ツールの版は証跡の `record.md` に書く（`evidence/README.md`）．

## 6. ダミーアダプタとトイ挙動

実行器自体を試すため，CとRustで同じ挙動のダミーアダプタを用意した．照明の仕様は実装していない（照明のベースラインはE05-02〜E05-04の範囲である）．挙動（トイ挙動）は次のとおりで，期待値は `tools/harness/tests/fixtures/toy/` に手で書いた．

| イベント | 判断・理由 | 指令 | 状態の変化 |
|---|---|---|---|
| `REQ_MANUAL b` | ACCEPTED・OK | `SET <次の指令ID> b` | `mode=MANUAL`，`mode_param=b`，保留＝（ID，b），次の指令IDは65535の次を1とする |
| `ACK_OK id`（保留中のIDと一致） | ACCEPTED・ACK_CONFIRMED | NO_CHANGE | 確認済み出力＝保留の輝度，保留なし |
| `ACK_OK id`（一致しない） | IGNORED・STALE_OR_DUPLICATE_ACK | NO_CHANGE | なし |
| `SAMPLE l` | ACCEPTED・OK | NO_CHANGE | `last_lux=l` |
| その他 | IGNORED・TOY_UNHANDLED | NO_CHANGE | なし |
| 期限監視の `TICK t` | — | — | `t ≥ start + input_deadline` となった最初の1回だけ INPUT_TIMEOUT を生成する |

意図的な誤り（`--bug`）と，それを検出するフィクスチャ:

| `--bug` | 誤り | 検出される箇所（最初の差分） |
|---|---|---|
| `wrap` | 指令IDが65535の次に0になる | TOY-02 ステップ1 `state.next_command_id` 期待 1・実測 0 |
| `ack` | 一致しない応答でも確認済みにする | TOY-01 ステップ3 `decision` 期待 IGNORED・実測 ACCEPTED |
| `tick` | 期限を1 ms早く判定する | TOY-M1 ステップ1 `generated` 期待 `[]`・実測 `[INPUT_TIMEOUT]` |
| `crash` | 2つ目のイベントで異常終了する | TOY-01〜03 が `error`（`adapter_exit` は終了コード3） |

`--caps <能力,...>` で挨拶の能力を変えられる（`not_run`・`not_compared` の確認用）．

照明のオラクル（`testdata/golden/`）に対してダミーを実行すると，16シナリオ中15が `failed`，S12だけが `passed` になる（2026-12-07のローカル実行）．S12の4ステップ（手動点灯と一致する成功応答を2回，間に指令IDの巡回）は，トイ挙動の範囲だけで期待値が決まり，偶然一致したためである．ダミーが照明の仕様を満たすことを意味しない．

## 7. 新しい実装をつなぐ手順

1. 実装の判断関数（または期限監視）を呼ぶアダプタ実行ファイルを，その実装のディレクトリ（例: `benchmarks/c/`）に作る．§3の規約に従い，挨拶で能力を正しく宣言する．
2. `kd-harness run --golden testdata/golden --out <報告> --source-commit <SHA> -- <アダプタ>` を実行する．
3. 報告のJSONを証跡ディレクトリ（`evidence/`）に保存し，`not_run`・`not_compared` の範囲を記録する．不一致があれば，仕様・オラクル・実装・アダプタのどれが誤りかを判定して記録する（`testdata/golden/README.md` §4）．実装の出力に合わせて期待値を変えない．

## 8. CIへの組み込み

| 検査名 | コマンド | ワークフロー |
|---|---|---|
| `test` | `cargo test --workspace --locked`（実行器の単体テストとRustダミーによる結合テストを含む） | `.github/workflows/ci-test.yml` |
| `c-harness` | `make -C tools/harness/c CC=$CC test`（Cダミーを警告フラグ `-Werror` 付きでビルド） | `.github/workflows/ci-c-harness.yml` |
| `harness` | `CC=$CC tools/harness/selftest.sh` | `.github/workflows/ci-harness.yml` |

`tools/harness/selftest.sh` は，CとRustのダミーに対して同じ `kd-harness run` を，正しい挙動・4種類の誤り・照明の全ゴールデンの順に実行し，終了コードを確かめる．続いて `check_selftest.py` が，誤りごとの最初の差分（シナリオ・ステップ・項目・期待値・実測値），照明の全シナリオがJSONに並ぶこと，CとRustの報告がシナリオごとに一致すること（アダプタ名と標準エラー出力を除く）を確かめる．前提の道具は `cargo`，`make`，Cコンパイラ，`python3` で，見つからない場合は `scripts/ci/check.sh` が `not_run` と報告する．

GitHub Actions上のCIは2026-12-07時点で未実行である（このアカウントのジョブにランナーが割り当てられない）．同じコマンドのローカル実行の記録は §9 の証跡にある．

## 9. 検証の記録

2026-12-07のローカル実行（macOS，arm64）．詳細は [`evidence/test/2026-12-07-e05-01-harness-selftest/record.md`](../../evidence/test/2026-12-07-e05-01-harness-selftest/record.md) にある．

## 10. 既知の制限と未確認事項

- 未確認: GitHub Actions上での `ci-harness.yml` の実行（ランナー未割当）．Ubuntu 24.04の `gcc` によるCダミーのビルド．Windowsでの動作（実行器は標準ライブラリだけを使うが，試していない）．
- 実行器とダミーとフィクスチャは同じ作成者（同じエージェントのセッション）が書いた．実行器の比較が誤っている場合に，ダミーとフィクスチャが同じ誤りを持ち検出できない可能性は残る．Issueの検証計画にある別担当のレビューは未実施である（PRに記録する）．
- 言語間境界の符号化（E16-01）が未確定のため，C ABIでどの値を受け渡せるかは未確定である．`wide` の能力はシナリオ単位であり，イベント単位で比較対象から除く仕組み（`testdata/golden/README.md` §7.3）は持たない．C ABIのアダプタ（E16-04）は，表現できない値に `ERROR` を返すか，`wide` を宣言しないことで扱う．必要になれば規約の版を上げて追加する．
- 期限監視は，オラクルが与える時刻と通知を順に渡す形だけを扱う．期限監視と判断関数を組み合わせた時刻付きの統合シナリオ，仮想時計，障害注入はE15の範囲である．
- シナリオごとにアダプタを起動するため，起動の遅い実装では実行時間が延びる．性能の測定には使わない（E06-06，E17）．
- 推測: 1行1要求の規約は，状態を持つ実装（アダプタ内で状態を保持する）にも純粋関数の実装（アダプタが状態を受け渡す）にも使える．後者の実例はまだない．
