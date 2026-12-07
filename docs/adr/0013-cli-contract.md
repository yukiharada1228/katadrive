# ADR-0013: CLI契約（コマンド体系・設定・終了コード・JSONスキーマ・ログ分離）

## ステータス

提案

- 日付: 2026-12-07
- Issue: E14-01（#96）
- 要求ID: CLI-01，CLI-02（関連: EVD-01，IMP-02，GEN-01，OPS-01）

## 文脈

- 事実: 仕様書v0.2§19.1は，コマンドの候補（P0: `check`・`graph`・`impact`・`generate --check`・`test`，P1: `verify`・`simulate`・`export --target c-abi`・`bench`，P2: `init`・`export --target autosar`），版付きの共通設定（`katadrive.toml` 等の候補．対象クレート・構成・要求ファイル・出力先・ツール版を明示），終了コードの案（0=成功，1=検査失敗，2=入力・構成エラー，3=依存ツール不足「等」）をADRで確定すること，JSON出力のスキーマの版管理とログの分離，`--check` は書き込まないこと，ネットワークと商用ツールを暗黙に使わないこと，未対応機能を明示的に失敗させること，既存Cargoコマンドの利用を妨げないことを求める．§4は `CLI-01`（MUST）と `CLI-02`（SHOULD）を定める．
- 事実: [ADR-0007](0007-engineering-toolchain-architecture.md)（E04-06）は，`cli` を4機能（`graph`・`impact`・`generate`・`trace`）と既存ツールを起動する合成役とし，`cli` が所有するのは `katadrive.toml` の項目と版，CLIの出力の外形（envelope），終了コードであり，4機能の結果の中身は解釈しないと定めた（決定1）．`katadrive.toml` は `cli` だけが読み，構成は `cli` が解決して `graph` に渡す（決定2(e)，TC-05）．JSON形式は先頭に `schema`・`schema_version` を持ち，読み手は知らない版を入力エラーとして拒否する（決定5）．同ADRはE14-01に「終了コードの入力エラーに版の不一致を含める」ことを申し送った．データフロー文書§7は `katadrive-toml` と `cli-envelope` の定義の置き場所を `docs/cli/contract.md` としている．
- 事実: [ADR-0005](0005-workspace-and-abstraction-gate.md)（E04-02）は，CLIのパッケージを `tools/cli/`（`kd-cli`，`host-tool` 層）とし，実行ファイル名をCLI契約（本Issue）で決めて `[[bin]] name` で与えるとした．crate名に公開名 `katadrive-*` を使うことは保留（E27-03）とした．
- 事実: [ADR-0006](0006-toolchain-and-target.md)（E04-03）は `rust-toolchain.toml` でRust 1.97.1を固定した．
- 事実（出典）: Cargoは `cargo <command>` を `PATH` 上の実行ファイル `cargo-<command>` の起動に置き換え，第1引数にサブコマンド名を渡す．外部サブコマンドは環境変数 `CARGO` でCargoを呼び戻せる．Cargoをライブラリとして組み込むことは不安定であり，CLIの利用と `cargo metadata --format-version 1` の利用が推奨されている（The Cargo Book「External tools」 https://doc.rust-lang.org/cargo/reference/external-tools.html ，確認日: 2026-12-07．取得したページの要約を読んだ．原文全体の精読はしていない）．
- 事実（出典）: clapの `Error::exit` は，stderrに出力する種類のエラー（使い方の誤り）で終了コード2を，stdoutに出力するもの（ヘルプ・版）で0を返す（docs.rs clap `Error` https://docs.rs/clap/latest/clap/error/struct.Error.html ，確認日: 2026-12-07．最新版の文書であり，採用する版での確認は実装時に行う）．
- 事実（出典）: Rustのプログラムはmainスレッドのpanicで終了コード101を返す（`std::panic!` の文書 https://doc.rust-lang.org/std/macro.panic.html ，確認日: 2026-12-07．検索結果の要約による．原文は開いていない）．
- 事実（本ADRで確認．§確認の記録 C-1，C-3）: Cargo 1.97.1・1.98.0は `--offline`・`--locked` を組み込みのサブコマンドの前に受け付ける．テストの失敗，コンパイルの失敗，`--locked` でlockfileを作れない場合のいずれでも終了コード101を返し，終了コードだけでは区別できない．
- 事実（本ADRで確認．C-3）: 外部サブコマンド（`cargo-<名前>`）には，サブコマンド名の前の `--offline`・`--locked` が引数としても環境変数としても渡らない．環境変数 `CARGO_NET_OFFLINE=true` は外部サブコマンドに引き継がれ，組み込みのサブコマンドはそれでオフラインになる．`cargo --offline --locked +<toolchain> …` は `no such command: +<toolchain>`（101）になり，`cargo +<toolchain> --offline --locked …` は受け付けられる．Cargo 1.97.1のツールチェーンでは `cargo clippy`・`cargo fmt` も外部サブコマンド（`cargo-clippy`・`cargo-fmt`）である．
- 推測: CLIの終了コードと出力形式はCIや他のツールのスクリプトから読まれるため，後から変えると利用者のスクリプトを壊す（Issueの背景）．したがって，終了コードと機械可読出力は少数の値に固定し，変更を版で管理するのがよい．
- 事実: [ADR-0012](0012-requirements-registry.md)（E23-01．ステータス: 提案）は，要求レジストリの正本を `requirements/<文書ID>.yaml` に置くYAML形式 `requirements-v0` とし，文書の先頭に `schema: katadrive.requirements` と `schema_version` を持たせた（決定1）．StrictDocは正本ではなく，レポート・ReqIFの経路として再利用する（E23-05）．照明例題のレジストリは `requirements/lighting.yaml` にある．
- 事実: [ADR-0011](0011-graph-extraction.md)（E11-02．ステータス: 提案）は，v0の抽出器を手書きメタデータ，`cargo metadata --format-version 1 --no-deps`，`syn` による構文解析の組み合わせとした（決定1）．いずれもビルドを伴わない．
- 事実: E23-03の [`docs/architecture/evidence.md`](../architecture/evidence.md) と [`docs/schemas/evidence-v0.schema.json`](../schemas/evidence-v0.schema.json) は，証跡レコードの必須項目に `started_at`・`finished_at`・`environment`・`site` を含め，全オブジェクトを `additionalProperties: false` とした．ツールが書く証跡のファイル名を `<run_id>.evidence.json` とし，置き場所（例: `target/katadrive/evidence/`）とCIのアーティファクトの保存期間をE14-01に委ねた（同書§7）．`network_allowed` やビルドに影響する環境変数の欄はない．
- 事実: E04-05でルートの `.gitignore` に `/target/` が入った（`git check-ignore -v target/katadrive/evidence/x.evidence.json` が `.gitignore:4:/target/` を返す．C-5）．
- 未確認: 引数解析・TOML・JSONのcrateの選定（E14-02），base/headの取り出し方式（E14-03），`graph-v0`・`impact-v0` の項目（E11-01，E12-03），生成物の来歴ヘッダ（E13-01）は未決である．本ADRはそれらを前提にせず，外形と規則だけを決める．

## 決定

契約の詳細（コマンドごとの入力・出力・書き込み・終了コード，設定の全項目の型・既定値・必須/任意，envelopeのJSON Schema，診断コード）は [`docs/cli/contract.md`](../cli/contract.md)（以下「契約書」．契約版 `0.1.0`）に置く．本ADRは判断と却下した選択肢を記録する．

### 1. 実装方式: 単独のバイナリ `katadrive`

- `tools/cli/`（`kd-cli`）の `[[bin]] name = "katadrive"` とし，`katadrive <コマンド>` で呼ぶ．Cargoのサブコマンド形（`cargo-katadrive`）は初版では提供しない．
- 追加する場合は同じ契約の別名とし，Cargoが渡す第1引数（`katadrive`）を読み捨てる以外の違いを持たせない．追加の判断は利用者の要望が記録された時点で行い，契約の `MINOR` を上げる．
- 理由: (a) 仕様書§19.1のコマンド名が `katadrive <cmd>` である．(b) KataDriveの対象はCargoのワークスペースだが，コマンドはCargoのビルドの一部ではなく，Cargoのコマンド名の空間に入れる必要がない．(c) `cargo-*` で配布すると，`cargo check` と `cargo katadrive check` の取り違え，`cargo help` との連携の要件（外部サブコマンドは `--help` の扱いを合わせる必要がある）が増える．(d) 撤去（E19-05）は実行ファイルと `katadrive.toml` を消すだけで済む．

### 2. コマンド体系と優先度

仕様書§19.1の11の形をそのまま採り，P0（`CLI-01`）・P1・P2（`CLI-02`）と実装Issueを契約書§3に固定する．`check`・`generate --check`・`export --check` を検査系コマンドとし，書き込みをしない．実装前のコマンドは終了コード4で失敗する．コマンドごとの入力・出力・書き込み・終了コードは契約書§3.1〜§3.11．

### 3. 設定ファイル `katadrive.toml`

- 版は先頭の `config_version`（`MAJOR.MINOR.PATCH`．初版 `0.1.0`）で持ち，ADR-0007 決定5の規則（版0では `0.y` を互換性のない変更とし，読み手は知らない版を拒否）を適用する．
- 節は `workspace`（対象クレート），`[[configurations]]`（構成），`requirements`（要求ファイル），`graph`，`output`（出力先），`generate`，`test`，`verify`，`simulate`，`export`，`bench`，`tools`（ツール版）．全項目の型・既定値・必須/任意は契約書§4.2．
- 未知のキーは入力エラー（終了コード2）．環境変数や `Cargo.toml` の `[package.metadata]` から設定を足さない．設定ファイルの探索はカレントディレクトリから親へ，Gitの作業ツリーのルートで止める．
- 要求ファイルは `requirements.files` で場所だけを指定し，形式を選ぶキー（初版の案の `requirements.format`）は設けない．ADR-0012の `requirements-v0` は文書自身が `schema`・`schema_version` を持ち，読み手はそれで判別し，知らない形式・版を入力エラーにできる．設定と文書の2か所に形式を書くと食い違いうる．別の形式を足す場合も `schema` の値で判別する．

### 4. 終了コード

仕様書の案（0〜3）を確定し，2つを足す．

| コード | 意味 |
|---|---|
| 0 | 成功（要求された全項目を実行し，全項目が成功） |
| 1 | 検査失敗（最後まで実行し，検出事項あり．テスト・コンパイルの失敗を含む） |
| 2 | 入力・設定・使い方の誤り（スキーマ版・抽出器版の不一致，存在しないリビジョンを含む．ADR-0007の申し送り） |
| 3 | 依存ツール（・機材）の不足，宣言した版との不一致 |
| 4 | 未対応（契約にあるが未実装，またはゲート未通過） |
| 5 | 未完了（タイムアウト，シグナル，書き込みの失敗，`not_run` を含む） |
| 101 | 予約（KataDrive自身のpanic．Rustの既定値．意図して返さない．`panic = "unwind"` でビルドすることが前提．C-4） |

- 複数の事象では **2 → 3 → 4 → 5 → 1 → 0** の順で先のものを返す．
- 4を足した理由: 仕様書§19.1は「未対応機能は明示的に失敗」を求める．未対応を2に含めると，綴りの誤り（利用者が直す）と未実装（版を上げるまで直らない）をスクリプトが区別できない．
- 5を足した理由: 証跡の規約（`evidence/README.md` §1）は `timeout`・`error` を `failed` とも `passed` とも書かないと定める．1に含めると「検査を実行して失敗した」と「検査を完了できなかった」をCIが区別できず，2に含めると入力の誤りと実行環境の問題が混ざる．E14-04の受入条件「タイムアウト・未完了がpassedとして記録されない」にも対応する．
- 2を使い方の誤りに当てるのは，引数解析の候補であるclapが使い方の誤りで2を返す動作と一致し，実装で写像を足さずに済むためである．
- Cargoの子プロセスは原因によらず101を返すため（C-1），`test` 等は事前に `cargo metadata --locked --offline` を実行してlockfile等の問題を2として切り分け，その後の子プロセスの0以外を1とする（契約書§5.3）．外部サブコマンドには `--locked` が届かないため（C-3），実行の前後で `Cargo.lock` が変わったら5とする．
- 101の予約は `panic = "unwind"`（Rustの既定）を前提とする．`panic = "abort"` ではpanicがSIGABRTによる中止になり，シェルからは134等に見える（C-4）．`kd-cli` の実行ファイルを作るプロファイルでは `abort` を指定しない（契約書§5.1）．

### 5. 機械可読出力とログの分離

- `--format json` のとき，stdoutには1つのJSON文書だけを書く．既定はenvelope（`schema = "katadrive.cli-envelope"`，`schema_version = "0.1.0"`）で，`status`・`exit_code`・設定のハッシュ・コミット・使ったツールの版・`result`（IR族の文書はそのまま）・書いた成果物・証跡の場所・診断を持つ．JSON Schemaは契約書§6.3．
- `--emit result` では結果の文書（例: `graph-v0`）だけをstdoutに書く．E14-02の受入条件（`katadrive graph` の出力がE11-04の直接実行とバイト一致）をenvelopeの外形と独立に確かめられるようにする．
- ログ・進捗・人向けの診断・子プロセスの出力はすべてstderr（または `[output].dir/logs/`）へ書く．`--log-format json` のログはADR-0007 決定5(1)に従い先頭のヘッダ行に `schema = "katadrive.cli-log"`・`schema_version` を持つ．版が守るのはヘッダとレコードのキーと型だけで，文言と `fields` の中身は互換性の対象外とする．`--version --format json` の出力も `schema = "katadrive.cli-version"`・`schema_version` を持つ（契約書§6.6）．
- envelopeは時刻・実行時間・絶対パス・ホスト名を `result` を含むどの項目にも入れず，同じ入力・版・構成と同じ検査・子プロセスの結果で，`evidence` の値を除いて同じバイト列にする（契約書O-4）．時刻と実行時間は証跡（`evidence-v0`）にだけ記録する．
- 証跡（`evidence-v0`）は時刻・環境を必須項目に持つため，`result` に入れない．`test`・`verify`・`bench` の `result` は時刻を含まない要約 `katadrive.cli-run-result`（契約書§6.7）とし，証跡はファイルに書いてenvelopeの `evidence` でパスを指す．`evidence` の値は日付を含む実行IDを名前に持つため，バイト一致の対象から外す．書いた成果物の一覧（`outputs`）にも証跡とログを含めない．
- 証跡の置き場所と命名は，evidence.md §7の案をそのまま採る: `[output].evidence_dir`（既定 `target/katadrive/evidence`）または `--evidence-out <dir>` の下の `<run_id>.evidence.json`．`run_id` は `<日付>-<コマンド名>-<構成名>` とし，同名があれば `-r2` 等を付けて上書きしない．CIでの保存は，ワークフローが保存期間を明記することだけを本ADRで決め，日数と `site: ci` の書き方はE14-03に委ねる（契約書§6.7 EV-1〜EV-5）．
- envelopeは失敗時（終了コード1〜5）にも書く．101（panic）だけは保証しない．

### 6. 禁止事項

契約書§7に規則として置く．要点:

- 書き込み（W-1〜W-7）: 各コマンドは契約書§3に書いた場所だけに書く．検査系コマンドは何も書かない（証跡も利用者が `--evidence-out` で明示した場合だけ）．ソース・`Cargo.toml`・`Cargo.lock`・設定・Gitの状態を変えない．原子的に置き換える．手書きファイルを上書きしない．ワークスペースの外へ書かない．
- ネットワーク（N-1〜N-4）: KataDrive自身は接続しない．起動するCargoには環境変数 `CARGO_NET_OFFLINE=true` を設定し，`--offline --locked` をサブコマンド名の前（`+<toolchain>` があればその後ろ）に付ける．外部サブコマンド（`cargo nextest`，`cargo kani` 等）にはフラグが届かないため（C-3），オフラインは環境変数の引継ぎに頼り，`--locked` の代わりに事前確認と `Cargo.lock` の変更の検出を行う．外部サブコマンド自身の通信は止められないことを明記する（N-2a）．外すのは1回の実行ごとの `--allow-network` だけで，設定ファイル・環境変数では有効にできない．
- 外部ツール（T-1〜T-4）: `cargo`・`rustc`・`git` 以外は `[tools]` に宣言したものだけを起動する．`cargo <外部サブコマンド>` は `[tools.cargo-<名前>]` の宣言を要する（組み込みの一覧は契約書T-1a）．自動導入をしない．商用ツールは宣言と明示的なコマンドの両方がなければ起動しない．使ったツールの版を記録する．
- 未対応機能（U-1〜U-4）: 未実装は4，契約外は2で失敗する．`not_run` があれば0を返さない．`unknown` を無影響として扱わない．

### 7. 既存Cargoコマンドとの併用

契約書§8のCG-1〜CG-9を採る．要点: 別名の実行ファイルでCargoのコマンド名を上書きしない．Cargoの設定・lockfile・ツールチェーン指定を変えない．起動するCargoには `--offline --locked` と `CARGO_NET_OFFLINE=true` 以外を足さず，`CARGO_TARGET_DIR` を変えないためビルドキャッシュを共有する．KataDriveのファイルは `target/katadrive/` に置く．`CARGO` があればそれを使い，`+toolchain` を付けない（利用者が `argv` に書いたものは残す）．起動したコマンド行を記録・表示し，利用者が同じコマンドを直接実行して比べられるようにする．Cargoはライブラリとして組み込まず `cargo metadata` を使う．グラフ抽出（ADR-0011）・`workspace.members` の照合・`init` は `--no-deps` を付け，`test` 等の事前確認は依存の解決を確かめるため付けない（契約書CG-7）．

### 8. 契約の版管理

契約版（初版 `0.1.0`）を契約書に持ち，envelopeの `schema_version`・設定の `config_version` とは別に上げる．終了コードの意味の変更・必須項目の削除・既定値の変更は互換性のない変更（版0では `MINOR`）とし，終了コードの意味を変える場合は新しいADRを書く．追加（コマンド・任意キー・診断コード・任意項目，未実装の解消）は互換性のある変更とする．

### 9. 検討して却下・保留した選択肢

| 選択肢 | 判断 | 理由 |
|---|---|---|
| Cargoサブコマンド（`cargo-katadrive`）だけで提供する | 却下 | 決定1の理由(a)〜(c)．Cargoのコマンド名の空間に入ると `cargo check` との取り違えが起きやすい |
| 単独バイナリとCargoサブコマンドを初版から両方提供する | 保留 | 両方の配布・ヘルプ・テストの手間に見合う要望がまだない．別名として後から足せる（決定1） |
| `cargo xtask` 方式（利用者のリポジトリに作業用crateを置く） | 却下 | 利用者のワークスペースにcrateを足す必要があり，撤去が容易でなくなる（CG-2）．KataDriveは他のリポジトリに適用する道具である |
| 終了コードを仕様書の案の0〜3だけにする | 却下 | 未対応（4）と未完了（5）を区別できない（決定4の理由） |
| BSDの `sysexits.h` の値（64〜78）を使う | 却下 | 値の意味がKataDriveの区分（検査失敗・未対応・未完了）と対応しない．clapの2とも揃わない．小さい連番の方がスクリプトで扱いやすい（推測） |
| 子プロセスの終了コード（Cargoの101等）をそのまま返す | 却下 | ツールごとに値の意味が異なり，CIが一貫して扱えない（`CLI-01`「一貫した終了コード」） |
| 設定の未知のキーを警告にとどめる | 却下 | 綴りの誤りで設定が黙って無効になり，検査が実行されないまま成功しうる（仕様書§19.1「未対応機能は明示的に失敗」） |
| JSON出力をJSON Lines（イベントの列）にする | 却下 | 1回の実行の結果は1つの文書で表せ，スキーマ検証・バイト一致の比較が簡単である．進捗はstderrのログ（`--log-format json`）で得られる |
| 機械可読出力をファイルにだけ書き，stdoutを人向けにする | 却下 | 書き込みの場所が増え，検査系コマンドの「書き込みなし」と両立しない．パイプで扱えない |
| 設定ファイルでネットワークの利用を許可できるようにする | 却下 | リポジトリにコミットした設定でCIが黙ってネットワークを使う（仕様書§19.1の「暗黙」に当たる） |
| `test`・`verify`・`bench` の `result` に `evidence-v0` の文書をそのまま入れる（初版の案） | 却下 | `evidence-v0` は `started_at`・`finished_at`・`environment` を必須とするため，envelopeのバイト一致（契約書O-4）と両立しない（2回目の独立レビューの指摘） |
| `evidence-v0` から時刻・環境の項目を落とした写像を `result` に入れる | 却下 | 必須項目を欠く文書は `evidence-v0` として妥当でなく，別の形式を名乗る必要がある．それなら必要な項目だけを持つ別形式（`katadrive.cli-run-result`）を定義した方が，検証も意味も明確である |
| `result` をO-4（バイト一致）の対象外にする | 却下 | `--emit result` のバイト一致による比較（E14-02の受入条件）と，スクリプトが結果を比べる用途を損なう．例外は実行IDを含む `evidence` の1項目に限る |
| 要求文書の形式を設定の `requirements.format` で指定する（初版の案） | 却下 | ADR-0012の `requirements-v0` は文書自身が `schema`・`schema_version` を持つ．設定にも書くと二重になり食い違いうる |
| 検査系コマンドも既定で証跡を書く | 却下 | 仕様書§19.1「`--check` は書き込みをしない」．証跡が必要な場合は利用者が `--evidence-out` で明示する |
| 外部サブコマンドについても `--offline --locked` で足りるとみなす | 却下 | フラグは外部サブコマンドに届かず，黙って捨てられる（C-3）．保証できない範囲を契約書N-2aに明記した |
| 外部サブコマンドごとの引数（例: ツール独自の `--offline`）をKataDriveが足す | 却下 | ツールごとの引数の知識を `cli` が持つことになり，版の変化に追従する負担が大きい．CG-3（足すものを最小にする）とも合わない．必要なら利用者が `argv` に書く |
| `--log-format json` を版のない形式とする | 却下 | ADR-0007 決定5(1)はKataDriveが定めるJSON Linesにヘッダ行の `schema`・`schema_version` を求める．例外を作る理由がない |
| 設定を `Cargo.toml` の `[workspace.metadata.katadrive]` に置く | 却下 | `Cargo.toml` の変更が必要になり（CG-2），Cargoの版によるメタデータの扱いの差がKataDriveの設定に及ぶ．`[package.metadata.katadrive]` の層の宣言（ADR-0004）はCLIの設定ではない |

## 影響

- 良い影響: CIのスクリプトは0〜5の6値とenvelopeの `status` だけを扱えばよい．未対応・未完了を成功と取り違えない．stdoutが1つのJSON文書に限られるため，`jq` 等でそのまま読め，ログの変更がスクリプトを壊さない．Cargoの設定・lockfile・ビルドキャッシュを変えないため，KataDriveの導入・撤去が既存のCargoの作業に影響しない．
- 悪い影響・リスク: 契約が早期に固定され，実装で不都合が出る（版管理で対処．版0の間は `MINOR` で互換性のない変更を許す）．`--offline --locked` の既定は，lockfileを持たないリポジトリや依存を取得していない環境で `test` を入力エラーにする（利用者は `cargo fetch` を自分で実行するか `--allow-network` を付ける）．検査系コマンドが証跡を書かないため，CIで証跡が必要なら `--evidence-out` を明示する手間がある．終了コード5を足したことで，既存の一般的な0/1の扱いのスクリプトでは5も「失敗」として扱われ，区別は利用者がする必要がある．
- 後続Issueへの影響: E14-02（契約書§10の範囲の実装と，envelopeのスキーマ検証・ログ分離の統合テスト．envelopeのスキーマを `docs/schemas/` に切り出す場合は契約書§6.3と同じ内容にする），E14-03（`impact`・`generate`・`test`，Gitの状態を変えない取り出し，`target/katadrive` の無視の確認），E14-04（`verify`・`simulate`，Kani未導入で3），E16-05・E17-03・E21-03・E18-06（各コマンド．実装までは4），E14-03（証跡の写像（契約書§6.7）．`evidence-v0` 0.1に欄のない `network_allowed`・環境変数・`config_version` を足す版上げの提案．それまでは `notes` で代替．CIのアーティファクトの保存期間と `site: ci` の書き方），E13-01（手書きファイルと区別できる来歴ヘッダ），E19-05（導入・撤去工数の測定で決定1・CG-2を確かめる）．
- 見直しの条件: (a) E14-02〜E14-04の実装で，終了コードの区分（特に4と5）が利用者のスクリプトで使われない・区別できないと分かった場合，(b) `--offline --locked` の既定が導入の障害になると評価（E19-05，E21系）で分かった場合，(c) Cargoサブコマンド形の要望が記録された場合（決定1の保留の解消），(d) ADR-0007の責務分担が変わった場合，(e) グラフ抽出の実装（ADR-0011の方式．E11-04，E11-07）が `target/` 等への書き込みを要し，検査系コマンドの「書き込みなし」（契約書W-2）と両立しないと分かった場合．見直しは新しいADRで行い，本ADRを置換にする．

## 仮定

| 仮定 | 確認方法 | 担当Issue |
|---|---|---|
| 引数解析に使うcrate（候補: clap）で，使い方の誤りを終了コード2，`--help`・`--version` を0にでき，契約書§2の共通オプションを表せる | crate選定と実装 | E14-02 |
| `target/` はGitで無視される（`target/katadrive` に書いても作業ツリーに未追跡の変更が残らない）．本リポジトリでは成立を確認した（ルートの `.gitignore` の `/target/`，E04-05．C-5）．利用者のリポジトリでは成り立たない場合があり，契約書W-7の警告で知らせる | E14-03の作業ツリーの清浄性テスト | E14-03 |
| base/headの取り出しを，Gitの状態（HEAD・インデックス・作業ツリー・ref・stash）を変えずに行える（候補: `git archive` の展開，一時的な別作業ツリー） | 方式の比較と実装 | E14-03 |
| Cargoの子プロセスに `--offline --locked` を足しても，lockfileと取得済みの依存があれば直接実行と同じ結果になる | `cargo test` の直接実行と `katadrive test` の結果の比較 | E14-03 |
| 同じ `target/` を共有しても，`katadrive test` と `cargo test` の交互の実行で再ビルドが強制されない | 実装後に2回目のビルド時間・Cargoの `Fresh` 表示で確かめる | E14-03 |
| 生成物の来歴ヘッダで，手書きファイルと生成物を区別できる（W-5） | 来歴ヘッダの設計 | E13-01 |
| `result` に入るIR族の文書（`graph-v0`・`impact-v0`）は時刻・実行時間・絶対パスを含まない（契約書O-4の前提．ADR-0007は，実行時刻・結果でグラフ文書のバイト一致が崩れることを理由に，影響結果・証跡をグラフと別の文書にした（却下した選択肢の表）） | 各形式の項目の決定．含む場合は契約書O-4の対象の見直しを契約の版を上げて行う | E11-01，E12-03 |
| グラフ抽出（`check` が呼ぶ）を，`target/`・`[output].dir` に書かずに行える（中間生成物を作らない，またはOSの一時ディレクトリに置いて終了時に消す）．契約書W-2はこの仮定の上に立つ．状況: ADR-0011（E11-02）が採った方式（手書きメタデータ，`cargo metadata --no-deps`，`syn`）はビルドを伴わず，`cargo metadata --no-deps --offline --locked` が `target/` も `Cargo.lock` も作らないことを確かめた（C-5）．このため成り立つ見込みが高い（推測．ADR-0011は提案のステータスで，抽出器は未実装） | 抽出器の実装で，`check` の前後に作業ツリーと `target/` が変わらないことを確かめる．成り立たない場合は見直しの条件(e) | E11-04，E11-07 |
| 外部サブコマンド（`cargo-nextest`，Kani）がCargoを呼び戻すとき，KataDriveが設定した `CARGO_NET_OFFLINE` が引き継がれる（契約書N-2a(1)） | 各ツールを固定版で導入し，取得していない依存を持つプロジェクトで通信なしに失敗することを確かめる | E14-03（`cargo-nextest`），E14-04（Kani） |
| `kd-cli` の実行ファイルは `panic = "unwind"` でビルドされる（101の予約の前提） | ワークスペースのプロファイル設定の確認と，panicを起こす試験 | E14-02 |
| `evidence-v0` に欄のない値（`network_allowed`，ビルドに影響する環境変数，`config_version`）を `notes` の `key=value` 行で代替しても，証跡の利用（レビュー・E19系の比較）に足りる | 欄を足す版上げの提案と，その採否 | E14-03 |

## 確認の記録

### C-1: Cargoのフラグの位置と終了コード（2026-12-07）

目的: 契約書§7.2 N-2（`cargo --offline --locked <サブコマンド>`）と§5.3（子プロセスの終了コードの写像）の前提を確かめる．

環境: macOS（aarch64）．本リポジトリ内では `cargo 1.97.1 (c980f4866 2026-06-30)`（`rust-toolchain.toml` による）．作業領域の外の一時プロジェクト（`cargo new` で作成．依存なし）では `cargo 1.98.0 (797e8a9bc 2026-08-05)`，`rustc 1.98.0 (88d9e12ae 2026-08-18)`．外部のcrateは取得していない．

| 実行（一時プロジェクト内） | 終了コード | 結果 |
|---|---|---|
| `cargo --offline --locked metadata --format-version 1 --no-deps`（lockfileなし） | 0 | フラグをサブコマンドの前で受け付けた |
| `cargo --offline --locked metadata --format-version 1`（lockfileなし） | 101 | lockfileを作れないためエラー |
| `cargo --offline --locked generate-lockfile` | 101 | `cannot create the lock file … because --locked was passed` |
| `cargo --offline generate-lockfile` の後に `cargo --offline --locked metadata --format-version 1` | 0 | lockfileがあれば成功 |
| `cargo --offline --locked test`（`assert!(false)` のテスト） | 101 | テストの失敗 |
| `cargo --offline --locked test`（型の誤りでコンパイル失敗） | 101 | コンパイルの失敗 |

結論: フラグの位置はCargo 1.98.0で受け付けられた．本リポジトリの1.97.1では，`Cargo.toml` がまだないため `cargo --offline --locked metadata --format-version 1 --no-deps` は「`Cargo.toml` が見つからない」で101を返した（フラグ自体の拒否ではない）．テストの失敗・コンパイルの失敗・lockfileの問題は同じ101で区別できない．この結果から，事前確認（`cargo metadata --locked --offline`）でlockfileの問題を2として切り分ける規則（契約書§5.3）を置いた．

制限: この時点ではCargo 1.97.1でのフラグの位置を `Cargo.toml` のあるプロジェクトで確かめていなかったが，C-3で確かめた．Windowsでの動作は確かめていない．C-1は組み込みのサブコマンドだけを対象としており，外部サブコマンドはC-3で扱う．

### C-3: 外部サブコマンドと `+toolchain` でのフラグの扱い（2026-12-07．独立レビューの指摘M-1・m-1・m-2の再現）

目的: 契約書§7.2 N-2の `--offline --locked` が外部サブコマンドに届くか，環境変数 `CARGO_NET_OFFLINE` で代えられるか，`+<toolchain>` との位置関係を確かめる．

環境: macOS（aarch64），rustupで導入した `cargo 1.97.1 (c980f4866 2026-06-30)` と `cargo 1.98.0 (797e8a9bc 2026-08-05)`．作業領域の外に `cargo new --vcs none` で作った一時プロジェクトに，取得していない依存 `kd-nonexistent-crate-xyz = "0.1"` を足した．外部サブコマンドの代わりに，受け取った引数と `CARGO_NET_OFFLINE` を表示するだけのシェルスクリプト `cargo-foo` を `PATH` の先頭に置いた．スクリプトはリポジトリに含めず，SHA-256（`4d385ca2eb9e8697eb4d7a5b2ffeb5f92ff3cf4a2b1353fcf80eda554009ab09`）をPRコメントに記録した．通信は発生させていない．

| 実行（1.97.1・1.98.0とも同じ結果） | 終了コード | 結果 |
|---|---|---|
| (a) `cargo +<v> --offline --locked foo run` | 0 | `cargo-foo` が受け取った引数は `foo run` だけ．`CARGO_NET_OFFLINE` は未設定 |
| (b) `CARGO_NET_OFFLINE=true cargo +<v> --offline --locked foo run` | 0 | 引数は `foo run` だけ．`CARGO_NET_OFFLINE=true` は引き継がれた |
| (c) `CARGO_NET_OFFLINE=true cargo +<v> generate-lockfile`（取得していない依存） | 101 | 依存を解決できずに失敗し，`offline mode (via --offline)` の注記を出した（通信しなかった） |
| (d) `cargo --offline --locked +<v> metadata --format-version 1 --no-deps` | 101 | `error: no such command: +<v>` |
| (e) `cargo +<v> --offline --locked metadata --format-version 1 --no-deps` | 0 | 受け付けた（`Cargo.toml` のあるプロジェクト） |

加えて，1.97.1のツールチェーンの `bin/` に `cargo-clippy`・`cargo-fmt` があり，`cargo --list` に出る名前のうち `cargo-<名前>` の実行ファイルを持つものを除いた一覧を契約書T-1aに写した（同じ環境の `PATH` 上の `cargo-*` も除いた）．

結論: 外部サブコマンドにはフラグが届かず，黙って捨てられる（レビューの再現と一致）．`CARGO_NET_OFFLINE=true` は外部サブコマンドに引き継がれ，組み込みのサブコマンドはそれでオフラインになる．フラグは `+<toolchain>` の後ろに置く必要がある．これを受けて契約書N-2を改め，N-2a・T-1a・§5.3の `Cargo.lock` の変更の検出・CG-3の例外を置いた．

制限: 実在の外部サブコマンド（`cargo-nextest`，`cargo-kani`）が呼び戻すCargoに `CARGO_NET_OFFLINE` が効くかは確かめていない（ツール未導入．仮定としてE14-03・E14-04に送った）．`CARGO` がrustupを介さないCargoを指す場合の `+<toolchain>` の扱いは確かめていない．

### C-4: panicの方式と終了コード（2026-12-07．指摘m-8）

`fn main(){ panic!("x"); }` を `rustc 1.97.1` で `-C panic=unwind` と `-C panic=abort` でそれぞれビルドし，macOSのzshから実行した．`unwind` は終了コード101，`abort` は134（128+SIGABRT）だった．101の予約は `unwind` の前提でだけ成り立つ．

### C-2: 契約書の表の網羅（2026-12-07）

目的: 受入条件のうち機械的に確かめられるもの（全コマンドの入力・出力・終了コード，設定の全項目の型・既定値・必須/任意，禁止事項，Cargoとの併用の規則）と，envelopeのJSON Schemaの妥当性を確かめる．スクリプトはリポジトリに含めず，SHA-256をPR本文に記録した．

環境: macOS（aarch64），Python 3（標準の `tomllib`），`jsonschema` 4.26.0（Draft 2020-12）．入力: `docs/cli/contract.md`．

| 確認 | 結果 |
|---|---|
| §3.1〜§3.11の11コマンドの表に「入力」「出力」「書き込み」「終了コード」の行があり空でないか | 11コマンドすべてあり |
| §4.2の全37キーで「型」「既定値」「必須/任意」が空でなく，「必須/任意」が `必須`・`任意`・`条件付き必須` のいずれかで始まるか | 違反0件 |
| §4.3の例のTOMLが読め，例に出るキーがすべて§4.2の表にあるか | 違反0件 |
| §6.3のJSON SchemaがDraft 2020-12のスキーマとして妥当か．§6.4の2例が検証を通り，キーの順序がスキーマの `properties` の順か | 妥当．2例とも通過 |
| §5.1に終了コード0〜5が定義されているか．§7のW-1〜W-3，N-1〜N-3，T-1〜T-3，U-1〜U-2，§8のCG規則（5件以上）があるか | すべてあり（CGは9件） |
| 負例: 例のenvelopeの `exit_code` を0に変える（`status` は `check_failed`） | スキーマが拒否 |
| 負例N1: `output.dir` の既定値を空にした入力 | 違反1件，終了コード1 |
| 負例N2: `simulate` の「終了コード」の行を消した入力 | 違反1件，終了コード1 |
| 負例N3: 例のTOMLに未定義のキー `configurations[].rustflags` を足した入力 | 違反1件，終了コード1 |
| 負例N4: 規則N-1の行を消した入力 | 違反1件，終了コード1 |

負例は作業領域のコピーを変更して実行し，リポジトリの文書は変更していない．

レビュー後の再確認（2026-12-07）: 指摘の反映後に，別のスクリプト（SHA-256 `8ccb461c9e2005970d167f1a42bb0680ade2bc14914ccd0bb22cb2745198adcc`．リポジトリに含めない）で次を確かめ，違反0件・終了コード0だった: 表ごとの列数の一致，§6.3・§6.6の3つのJSON SchemaのDraft 2020-12としての妥当性，§6.4の2例と§2の `--version` の例の検証通過，`schema` を欠く版の文書と項目を欠くログのレコードの拒否，§4.2の37キー（当時．2回目のレビューで `requirements.format` を削除し36キー．C-6）の型・既定値・必須/任意，`workspace.members`・`requirements.files`・`requirements.format` が条件付き必須であること，§3.1〜§3.5の終了コードの行に4があること，§4.3のTOMLの読込み，規則ID（N-2a・T-1aを含む）の存在．負例として§3.3の終了コードの行から4を消した入力では違反1件・終了コード1だった．

制限: 表があることと形式を確かめたものであり，内容の妥当性（例えば終了コードの区分が利用者に役立つか）は独立レビューとE14-02〜E14-04の実装で確かめる．契約が実装で守られるかは確かめていない（実装は後続Issue）．

### C-5: `cargo metadata` の書き込みと `target/` の無視（2026-12-07．2回目の独立レビューの指摘への対応）

| コマンド（場所） | 終了コード | 書き込み |
|---|---|---|
| `cargo --offline --locked metadata --format-version 1 --no-deps`（`cargo new --lib` の一時プロジェクト，lockfileなし．`cargo 1.98.0`） | 0 | `Cargo.lock` も `target/` も作られなかった |
| `cargo --offline metadata --format-version 1 --no-deps`（同上） | 0 | 作られなかった |
| `cargo --offline metadata --format-version 1`（同上．`--locked` なし，`--no-deps` なし） | 0 | `Cargo.lock` が作られた（`--locked` を付ける理由．C-1のとおり `--locked` 付きでは101） |
| `cargo --offline --locked metadata --format-version 1 --no-deps`（本リポジトリ，`cargo 1.97.1`） | 0 | `git status --short` は空のまま，`target/` は作られなかった |
| `cargo --offline --locked metadata --format-version 1`（本リポジトリ，`cargo 1.97.1`） | 0 | 同上 |
| `git check-ignore -v target/katadrive/evidence/x.evidence.json`（本リポジトリ） | 0 | `.gitignore:4:/target/` が該当 |

結論: ADR-0011の `cargo metadata --no-deps` は書き込みを伴わず，検査系コマンドの「書き込みなし」（契約書W-2）と両立する．`--no-deps` なしでも `--locked` を付ければ `Cargo.lock` を書かない．`target/katadrive` は本リポジトリではGitに無視される．`syn` による解析はファイルを読むだけと見込むが，抽出器は未実装であり確かめていない（仮定の表）．

### C-6: 証跡と実行結果の要約の机上確認（2026-12-07．2回目の独立レビューの指摘への対応）

スクリプト（SHA-256 `491a545db1db9eb34cf83e70619d5a17e1911ec92c0d24dede086cb52cd40abf`．リポジトリに含めない．`jsonschema` 4.26.0）で次を確かめ，違反0件・終了コード0だった: 契約書の4つのJSON Schema（envelope，版の文書，ログ，`katadrive.cli-run-result`）がDraft 2020-12として妥当．envelopeの3例（§6.4の2例と§6.7の `test` の例）がスキーマを通り，キーの順序が `properties` の順で，`evidence` を除く部分に時刻の値・時刻の項目名がない．`test` の例の `result` が `katadrive.cli-run-result` のスキーマを通る．§3.5・§3.6・§3.10の出力が `evidence-v0` を `result` に置いていない．§4.2の36キーの型・既定値・必須/任意が空でなく，`requirements.format` がない．§4.3の例のTOMLのキーがすべて表にある．§6.7の写像に従って作った `test` の証跡（`notes` に `network_allowed=false` 等を書いたもの）が `docs/schemas/evidence-v0.schema.json` を通り，`python3 scripts/evidence/check_evidence.py` でも `ok`（終了コード0）．`network_allowed` を最上位のキーにした証跡はスキーマが拒否した（欄の追加に版上げが要ることの確認）．

負例: §3.5の出力を `evidence-v0` に戻した入力では違反1件・終了コード1，§4.3の例に `format = "strictdoc"` を戻した入力では違反2件・終了コード1だった．

## 参考

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §4，§17，§18，§19，§20
- [`docs/cli/contract.md`](../cli/contract.md)（本ADRの契約書）
- [ADR-0007](0007-engineering-toolchain-architecture.md)，[`toolchain-dataflow.md`](../architecture/toolchain-dataflow.md) §3，§4，§7
- [ADR-0005](0005-workspace-and-abstraction-gate.md) §2，§6，[ADR-0006](0006-toolchain-and-target.md)，[ADR-0004](0004-architecture-and-dependency-rules.md)
- [`evidence/README.md`](../../evidence/README.md) §1
- [ADR-0011](0011-graph-extraction.md) 決定1，[ADR-0012](0012-requirements-registry.md) 決定1，[`docs/architecture/evidence.md`](../architecture/evidence.md) §3，§4，§7，§8，[`docs/schemas/evidence-v0.schema.json`](../schemas/evidence-v0.schema.json)
- The Cargo Book「External tools」 — https://doc.rust-lang.org/cargo/reference/external-tools.html （確認日: 2026-12-07）
- clap `Error` — https://docs.rs/clap/latest/clap/error/struct.Error.html （確認日: 2026-12-07）
- Rust `std::panic!` — https://doc.rust-lang.org/std/macro.panic.html （確認日: 2026-12-07．検索結果の要約による）
- JSON Schema Draft 2020-12 — https://json-schema.org/draft/2020-12/schema （契約書§6.3の `$schema`．本ADRの作成時に仕様本文は開いていない．検証は `jsonschema` 4.26.0の実装による）
