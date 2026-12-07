# CLI契約（katadrive）

状態: 初版（2026-12-07）．契約版 `0.1.0`．Issue E14-01（#96）の成果物．要求ID: `CLI-01`，`CLI-02`（関連: `EVD-01`，`IMP-02`，`GEN-01`，`OPS-01`）．判断と却下した選択肢は [ADR-0013](../adr/0013-cli-contract.md) を正とし，本書は契約の詳細（コマンド・設定・終了コード・出力の外形・禁止事項）を置く．

本書は設計であり，CLIはまだ実装していない（実装はE14-02〜E14-04，E16-05，E17-03，E21-03）．本書の「必須」「しない」は実装が守る契約であり，実装後の検査は各実装Issueの統合テストで行う．

## 0. 範囲と前提

- 対象: 実行ファイル `katadrive` のコマンド体系，設定ファイル `katadrive.toml`，終了コード，stdoutの機械可読出力（envelope）とstderrのログの分離，書き込み・ネットワーク・外部ツールの規則，既存Cargoコマンドとの併用．
- 対象外: 4機能（`graph`・`impact`・`generate`・`trace`）の結果の中身．結果は IR族の文書（`graph-v0`・`impact-v0`）であり，項目は各担当Issue（E11-01，E12-03）が決める（ADR-0007 決定1）．CLIは中身を解釈せずenvelopeに包む．証跡レコード（`evidence-v0`．形式はE23-03の [`docs/architecture/evidence.md`](../architecture/evidence.md) と [`docs/schemas/evidence-v0.schema.json`](../schemas/evidence-v0.schema.json)）は時刻・実行環境を必須項目に持つため `result` に入れず，ファイルに書いてenvelopeの `evidence` から指す（§6.1 O-4，§6.7）．
- 前提（ADR-0007，ADR-0005）: CLIはhost-toolの合成役（`tools/cli/`，パッケージ `kd-cli`）であり，`katadrive.toml` を読む唯一の機能である（ADR-0007 TC-05）．構成は `cli` が解決して `graph` に引数で渡す（同 決定2(e)）．
- 用語: 「ワークスペースのルート」は `[workspace].root` を解決したディレクトリ．「出力ディレクトリ」は `[output].dir`．「検査系コマンド」は `check`，`generate --check`，`export --check` を指す．

## 1. 実行ファイルと呼び出し方

| 項目 | 契約 |
|---|---|
| 実行ファイル名 | `katadrive`（パッケージ `kd-cli` の `[[bin]] name = "katadrive"`．ADR-0005 §2の委任による） |
| 形式 | 単独のバイナリ．`katadrive <コマンド> [オプション]` |
| Cargoサブコマンド形 | 初版では提供しない．`cargo-katadrive` を追加する場合は同じ契約の別名とし，Cargoが渡す第1引数 `katadrive` を読み捨てる以外の違いを持たない（ADR-0013 決定1） |
| 標準入力 | 読まない（`init` の確認も対話しない） |
| 作業ディレクトリ | 結果に影響しない．パスは設定ファイルの場所を基準に解決する（§4.1） |
| 出力のパス表記 | ワークスペースのルートからの相対パス，区切りは `/`．絶対パス・ユーザー名・ホスト名をstdoutに出さない |

## 2. 共通オプション

全コマンドで同じ意味を持つ．コマンド固有のオプションは§3の各表にある．

| オプション | 型 | 既定値 | 意味 |
|---|---|---|---|
| `--config <path>` | パス | 探索（§4.1） | 設定ファイルの場所 |
| `--configuration <name>` | 文字列 | `[workspace].default_configuration` | 使う構成（`[[configurations]].name`）．`impact`・`graph` 等で1つだけ選ぶ |
| `--format <human\|json>` | 列挙 | `human` | stdoutの形式．`json` はenvelope（§6）を1つだけ書く |
| `--emit <envelope\|result>` | 列挙 | `envelope` | `--format json` のときのみ有効．`result` はenvelopeを外し，結果の文書（IR族）だけをstdoutに書く（バイト一致の比較用．§6.4） |
| `--log-level <error\|warn\|info\|debug\|trace>` | 列挙 | `info` | stderrのログの詳しさ |
| `--log-format <text\|json>` | 列挙 | `text` | stderrのログの形式（`json` は先頭にヘッダ行を持つ1行1レコードのJSON Lines．§6.1 O-5，§6.6） |
| `-q`，`--quiet` | なし | オフ | `--log-level error` と同じ |
| `-v`，`--verbose` | なし（重ねられる） | オフ | 1回で `debug`，2回で `trace` |
| `--color <auto\|always\|never>` | 列挙 | `auto` | 色付け．`auto` はstderr・stdoutが端末のときだけ色を付ける．JSONには付けない |
| `--allow-network` | なし | オフ | この1回の実行に限り，子プロセスのCargoに `--offline` を付けない（§7.2）．設定ファイルでは有効にできない |
| `--evidence-out <dir>` | パス（ディレクトリ） | なし | 証跡レコードを書くディレクトリ．ファイル名は `<run_id>.evidence.json`（§6.7）．検査系コマンドはこれを付けた場合だけ証跡を書く（§7.1 W-2）．他のコマンドでは `[output].evidence_dir` を上書きする |
| `--dry-run` | なし | オフ | `test`・`verify`・`bench`・`init` で，実行・書き込みをせず，実行するコマンド行・書くファイルだけをstderrと結果に出す．終了コードは0（入力エラーは2） |
| `-h`，`--help` | なし | — | ヘルプをstdoutへ．終了コード0 |
| `-V`，`--version` | なし | — | `katadrive <版>` をstdoutへ．終了コード0．`--format json` では `{"schema":"katadrive.cli-version","schema_version":"0.1.0","name":"katadrive","version":"…","contract_version":"0.1.0"}`（§6.6） |

- `--format json` を付けない場合のstdoutは人向けの要約であり，形式を契約しない（スクリプトから読まない）．
- 環境変数で挙動を変えない．例外は§8 CG-6（`CARGO`，`PATH`）と，子プロセスへそのまま渡す環境変数だけである．

## 3. コマンド

優先度は仕様書§19.1の表に従う．P0は `CLI-01`（MUST），P1・P2は `CLI-02`（SHOULD）に当たる．実装前のコマンドは終了コード4（§5）で明示的に失敗し，成功や何もしない動作をしない．実行ファイルはE14-02で初めて作られるため，`check`・`graph` は実行ファイルの最初の版から実装済みであり，`impact`・`generate`・`test` はE14-02のマージからE14-03のマージまでの間，P1・P2のコマンドは各実装Issueのマージまでの間，4を返す（§3.1〜§3.11の各表の「4」）．

| コマンド | 優先度 | 要求ID | 実装Issue | 種類 |
|---|---|---|---|---|
| `check` | P0 | CLI-01，VFY-02，GRF-01，ARCH-01 | E14-02 | 検査（書き込みなし） |
| `graph` | P0 | CLI-01，GRF-01 | E14-02 | 生成（明示した場所へ） |
| `impact` | P0 | CLI-01，IMP-01，IMP-02 | E14-03 | 分析 |
| `generate` | P0 | CLI-01，GEN-01 | E14-03 | 生成／`--check` は検査 |
| `test` | P0 | CLI-01，EVD-01 | E14-03 | 既存ツールの起動 |
| `verify` | P1 | CLI-02，VFY-03 | E14-04 | 既存ツールの起動 |
| `simulate` | P1 | CLI-02，SIM-01 | E14-04 | 再生 |
| `export --target c-abi` | P1 | CLI-02，GEN-03，INT-02 | E16-05 | 生成／`--check` は検査 |
| `bench` | P1 | CLI-02，RT-02 | E17-03 | 既存ツールの起動 |
| `init` | P2 | CLI-02 | E21-03 | 生成（既存ファイルを保護） |
| `export --target autosar` | P2 | CLI-02，GEN-03 | E18-06 | 権利・環境ゲートの通過まで終了コード4 |

各コマンドの表の「出力」は `--format json` のときのenvelopeの `result`（§6）である．「書き込み」に書いていない場所へは書かない（§7.1）．「終了コード」の意味は§5．証跡レコードは `evidence-v0`（E23-03）であり，CLIが書くときの名前・置き場所・項目の写像は§6.7に置く．

### 3.1 `katadrive check`

| 項目 | 内容 |
|---|---|
| 用途 | 要求リンク・禁止依存・構成・グラフ整合性の検査を一度に行う（仕様書§19.1） |
| 引数 | `--configuration <name>`，`--only <graph\|links\|deps\|config>`（重ねられる．既定は全部） |
| 入力 | `katadrive.toml`，ワークスペースのソース（`graph` 経由），`[requirements].files`，`cargo metadata --format-version 1 --no-deps --locked --offline` の出力（§8 CG-7），`[graph]` の入力 |
| 出力 | `result`: `null`．検出事項はenvelopeの `diagnostics`（`source` が `graph`・`trace`・`deps`・`cli`）．各検査の実行有無は `checks: [{kind, status: passed\|failed\|not_run\|error}]` を `result` の代わりに `summary` へ置く |
| 書き込み | なし（検査系．§7.1 W-2）．`--evidence-out` を明示した場合だけ，その場所に証跡を書く |
| 終了コード | 0: 全検査を実行し，重大度 `error` の検出事項なし．1: `error` の検出事項あり．2: 設定・入力の誤り（不正なTOML，未知のキー，知らないスキーマ版，存在しない構成名）．3: `cargo`・`git` 等の不足・版の不一致．4: 契約にあるが実装前の検査の種類・オプション（U-1．コマンド自体はE14-02で実装済み）．5: 検査の途中で外部ツールが異常終了した，または一部の検査が `error`／`not_run` |

### 3.2 `katadrive graph`

| 項目 | 内容 |
|---|---|
| 用途 | 意味的依存グラフ（`graph-v0`）を作り，必要なら可視化する |
| 引数 | `--configuration <name>`，`--out <path>`（`graph-v0` の書き出し先），`--render <mermaid\|dot>` と `--render-out <path>`（依存図．`generate` の依存図生成器を `cli` が続けて呼ぶ．ADR-0007 データフロー文書§3） |
| 入力 | `katadrive.toml`，作業ツリーのソース・遷移メタデータ・要求文書・`[graph]` の入力，`cargo metadata --format-version 1 --no-deps --locked --offline` の出力（§8 CG-7） |
| 出力 | `result`: `graph-v0` の文書そのもの．`--emit result` では `graph-v0` のバイト列だけをstdoutに書き，E11-04の直接実行とバイト一致させる（E14-02の受入条件） |
| 書き込み | `--out`，`--render-out` で明示したパスだけ．整合性の誤り（重複ID・欠落参照）があるときは書かない．加えて証跡を `[output].evidence_dir` へ |
| 終了コード | 0: グラフを作成し整合性の誤りなし．1: 整合性の誤りあり（`GRF-01`）．2: 設定・入力の誤り．3: 依存ツールの不足．4: 契約にあるが実装前のオプション（例: `--render` の形式．U-1．コマンド自体はE14-02で実装済み）．5: 抽出の途中の異常終了・書き込みの失敗 |

### 3.3 `katadrive impact`

| 項目 | 内容 |
|---|---|
| 用途 | 2つのコミットのグラフ差分から影響先・根拠経路・未解析範囲・再検証計画を出す（仕様書§17） |
| 引数 | `--base <rev>`（必須），`--head <rev>`（必須．Gitのリビジョン），`--configuration <name>`，`--fail-on <none\|impact\|unknown>`（既定 `none`） |
| 入力 | `katadrive.toml`，Gitリポジトリの2つのリビジョン（作業ツリーの未コミットの変更は含めない．含まれる場合は警告），両方の作業ツリーから同じ構成・同じ抽出器版で作った `graph-v0` |
| 出力 | `result`: `impact-v0`（E12-03）．`unknown` を含む場合も結果として返し，無影響として扱わない（`IMP-02`） |
| 書き込み | 出力ディレクトリの下の一時領域（base/headの取り出し．終了時に削除．取り出し方式はE14-03）と証跡．HEAD・インデックス・作業ツリーのファイル・ref・stashを変えない（§7.1 W-3） |
| 終了コード | 0: 結果を作成した（影響・`unknown` の有無によらない）．1: `--fail-on impact` で影響あり，または `--fail-on unknown` で `unknown` あり．2: リビジョンが存在しない，壊れたグラフ，base/headの `schema_version`・抽出器版の不一致（ADR-0007 決定5(6)）．3: `git` 等の不足．4: 実装前（E14-02のマージからE14-03のマージまで）．5: 取り出し・抽出の異常終了 |

### 3.4 `katadrive generate`

| 項目 | 内容 |
|---|---|
| 用途 | グラフ・影響結果・証跡から状態図・依存図・要求対応表・検証レポートを決定的に生成する．`--check` で陳腐化を検出する（仕様書§18） |
| 引数 | `--check`，`--artifact <name>`（重ねられる．既定は `[generate].artifacts`），`--configuration <name>` |
| 入力 | `katadrive.toml`，作業ツリーから作った `graph-v0`，任意で `impact-v0`・`evidence-v0`（`[generate].inputs`），`[generate].out_dir` の既存ファイル |
| 出力 | `result`: `{"artifacts":[{"name","path","sha256","status"}]}`．`status` は通常 `written\|unchanged`，`--check` では `up_to_date\|stale\|missing\|extra` |
| 書き込み | `--check` なし: `[generate].out_dir` の下だけ（原子的な置換．§7.1 W-4）と証跡．来歴のないファイル（手書き）は上書きせず終了コード2．`--check` あり: なし（`--evidence-out` を明示した場合を除く） |
| 終了コード | 0: 生成した（`--check` では全成果物が最新）．1: `--check` で `stale`・`missing`・`extra` が1件以上．2: 設定・入力の誤り，`out_dir` 未設定，手書きファイルの上書きの拒否．3: 依存ツールの不足．4: 実装前（E14-02のマージからE14-03のマージまで），または実装前の成果物の種類．5: 生成の途中の異常終了・書き込みの失敗 |

### 3.5 `katadrive test`

| 項目 | 内容 |
|---|---|
| 用途 | 既存のテストコマンド（`cargo test` 等）を呼び，結果を収集して証跡に残す |
| 引数 | `--configuration <name>`，`--command <name>`（重ねられる．既定は `[[test.commands]]` の全部），`--dry-run` |
| 入力 | `katadrive.toml` の `[[test.commands]]`（未設定なら §4.2 の既定），任意でJUnit XML（`junit`） |
| 出力 | `result`: 実行結果の要約 `katadrive.cli-run-result`（§6.7．時刻・実行時間を含まない）．コマンドごとに `id`，`argv`，終了コード，`passed\|failed\|timeout\|error\|not_run`，理由．証跡（`evidence-v0`）は証跡の置き場所に書き，envelopeの `evidence` で指す |
| 書き込み | 証跡と子プロセスのログ（`[output].dir/logs/`）．子プロセス自身の書き込み（Cargoの `target/` 等）はそのツールの規則に従い，KataDriveは場所を変えない（§8 CG-3） |
| 終了コード | 0: 全コマンドが `passed`．1: 1件以上 `failed`（テストの失敗・コンパイルの失敗を含む）．2: 設定の誤り，Cargoの事前確認（`cargo metadata --locked --offline`）の失敗．3: コマンドの実行ファイルがない・版の不一致・`[tools]` に宣言のない外部ツール（T-1）．4: 実装前（E14-02のマージからE14-03のマージまで）．5: `timeout`・`error` が1件以上（`failed` より優先．§5.2．子プロセスによる `Cargo.lock` の変更（§5.3）を含む） |

### 3.6 `katadrive verify`（P1）

| 項目 | 内容 |
|---|---|
| 用途 | 固定版の検証ツール（初版はKani）でハーネスを実行し，結果・仮定・探索上限・未検証事項を証跡に残す（`VFY-03`） |
| 引数 | `--harness <name>`（重ねられる．既定は `[verify].harnesses`），`--configuration <name>`，`--dry-run` |
| 入力 | `katadrive.toml` の `[verify]` と `[tools.kani]`，ハーネスのソース |
| 出力 | `result`: `katadrive.cli-run-result`（§6.7）．ハーネスごとに1要素で `passed\|failed\|timeout\|error\|not_run`．探索上限・仮定は，時刻・実行時間を含まない値に限り要素の `details` に置く（項目はE14-04）．証跡は `evidence-v0` でファイルに書く |
| 書き込み | 証跡とログ．ツールの導入（`cargo install` 等）はしない |
| 終了コード | 0: 全ハーネスが `passed`．1: 1件以上 `failed`．2: 設定の誤り，存在しないハーネス．3: Kaniがない・版の不一致（導入手順をstderrに出す．E14-04の受入条件）．4: 実装前．5: `timeout`・`error`（未完了を `passed` にしない） |

### 3.7 `katadrive simulate`（P1）

| 項目 | 内容 |
|---|---|
| 用途 | シナリオ（`scenario-v1`，E15-01）を仮想時刻で再生し，結果を記録する（`SIM-01`） |
| 引数 | `--scenario <path>`（必須．重ねられる），`--configuration <name>` |
| 入力 | シナリオファイル，`katadrive.toml` の `[simulate]` |
| 出力 | `result`: 再生結果（形式はE15-01・E14-04で決める）．期待との差分を含む |
| 書き込み | 証跡と再生ログ（`[output].dir`） |
| 終了コード | 0: 全シナリオが期待どおり．1: 期待との差分あり．2: シナリオの形式・版の誤り．3: 再生に必要なツールの不足．4: 実装前．5: 再生の異常終了・タイムアウト |

### 3.8 `katadrive export --target c-abi`（P1）

| 項目 | 内容 |
|---|---|
| 用途 | 対象契約のC ABI成果物（公開ヘッダ・対応表）を出力する（E16-05） |
| 引数 | `--target c-abi`（必須），`--out <dir>`（必須．`--check` のときは比較先），`--check` |
| 入力 | `katadrive.toml` の `[export.c-abi]`，C ABI契約（E16-01，ADR-0014） |
| 出力 | `result`: `{"artifacts":[…]}`（`generate` と同じ外形） |
| 書き込み | `--out` の下だけ．`--check` では書かない |
| 終了コード | 0: 出力した／最新．1: `--check` で差分あり．2: 設定・契約の誤り．3: cbindgen等の不足．4: 実装前，または契約にあるが未対応のオプションの組合せ（未知の `--target` の値は2）．5: 異常終了 |

### 3.9 `katadrive export --target autosar`（P2）

| 項目 | 内容 |
|---|---|
| 用途 | 対象RTE連携の成果物（E18-06．権利・環境確認後） |
| 引数 | `--target autosar`，`--out <dir>` |
| 入力 | E18-06・ADR-0015で決める |
| 出力 | ゲート通過まで `result: null` と診断 `unsupported.target` |
| 書き込み | なし（ゲート通過まで） |
| 終了コード | ゲート通過まで常に4．通過後の意味はE18-06が本契約の§5の範囲で定める |

### 3.10 `katadrive bench`（P1）

| 項目 | 内容 |
|---|---|
| 用途 | 再現可能な性能・資源測定のコマンドを実行し記録する（E17-03．`RT-02`） |
| 引数 | `--configuration <name>`，`--dry-run` |
| 入力 | `katadrive.toml` の `[bench]` |
| 出力 | `result`: `katadrive.cli-run-result`（§6.7．測定コマンドごとの実行結果だけ）．測定値は実行ごとに変わるため `result` に入れず，証跡の `outputs` が指す測定結果のファイル（形式はE17-03．観測最大値と上界を区別する）に置く |
| 書き込み | 証跡とログ．測定コマンド自身の書き込みはそのツールの規則に従う |
| 終了コード | 0: 測定を完了した（合否の閾値は初版では持たない）．2: 設定の誤り．3: 測定ツール・機材の不足．4: 実装前．5: 測定の異常終了・タイムアウト |

### 3.11 `katadrive init`（P2）

| 項目 | 内容 |
|---|---|
| 用途 | 最小の `katadrive.toml` とテンプレートを作る（E21-03） |
| 引数 | `--path <dir>`（既定はカレントディレクトリ），`--dry-run` |
| 入力 | なし（`Cargo.toml` があれば `cargo metadata --format-version 1 --no-deps --locked --offline` でパッケージ名を読む．§8 CG-7） |
| 出力 | `result`: `{"files":[{"path","status":"created\|would_create"}]}` |
| 書き込み | 新しいファイルの作成だけ．作るファイルが1つでも既にあれば何も書かずに終了コード2（全部か無しか） |
| 終了コード | 0: 作成した．2: 既存ファイルとの衝突・設定の誤り．4: 実装前．5: 書き込みの失敗（作りかけのファイルは削除する） |

### 3.12 その他

- `katadrive help [<コマンド>]` は `--help` と同じ．
- 本書にないコマンド・オプションは使い方の誤り（終了コード2，診断 `usage.*`）とする．本書にあるが実装前のものは終了コード4（`unsupported.*`）とし，2と区別する．
- 候補（初版の契約に含めない）: `katadrive config show`（解決後の設定の表示）．追加する場合は契約の `MINOR` を上げる（§9）．

## 4. 設定ファイル `katadrive.toml`

### 4.1 場所と読み方

- `--config` があればそのファイルだけを読む．ない場合はカレントディレクトリから親へ `katadrive.toml` を探し，Gitの作業ツリーのルート（`git rev-parse --show-toplevel`）で止める．見つからなければ終了コード2（`config.not_found`）．見つけたパスはenvelopeの `config.path` に出す．
- 設定ファイル中の相対パスは，設定ファイルのあるディレクトリを基準に解決する．ワークスペースのルートの外を指すパスは誤り（終了コード2）．
- TOML 1.0として読む．未知のキー・未知の節は誤り（終了コード2，`config.unknown_key`）．黙って無視しない．
- `config_version` の扱いはADR-0007 決定5に従う．読み手の知らない `MAJOR`（版0では `0.y`）は終了コード2（`config.version_unsupported`）．
- 環境変数・他のファイル（`Cargo.toml` の `[package.metadata]` 等）から設定を足さない．`[package.metadata.katadrive]` の `layer`・`target`（ADR-0004）は `graph`・依存検査の入力であり，CLIの設定ではない．
- 設定ファイルのSHA-256と `config_version` をenvelopeと証跡に記録する（`EVD-01`）．

### 4.2 項目

- 「必須」の項目は，設定を読む全コマンド（`init` 以外の全部．`init` は設定を読まない）で，欠けていれば終了コード2とする．
- 「条件付き必須」の項目は，「使うコマンド」の列のコマンドを実行したときに欠けていれば終了コード2とする（括弧内の条件がある場合はその条件も満たすとき）．他のコマンドの実行では欠けていてもよく，読まない．例えば `workspace.members` と `requirements.*` は `check`・`graph`・`impact`・`generate` だけが要し，`test`・`verify`・`simulate`・`export`・`bench` はこれらがなくても実行できる．
- 表の配列（`configurations` 等）の中の「必須」は，その表が1件以上あるときに各要素で必須という意味である．
- パスは§4.1の規則で解決する．

| キー | 型 | 既定値 | 必須/任意 | 使うコマンド | 説明 |
|---|---|---|---|---|---|
| `config_version` | 文字列（`MAJOR.MINOR.PATCH`） | なし | 必須 | 全部 | 設定形式の版．初版は `"0.1.0"` |
| `workspace.root` | パス | `"."` | 任意 | 全部 | ワークスペースのルート．その下に `Cargo.toml` があること |
| `workspace.manifest_path` | パス | `"<root>/Cargo.toml"` | 任意 | 全部 | ルートの `Cargo.toml` |
| `workspace.members` | 文字列の配列（パッケージ名） | なし | 条件付き必須（1件以上） | `check`，`graph`，`impact`，`generate` | 対象クレート．`cargo metadata` にない名前は誤り |
| `workspace.exclude` | 文字列の配列（パッケージ名） | `[]` | 任意 | `check`，`graph`，`impact`，`generate` | `members` から除くパッケージ |
| `workspace.default_configuration` | 文字列 | `configurations` が1件ならその `name`．2件以上ならなし | 条件付き必須（`configurations` が2件以上のとき） | 全部 | `--configuration` を省いたときの構成 |
| `configurations` | 表の配列（`[[configurations]]`） | なし | 必須（1件以上） | 全部 | 構成の一覧 |
| `configurations[].name` | 文字列（`[a-z0-9-]+`） | なし | 必須（一意） | 全部 | 構成名．証跡・`graph-v0` の Config ノードに記録する |
| `configurations[].target` | 文字列（ターゲットトリプルまたは `"host"`） | `"host"` | 任意 | 全部 | 解析・ビルドの対象．`"host"` は `rustc -vV` の `host` に解決して記録する |
| `configurations[].features` | 文字列の配列 | `[]` | 任意 | 全部 | 有効にするfeature |
| `configurations[].no_default_features` | 真偽値 | `false` | 任意 | 全部 | 既定featureを無効にする |
| `configurations[].all_features` | 真偽値 | `false` | 任意 | 全部 | 全featureを有効にする．`features`・`no_default_features` と同時に指定すると誤り |
| `configurations[].cfg` | 文字列の配列 | `[]` | 任意 | `graph`，`check`，`impact`，`generate` | 解析時に追加で有効と見なす `cfg`（例: `"kani"`）．ビルドには渡さない |
| `configurations[].profile` | 文字列 | `"dev"` | 任意 | `test`，`bench` | Cargoのプロファイル |
| `requirements.files` | パスの配列 | なし | 条件付き必須（1件以上） | `check`，`graph`，`impact`，`generate` | 要求レジストリ（正本）の場所．形式はADR-0012 決定1の `requirements-v0`（`requirements/<文書ID>.yaml`）．各文書の先頭の `schema`・`schema_version` で判別し，`katadrive.requirements` 以外の文書や読み手の知らない版は終了コード2（`input.invalid_document`，`input.schema_version_unsupported`） |
| `graph.transition_metadata` | パスの配列 | `[]` | 任意 | `check`，`graph`，`impact`，`generate` | 遷移メタデータの場所（宣言方式はE11-06．ソース内の宣言なら空） |
| `graph.test_inputs` | パスの配列 | `[]` | 任意 | `check`，`graph`，`impact`，`generate` | ゴールデン入力列・シナリオのディレクトリ（ヘッダだけ読む．ADR-0007 決定6） |
| `output.dir` | パス | `"target/katadrive"` | 任意 | 全部 | KataDriveが自分の一時ファイル・ログ・証跡を置く場所．Gitで無視されていない場所なら警告（`output.not_ignored`） |
| `output.evidence_dir` | パス | `"<output.dir>/evidence"` | 任意 | 証跡を書く全コマンド | 証跡レコードの既定の書き出し先．永続化が必要な証跡は人が `evidence/`（E00-04）へ移す |
| `generate.out_dir` | パス | なし | 条件付き必須 | `generate` | 生成物の出力先．手書きのファイルと分ける（仕様書§18.1） |
| `generate.artifacts` | 文字列の配列（`state-diagram`，`dependency-graph`，`requirements-table`，`verification-report`．追加はE13系） | なし | 条件付き必須 | `generate` | 生成する成果物 |
| `generate.inputs` | パスの配列 | `[]` | 任意 | `generate` | 追加の入力（`impact-v0`・`evidence-v0` の文書） |
| `test.commands` | 表の配列（`[[test.commands]]`） | `[{name = "cargo-test", argv = ["cargo", "test", "--workspace"]}]` | 任意 | `test` | 実行するテストコマンド |
| `test.commands[].name` | 文字列（`[a-z0-9-]+`） | なし | 必須（一意） | `test` | 名前．証跡のキー |
| `test.commands[].argv` | 文字列の配列（1件以上） | なし | 必須 | `test` | コマンド行．シェルを介さず実行する．先頭が `cargo` なら§7.2 N-2の規則でフラグと環境変数を足す（2番目が `+<toolchain>` ならその後ろに足す）．宣言の確認は§7.3 T-1 |
| `test.commands[].junit` | パス | なし | 任意 | `test` | コマンドが書くJUnit XMLの場所（あれば `trace` が取り込む） |
| `test.commands[].timeout_seconds` | 整数（1以上） | `3600` | 任意 | `test` | 超えたら子プロセスを止め `timeout` とする |
| `verify.tool` | 文字列（列挙: `"kani"`） | `"kani"` | 任意 | `verify` | 検証ツール |
| `verify.harnesses` | 文字列の配列 | なし | 条件付き必須（1件以上） | `verify` | 実行するハーネス名．全ハーネスの暗黙の実行はしない |
| `verify.timeout_seconds` | 整数（1以上） | `3600` | 任意 | `verify` | ハーネスごとの上限 |
| `simulate.scenarios` | パスの配列 | `[]` | 任意 | `simulate` | `--scenario` を省いたときのシナリオ．空で `--scenario` もなければ誤り |
| `export.c-abi.out_dir` | パス | なし | 任意 | `export --target c-abi` | `--out` の既定値．どちらもなければ誤り |
| `bench.commands` | 表の配列（`[[bench.commands]]`．項目は `test.commands` と同じ） | なし | 条件付き必須（1件以上） | `bench` | 測定コマンド |
| `tools` | 表（`[tools.<名前>]`） | `{}` | 任意 | 全部 | 外部ツールの宣言．`cargo`・`rustc`・`git` 以外の外部ツールは宣言したものだけを起動する（§7.3） |
| `tools.<名前>.version` | 文字列（完全一致の版．例 `"0.56.0"`） | なし（版を記録するだけで照合しない） | 任意 | 全部 | 要求する版．不一致は終了コード3 |
| `tools.<名前>.path` | パス | なし（`PATH` から探す） | 任意 | 全部 | 実行ファイルの場所 |

- 初版の外部ツール名（`<名前>`）: `cargo`，`rustc`，`git`，`cargo-nextest`，`kani`，`cbindgen`．追加は担当Issueが契約の `MINOR` を上げて行う．StrictDocはADR-0012でレポート・ReqIFの経路（E23-05）とされ，初版のコマンドは起動しないため含めない．Cargoの外部サブコマンド（`cargo nextest` 等）は `cargo-<サブコマンド名>` の名前で宣言する．例外として `cargo kani` は `kani` の宣言で足りる（§7.3 T-1）．
- 型の誤り（例: 文字列の場所に整数）・範囲外・列挙にない値・重複した `name` は終了コード2．
- 要求文書の形式を選ぶキー（旧案の `requirements.format`）は設けない．`requirements-v0` は文書自身が `schema`・`schema_version` を持ち（ADR-0012 決定1），読み手はそれで判別・拒否できるためである（ADR-0013 決定3）．別の形式を受け付ける必要が出た場合は，`schema` の値で判別する形で契約の `MINOR` を上げて足す．

### 4.3 例（照明例題を想定した最小構成）

```toml
config_version = "0.1.0"

[workspace]
members = ["kd-lighting-domain", "kd-lighting-app"]

[[configurations]]
name = "host"

[requirements]
files = ["requirements/lighting.yaml"]

[generate]
out_dir = "generated"
artifacts = ["state-diagram", "requirements-table"]

[[test.commands]]
name = "cargo-test"
argv = ["cargo", "test", "--workspace"]

[tools.git]
```

`requirements/lighting.yaml` は照明例題の要求レジストリ（ADR-0012，E23-01で追加済み）である．パッケージ名はADR-0005 §2・§6の名前を使った．

## 5. 終了コード

### 5.1 一覧

| コード | 名前（envelopeの `status`） | 意味 | 例 |
|---|---|---|---|
| 0 | `success` | 要求された処理を完了し，検査の失敗がない | 全テスト `passed`，`generate --check` で全部最新，`impact` の結果を作成 |
| 1 | `check_failed` | 処理を最後まで実行し，検査が失敗した | 要求リンクの欠落，禁止依存，グラフの重複ID，`generate --check` の陳腐化，テスト・コンパイルの失敗，`impact --fail-on` の該当 |
| 2 | `input_error` | 入力・設定・使い方の誤りで，処理の結果を信頼できない | 未知のオプション，不正なTOML，未知のキー，知らない `schema_version`・`config_version`，base/headのスキーマ版・抽出器版の不一致，存在しないリビジョン，手書きファイルの上書きの拒否，Cargoの `--locked` の事前確認の失敗 |
| 3 | `tool_missing` | 必要な外部ツール（または機材）がない，または宣言した版と一致しない | `cargo-kani` がない，`git` がない，`tools.<名前>.version` の不一致 |
| 4 | `unsupported` | 契約にあるが，この版では実装していない・ゲートを通過していない機能 | `export --target autosar`，実装前のP1・P2コマンド |
| 5 | `incomplete` | 処理が完了しなかった（結果の一部が未確定） | タイムアウト，外部ツールのシグナルによる終了，書き込みの失敗，検査の一部が `not_run`／`error` |
| 101 | （envelopeなし） | KataDrive自身の不具合（Rustのpanic．Rust標準ライブラリの既定値） | 予約．意図して返さない．stdoutにenvelopeが出ないことがある |

- 上の表にない値（6〜100，102以上）は返さない．シグナルで止められた場合の値はシェル・OSの規則による（KataDriveは決めない）．
- 101の予約は，`katadrive` を `panic = "unwind"`（Rustの既定）でビルドすることを前提とする．`kd-cli` の実行ファイルを作るプロファイル（`dev`・`release` 等）で `panic = "abort"` を指定しない．`abort` ではpanicがプロセスの中止（Unix系ではSIGABRT）になり，終了コードはシェル・OSの規則による値になって101を返さないためである（ADR-0013 確認の記録 C-4: macOSのzshで `unwind` は101，`abort` は134（128+6）を観測した）．この前提はE14-02の実装で，ワークスペースのプロファイル設定と合わせて確かめる．
- 0以外では，stdoutのenvelope（`--format json` の場合）とstderrの診断で理由を示す．`101` だけは例外である．
- 終了コード2は，引数解析に使う予定のclapが使い方の誤りに返す値（2）と一致させている（ADR-0013 文脈）．

### 5.2 複数の事象が起きた場合の優先順位

1つの実行で複数の事象が起きた場合は，次の順で先にあるものを返す: **2 → 3 → 4 → 5 → 1 → 0**．

- 理由: 2・3・4は実行の前提が成り立たないことを示し，その後の結果は信頼できない．5は結果が未確定であり，見えている失敗（1）だけを報告すると「残りは成功」と誤読される．
- 例: `test` で1件 `failed`，1件 `timeout` → 5．`check` で禁止依存（1）と知らない `schema_version` の入力（2）→ 2．
- 終了コード0を返すのは，要求された全項目を実行し，全項目が成功した場合だけである．`not_run` が1件でもあれば0を返さない（`evidence/README.md` §1の原則1・2）．

### 5.3 子プロセスの終了コードの写像

- `test`・`verify`・`bench`: 子プロセスが自身で終了し，終了コードが0以外 → `failed`（1）．Cargoはテストの失敗・コンパイルの失敗・lockfileの不整合のいずれでも101を返すため（ADR-0013 確認の記録），lockfileの不整合を2として区別できるよう，子プロセスの前に `cargo metadata --format-version 1 --locked --offline` で事前確認し，その失敗を2とする（依存の解決とlockfileの一致を確かめるため `--no-deps` を付けない．§8 CG-7）．`argv` が `+<toolchain>` を含む場合，事前確認も同じ `cargo` の実行ファイルと同じ `+<toolchain>` で行う（ツールチェーンの指定の誤りを1ではなく2とするため）．
- `argv` の先頭が `cargo` の子プロセスでは，起動の前後で `Cargo.lock` のSHA-256を比べる．変わっていれば，その子プロセスの結果を `error`（5，診断 `run.lockfile_modified`）とする．外部サブコマンドには `--locked` が届かないため（§7.2 N-2），事前確認の後にlockfileが書き換えられないことをKataDriveは保証できず，検出だけを行う．KataDriveは元に戻さない（W-3．書き換えたのは子プロセスであり，戻すかどうかは利用者が決める）．
- シグナルによる終了・`timeout_seconds` の超過 → `timeout`／`error`（5）．
- 実行ファイルが見つからない・起動できない → 3．

## 6. 機械可読出力（envelope）とログの分離

### 6.1 stdoutとstderrの規則

| ID | 規則 |
|---|---|
| O-1 | `--format json` のとき，stdoutには1つのJSON文書（envelope，`--emit result` では結果の文書，`--version` では版の文書（§6.6））と末尾の改行1つだけを書く．他の文字（進捗・警告・子プロセスの出力）を混ぜない．`--help` の出力は人向けであり，`--format json` でもJSONにしない（O-6と同じく形式を契約しない） |
| O-2 | ログ・進捗・人向けの診断・子プロセスのstdoutとstderrはすべてstderrへ書く（または `[output].dir/logs/` へ保存し，その場所をstderrに書く） |
| O-3 | envelopeは終了コードが1〜5の場合も書く（入力エラーでも `status` と `diagnostics` を返す）．101では書けないことがある |
| O-4 | envelopeはUTF-8，キーの順序は§6.3のスキーマの `properties` の順，浮動小数点を使わない．時刻・実行時間・絶対パス・ホスト名を，`result` を含むどの項目にも入れない．`result` に置くのは時刻を含まない文書だけであり，証跡（`evidence-v0`）は置かない（§6.7）．同じ入力・版・構成で，各検査・子プロセスの結果（終了コードと判定）が同じなら，`evidence` の値を除いて同じバイト列になる．`evidence` の値は既定で日付を含む実行ID（`run_id`）を名前に持つため実行ごとに変わりうる（§6.7）．`--emit result` の出力はこの例外を持たず，全体が同じバイト列になる．時刻と実行時間は証跡にだけ記録する |
| O-5 | `--log-format json` のstderrはJSON Linesであり，先頭行をヘッダ `{"schema":"katadrive.cli-log","schema_version":"0.1.0"}` とし（ADR-0007 決定5(1)），2行目以降を1行1レコード（`{"level","target","message","fields"}`）とする（§6.6）．版が守るのはヘッダとレコードのキーと型だけであり，`message`・`target` の文言と `fields` の中身は互換性の対象外である．スクリプトは結果をstdoutのenvelopeから読む |
| O-6 | `--format human` のstdoutは形式を契約しない |

### 6.2 envelopeの項目

| 項目 | 型 | 必須 | 内容 |
|---|---|---|---|
| `schema` | 文字列（`"katadrive.cli-envelope"`） | 必須 | 形式の識別子（ADR-0007 決定5(1)） |
| `schema_version` | 文字列（`MAJOR.MINOR.PATCH`） | 必須 | envelopeの版．初版は `"0.1.0"` |
| `command` | 文字列 | 必須 | 実行したコマンド（例: `"generate"`，`"export"`） |
| `arguments` | 文字列の配列 | 必須 | 解決後のコマンド固有の引数（パスは相対表記） |
| `katadrive_version` | 文字列 | 必須 | `katadrive` の版 |
| `status` | 列挙（§5.1の名前） | 必須 | 終了コードと1対1 |
| `exit_code` | 整数（0〜5） | 必須 | 終了コード |
| `config` | オブジェクトまたは `null` | 必須 | `{path, sha256, config_version, configuration}`．設定を読めなかった場合は `null` |
| `source` | オブジェクトまたは `null` | 必須 | `{commit, dirty}`．Gitの外では `null`．`impact` は `{base, head}` も持つ |
| `network_allowed` | 真偽値 | 必須 | `--allow-network` の有無 |
| `tools` | 配列 | 必須 | 使った外部ツール `{name, version}`（パスは含めない） |
| `summary` | オブジェクトまたは `null` | 必須 | コマンドごとの集計（例: `check` の `checks`，`test` の件数） |
| `result` | オブジェクトまたは `null` | 必須 | 結果（外形はコマンドごとに§3）．IR族の文書（`graph-v0`・`impact-v0`．`schema`・`schema_version` を持つ）はそのまま入れ，CLIは中身を解釈しない．`test`・`verify`・`bench` は§6.7の `katadrive.cli-run-result`．時刻を含む文書（`evidence-v0`）は入れない（O-4） |
| `outputs` | 配列 | 必須 | 書いた成果物 `{path, sha256, kind}`．書いていなければ空．証跡レコードと `[output].dir/logs/` のログは含めない（内容が実行ごとに変わるため．証跡は `evidence`，ログは証跡の `commands[].log` から指す） |
| `evidence` | 文字列または `null` | 必須 | 証跡レコードのパス（ワークスペースのルートからの相対．§6.7）．書いていなければ `null`．O-4のバイト一致の対象外 |
| `diagnostics` | 配列 | 必須 | 診断（§6.5）．`severity` が `error` のものが1件以上あれば `status` は `success` にならない |

### 6.3 envelopeのJSON Schema（版 0.1.0）

ADR-0007 データフロー文書§7で，`cli-envelope` の定義の置き場所は本書と決めている．`docs/schemas/` への切り出しは実装Issue（E14-02）が行ってよい．その場合も本節と同じ内容にする．

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "katadrive.cli-envelope/0.1.0",
  "title": "katadrive CLI envelope",
  "type": "object",
  "additionalProperties": false,
  "required": ["schema", "schema_version", "command", "arguments", "katadrive_version", "status", "exit_code", "config", "source", "network_allowed", "tools", "summary", "result", "outputs", "evidence", "diagnostics"],
  "properties": {
    "schema": {"const": "katadrive.cli-envelope"},
    "schema_version": {"type": "string", "pattern": "^0\\.1\\.[0-9]+$"},
    "command": {"enum": ["check", "graph", "impact", "generate", "test", "verify", "simulate", "export", "bench", "init"]},
    "arguments": {"type": "array", "items": {"type": "string"}},
    "katadrive_version": {"type": "string"},
    "status": {"enum": ["success", "check_failed", "input_error", "tool_missing", "unsupported", "incomplete"]},
    "exit_code": {"type": "integer", "minimum": 0, "maximum": 5},
    "config": {
      "oneOf": [
        {"type": "null"},
        {
          "type": "object",
          "additionalProperties": false,
          "required": ["path", "sha256", "config_version", "configuration"],
          "properties": {
            "path": {"type": "string"},
            "sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"},
            "config_version": {"type": "string"},
            "configuration": {"type": ["string", "null"]}
          }
        }
      ]
    },
    "source": {
      "oneOf": [
        {"type": "null"},
        {
          "type": "object",
          "additionalProperties": false,
          "required": ["commit", "dirty"],
          "properties": {
            "commit": {"type": "string", "pattern": "^[0-9a-f]{40,64}$"},
            "dirty": {"type": "boolean"},
            "base": {"type": "string", "pattern": "^[0-9a-f]{40,64}$"},
            "head": {"type": "string", "pattern": "^[0-9a-f]{40,64}$"}
          }
        }
      ]
    },
    "network_allowed": {"type": "boolean"},
    "tools": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["name", "version"],
        "properties": {"name": {"type": "string"}, "version": {"type": "string"}}
      }
    },
    "summary": {"type": ["object", "null"]},
    "result": {"type": ["object", "null"]},
    "outputs": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["path", "sha256", "kind"],
        "properties": {
          "path": {"type": "string", "pattern": "^[^/]"},
          "sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"},
          "kind": {"type": "string"}
        }
      }
    },
    "evidence": {"type": ["string", "null"]},
    "diagnostics": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["code", "severity", "source", "message"],
        "properties": {
          "code": {"type": "string", "pattern": "^[a-z][a-z0-9_]*(\\.[a-z][a-z0-9_]*)+$"},
          "severity": {"enum": ["error", "warning", "note"]},
          "source": {"type": "string"},
          "message": {"type": "string"},
          "location": {
            "type": "object",
            "additionalProperties": false,
            "required": ["path"],
            "properties": {"path": {"type": "string"}, "line": {"type": "integer", "minimum": 1}}
          },
          "help": {"type": "string"}
        }
      }
    }
  },
  "allOf": [
    {"if": {"properties": {"status": {"const": "success"}}}, "then": {"properties": {"exit_code": {"const": 0}}}},
    {"if": {"properties": {"status": {"const": "check_failed"}}}, "then": {"properties": {"exit_code": {"const": 1}}}},
    {"if": {"properties": {"status": {"const": "input_error"}}}, "then": {"properties": {"exit_code": {"const": 2}}}},
    {"if": {"properties": {"status": {"const": "tool_missing"}}}, "then": {"properties": {"exit_code": {"const": 3}}}},
    {"if": {"properties": {"status": {"const": "unsupported"}}}, "then": {"properties": {"exit_code": {"const": 4}}}},
    {"if": {"properties": {"status": {"const": "incomplete"}}}, "then": {"properties": {"exit_code": {"const": 5}}}}
  ]
}
```

### 6.4 例

`generate --check` で1件が陳腐化していた場合（値は説明用の架空のもの．ハッシュは形式を示すための値であり，実在のファイルのものではない）:

```json
{
  "schema": "katadrive.cli-envelope",
  "schema_version": "0.1.0",
  "command": "generate",
  "arguments": ["--check"],
  "katadrive_version": "0.1.0",
  "status": "check_failed",
  "exit_code": 1,
  "config": {"path": "katadrive.toml", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "config_version": "0.1.0", "configuration": "host"},
  "source": {"commit": "0000000000000000000000000000000000000000", "dirty": false},
  "network_allowed": false,
  "tools": [{"name": "cargo", "version": "1.97.1"}],
  "summary": {"up_to_date": 1, "stale": 1, "missing": 0, "extra": 0},
  "result": {"artifacts": [
    {"name": "state-diagram", "path": "generated/lighting-state.mmd", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "status": "stale"},
    {"name": "requirements-table", "path": "generated/requirements.md", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "status": "up_to_date"}
  ]},
  "outputs": [],
  "evidence": null,
  "diagnostics": [
    {"code": "generate.stale", "severity": "error", "source": "generate", "message": "generated artifact is out of date", "location": {"path": "generated/lighting-state.mmd"}, "help": "run `katadrive generate`"}
  ]
}
```

設定ファイルが見つからない場合:

```json
{
  "schema": "katadrive.cli-envelope",
  "schema_version": "0.1.0",
  "command": "check",
  "arguments": [],
  "katadrive_version": "0.1.0",
  "status": "input_error",
  "exit_code": 2,
  "config": null,
  "source": null,
  "network_allowed": false,
  "tools": [],
  "summary": null,
  "result": null,
  "outputs": [],
  "evidence": null,
  "diagnostics": [
    {"code": "config.not_found", "severity": "error", "source": "cli", "message": "katadrive.toml was not found up to the repository root", "help": "pass --config <path> or run `katadrive init`"}
  ]
}
```

`--emit result` では，`result` の値（`graph` では `graph-v0` の文書）だけをstdoutに書く．終了コードは同じであり，`status` と診断はstderrに書く．結果がない場合（`result` が `null`）はstdoutに `null` と改行を書く．

### 6.5 診断コード

`code` は `<分類>.<名前>`（英小文字・数字・`_`）．分類と終了コードの対応を次に定める．各機能の検出事項の名前（`graph.duplicate_id` 等）は担当Issueが決める．

| 分類 | 終了コード（`severity: error` の場合） | 初版の名前 |
|---|---|---|
| `usage` | 2 | `unknown_command`，`unknown_option`，`missing_argument`，`conflicting_options` |
| `config` | 2 | `not_found`，`parse`，`unknown_key`，`invalid_value`，`version_unsupported`，`missing_required` |
| `input` | 2 | `schema_version_unsupported`，`schema_mismatch`，`revision_not_found`，`invalid_document`，`cargo_locked_check_failed` |
| `write` | 2 | `refused_overwrite`，`outside_workspace` |
| `tool` | 3 | `missing`，`version_mismatch`，`not_declared` |
| `unsupported` | 4 | `command`，`target`，`option` |
| `run` | 5 | `timeout`，`signal`，`io_error`，`not_run`，`lockfile_modified`，`evidence_invalid` |
| `graph`，`impact`，`generate`，`trace`，`deps`，`test`，`verify`，`simulate`，`export`，`bench` | 1 | 担当Issueが決める（例: `graph.duplicate_id`，`trace.missing_link`，`deps.forbidden`，`generate.stale`，`test.failed`） |
| `output` | なし（`warning` のみ） | `not_ignored` |

### 6.6 版の文書とログのヘッダ

`--version --format json` の出力と `--log-format json` のヘッダ行も，ADR-0007 決定5(1)に従い先頭に `schema`・`schema_version` を持つ．版の規則はenvelopeと同じ（§9）．スキーマは次のとおり（`docs/schemas/` への切り出しはE14-02が行ってよい．その場合も同じ内容にする）．

版の文書（`katadrive.cli-version`，版 0.1.0）:

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "katadrive.cli-version/0.1.0",
  "type": "object",
  "additionalProperties": false,
  "required": ["schema", "schema_version", "name", "version", "contract_version"],
  "properties": {
    "schema": {"const": "katadrive.cli-version"},
    "schema_version": {"type": "string", "pattern": "^0\\.1\\.[0-9]+$"},
    "name": {"const": "katadrive"},
    "version": {"type": "string"},
    "contract_version": {"type": "string", "pattern": "^[0-9]+\\.[0-9]+\\.[0-9]+$"}
  }
}
```

ログ（`katadrive.cli-log`，版 0.1.0）の各行:

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "katadrive.cli-log/0.1.0",
  "oneOf": [
    {
      "type": "object",
      "additionalProperties": false,
      "required": ["schema", "schema_version"],
      "properties": {
        "schema": {"const": "katadrive.cli-log"},
        "schema_version": {"type": "string", "pattern": "^0\\.1\\.[0-9]+$"}
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": ["level", "target", "message", "fields"],
      "properties": {
        "level": {"enum": ["error", "warn", "info", "debug", "trace"]},
        "target": {"type": "string"},
        "message": {"type": "string"},
        "fields": {"type": "object"}
      }
    }
  ]
}
```

ヘッダ行は1行目にだけ置き，2行目以降はレコードである．

### 6.7 証跡レコードの書き出しと実行結果の要約

E23-03の [`docs/architecture/evidence.md`](../architecture/evidence.md) §7が本Issueに委ねた，ツールが書く証跡の置き場所・命名とCIでの保存を次のとおり定める．形式そのもの（項目・値域・検査）は `evidence-v0` に従い，本書では変えない．

| ID | 規則 |
|---|---|
| EV-1 | 置き場所は `[output].evidence_dir`（既定 `target/katadrive/evidence`），`--evidence-out <dir>` があればそのディレクトリ．ファイル名は `<run_id>.evidence.json`（evidence.md §7の「ツールが実行のたびに書く証跡」をそのまま採る）．1回の実行で1ファイル |
| EV-2 | `run_id` は `<YYYY-MM-DD>-<コマンド名>-<構成名>`（evidence.md §7のIssueに属さない実行の規則．短い説明に構成名を使う．`export` は `export-<target>`）．日付は `started_at` の日付．全体が80文字を超える場合は構成名を末尾から切り詰める．同じ名前のファイルが既にあれば `-r2`，`-r3`… を付け，既存の証跡を上書きしない（W-4） |
| EV-3 | 書く証跡は `evidence-v0` のスキーマで検証してから置く．検証に失敗した場合は書かず，終了コード5（`run.evidence_invalid`）とする（壊れた証跡を残さない） |
| EV-4 | 永続化が必要な証跡は，人が `evidence/<領域>/…/<run_id>/evidence.json` へ移す（evidence.md §7．CLIは `evidence/` に書かない） |
| EV-5 | CIで `katadrive` を実行するワークフローは，EV-1の場所の `*.evidence.json` をCIのアーティファクトとして保存し，保存期間（GitHub Actionsでは `retention-days`）を既定値に頼らずワークフローに明記する．日数と，CIで実行したことを証跡に書く方法（`site: ci` と `ci` の `run_url` 等．環境変数を読む必要があり，§2の「環境変数で挙動を変えない」との整理を含む）はE14-03で決める．決まるまでCIで書いた証跡は `site: local` となるため，CIの結果として扱わない（evidence.md R-RES-8） |

CLIの値と `evidence-v0` の項目の写像:

| `evidence-v0` の項目 | CLIが書く値 |
|---|---|
| `issue` | `null`（CLIはIssueを知らない） |
| `kind` | `check`→`check`，`graph`・`impact`→`analysis`，`generate`・`export`→`generation`，`test`・`simulate`→`test-run`，`verify`→`verification`，`bench`→`measurement` |
| `producer`，`actor` | `producer` は `{name: "katadrive", version: <katadriveの版>, command: <コマンド名>}`．`actor.type` は `tool` |
| `config` | `{id: <構成名>, path: <katadrive.tomlの相対パス>, sha256: <そのSHA-256>}` |
| `source` | envelopeの `source` と同じコミット．`impact` は `base_commit`・`head_commit`．`dirty` が真なら `worktree_clean: false` と差分のパッチ（置き場所はE14-03） |
| `tools` | envelopeの `tools` に `version_output` を足したもの（T-4） |
| `commands[]` | 子プロセス1つ（事前確認 §5.3 を含む）に1要素．`id` は `test.commands[].name` 等（事前確認は `cargo-locked-check`），`cmd` は `argv` をPOSIXシェルの引用規則で連結した文字列，`exit_code`・`timeout_s`・`result`・`reason`，`log` は `[output].dir/logs/` のログ |
| 全体の `result` | evidence.md R-RES-3（`failed` > `error` > `timeout` > `not_run` > `passed`）．終了コードは同じ `commands[].result` から§5.2（5を1より優先）で決めるため，例えば `failed` と `timeout` が1件ずつなら証跡は `failed`，終了コードは5になる．前者は「失敗を観測したか」，後者は「結果が確定したか」を表し，矛盾しない |
| （欄なし）`network_allowed`，CG-6の環境変数，`config_version`，`katadrive` の終了コード | `evidence-v0` 0.1にこれらの欄はなく，未知の項目は持てない（`additionalProperties: false`）．欄を足す版上げ（evidence.md §8）の提案はE14-03が行う．それまでは `notes` に1項目1行の `key=value` 形式（例: `network_allowed=false`，`RUSTFLAGS=<値>`，`exit_code=5`）で書く．値にはevidence.md §6の置き換え規則を適用する |

`test`・`verify`・`bench` の `result` に置く実行結果の要約（`katadrive.cli-run-result`，版 0.1.0）は次のスキーマに従う．時刻・実行時間を持たない．`reason` と `details` にも時刻・実行時間・絶対パスを入れない（O-4）．`--emit result` ではこの文書だけをstdoutに書く．

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "katadrive.cli-run-result/0.1.0",
  "type": "object",
  "additionalProperties": false,
  "required": ["schema", "schema_version", "commands"],
  "properties": {
    "schema": {"const": "katadrive.cli-run-result"},
    "schema_version": {"type": "string", "pattern": "^0\\.1\\.[0-9]+$"},
    "commands": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["id", "argv", "exit_code", "result", "reason", "details"],
        "properties": {
          "id": {"type": "string", "pattern": "^[a-z0-9_-]+$"},
          "argv": {"type": "array", "minItems": 1, "items": {"type": "string"}},
          "exit_code": {"type": ["integer", "null"]},
          "result": {"enum": ["passed", "failed", "not_run", "error", "timeout"]},
          "reason": {"type": ["string", "null"]},
          "details": {"type": ["object", "null"]}
        }
      }
    }
  }
}
```

例（`test` で事前確認が `passed`，テストが `timeout`．終了コード5．値は説明用の架空のもの）．`evidence` を除く全体が，同じ結果になった別の実行と同じバイト列になる:

```json
{
  "schema": "katadrive.cli-envelope",
  "schema_version": "0.1.0",
  "command": "test",
  "arguments": [],
  "katadrive_version": "0.1.0",
  "status": "incomplete",
  "exit_code": 5,
  "config": {"path": "katadrive.toml", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "config_version": "0.1.0", "configuration": "host"},
  "source": {"commit": "0000000000000000000000000000000000000000", "dirty": false},
  "network_allowed": false,
  "tools": [{"name": "cargo", "version": "1.97.1"}],
  "summary": {"passed": 1, "failed": 0, "timeout": 1, "error": 0, "not_run": 0},
  "result": {
    "schema": "katadrive.cli-run-result",
    "schema_version": "0.1.0",
    "commands": [
      {"id": "cargo-locked-check", "argv": ["cargo", "--offline", "--locked", "metadata", "--format-version", "1"], "exit_code": 0, "result": "passed", "reason": null, "details": null},
      {"id": "cargo-test", "argv": ["cargo", "--offline", "--locked", "test", "--workspace"], "exit_code": null, "result": "timeout", "reason": "exceeded timeout_seconds", "details": null}
    ]
  },
  "outputs": [],
  "evidence": "target/katadrive/evidence/2026-12-07-test-host.evidence.json",
  "diagnostics": [
    {"code": "run.timeout", "severity": "error", "source": "cli", "message": "command cargo-test did not finish within timeout_seconds"}
  ]
}
```

## 7. 禁止事項（書き込み・ネットワーク・外部ツール・未対応機能）

### 7.1 書き込み

| ID | 規則 |
|---|---|
| W-1 | 各コマンドは§3の表の「書き込み」の場所だけに書く．暗黙の書き込み（設定・ソース・ドキュメントの自動修正，キャッシュの作業ツリーへの保存）をしない |
| W-2 | 検査系コマンド（`check`，`generate --check`，`export --check`）は何も書かない．ワークスペース・`[output].dir`・`[generate].out_dir` を変えない．一時ファイルが必要ならOSの一時ディレクトリに作り，終了時に削除する．証跡が必要なら利用者が `--evidence-out` で場所を明示する．`check` が呼ぶグラフ抽出も同じ制約を受ける．ADR-0011（E11-02）が採った方式（手書きメタデータ，`cargo metadata --format-version 1 --no-deps`，`syn` による構文解析）はビルドを伴わず，`cargo metadata --no-deps` が `target/` にも `Cargo.lock` にも書かないことを確かめた（ADR-0013 C-5）．抽出器の実装（E11-04，E11-07）で書き込みがないことを確かめる（ADR-0013 仮定．成り立たない場合はADR-0013の見直しの条件(e)） |
| W-3 | ソース，`Cargo.toml`，`Cargo.lock`，`katadrive.toml`，要求文書，`rust-toolchain.toml`，`.cargo/` を変更しない．Gitの状態（HEAD，インデックス，作業ツリーのファイル，ref，stash，設定）を変えない．コミット・チェックアウト・stashをしない |
| W-4 | ファイルは一時ファイルに書いてから置き換える（原子的な置換）．失敗した実行は作りかけのファイルを残さず，前の内容を保つ |
| W-5 | `generate` は来歴（E13-01の来歴ヘッダ）のないファイルを上書き・削除しない（終了コード2，`write.refused_overwrite`）．`init` は既存ファイルを上書きしない |
| W-6 | ワークスペースのルートの外へは書かない（`--out`・`--evidence-out` で明示した場合も含む．終了コード2，`write.outside_workspace`）．例外はOSの一時ディレクトリ |
| W-7 | `[output].dir` の既定値 `target/katadrive` は，本リポジトリではルートの `.gitignore` の `/target/`（E04-05）で無視される（ADR-0013 C-5）．利用者のリポジトリで無視されていなければ警告を出す（`output.not_ignored`．E14-03の「作業ツリーに未追跡の変更が残らない」を守るため） |

### 7.2 ネットワーク

| ID | 規則 |
|---|---|
| N-1 | KataDrive自身はネットワークに接続しない（更新確認・利用統計・リモートのスキーマ取得をしない） |
| N-2 | KataDriveが起動するCargoには，(a) 環境変数 `CARGO_NET_OFFLINE=true`（利用者の環境に別の値があっても上書きする）を設定し，(b) `--offline` と `--locked` をサブコマンド名の前に付ける（`cargo --offline --locked <サブコマンド> …`）．`[[test.commands]]` 等で `argv` の先頭が `cargo` の場合も同じにする．`argv` の2番目が `+<toolchain>` の場合は，フラグをその後ろに足す（`cargo +<toolchain> --offline --locked <サブコマンド> …`）．`+<toolchain>` の前に足すと `no such command: +<toolchain>`（終了コード101）になるためである．Cargo 1.97.1と1.98.0で，組み込みのサブコマンドがこの位置のフラグと (a) の環境変数を受け付けること，および `+<toolchain>` の前後の違いを確かめた（ADR-0013 確認の記録 C-1，C-3） |
| N-2a | 外部サブコマンド（`PATH` 等の `cargo-<名前>` に渡されるもの．`cargo nextest`，`cargo kani`，ツールチェーンに含まれる `cargo clippy`・`cargo fmt` を含む）には，(b) のフラグは引数としても環境変数としても渡らない（ADR-0013 C-3）．このため外部サブコマンドについてKataDriveが保証するのは次の範囲だけである: (1) (a) の環境変数は子プロセスに引き継がれ，その子がCargoを呼び戻す場合にCargoがオフラインで動く（Cargoが `CARGO_NET_OFFLINE` を読むことは組み込みのサブコマンドで確かめた．外部サブコマンドが呼び戻すCargoが環境を引き継ぐかは各ツールの実装による．未確認）．(2) `--locked` の代わりに，事前確認（§5.3）でlockfileが最新であることを確かめ，実行の前後で `Cargo.lock` が変わったら `error`（5）とする．(3) 外部サブコマンド自身の通信はN-4と同じく止められない．外部サブコマンドの側に独自の `--offline`・`--locked` 等の引数があれば，利用者が `argv` に書く（KataDriveはツールごとの引数を足さない） |
| N-3 | `--allow-network` を付けた実行に限り `--offline` を付けず，`CARGO_NET_OFFLINE` も設定しない（利用者の環境の値をそのまま渡す）．`--locked` は付ける．envelopeの `network_allowed` と証跡に記録する．設定ファイル・環境変数では有効にできない（CIが黙ってネットワークを使わないように） |
| N-4 | `cargo` 以外の外部ツールのネットワーク利用はKataDriveでは止められない．`argv` は利用者が明示したものであり，証跡に記録する．KataDriveが既定で起動するツールにネットワークを要するものを含めない |

### 7.3 外部ツール・商用ツール

| ID | 規則 |
|---|---|
| T-1 | `cargo`・`rustc`・`git` 以外の外部ツールは，`[tools]` に宣言され，かつ実行したコマンドがそれを必要とする場合だけ起動する．`[[test.commands]]`・`[[bench.commands]]` の `argv` について，起動の前に次を確かめ，宣言がなければ終了コード3（`tool.not_declared`）とする: (1) 先頭が `cargo` 以外なら，先頭の名前が宣言されていること．(2) 先頭が `cargo` なら，サブコマンド名（`+<toolchain>` と，サブコマンドの前のオプションを除いた最初の引数）を調べ，Cargoの組み込みのサブコマンド（下記）でなければ外部サブコマンドとして `[tools.cargo-<サブコマンド名>]` の宣言を要する（例: `cargo nextest run` は `[tools.cargo-nextest]`．`cargo kani` は `[tools.kani]` で足りる）．ツールチェーンに含まれる `clippy`・`fmt` は宣言を要しない（`rust-toolchain.toml` が選ぶツールチェーンの一部であり，`cargo` と同じ版である）．Cargoの別名（`t`，`b` 等の組み込みの別名，`.cargo/config.toml` の `[alias]`）はKataDriveが展開しないため，組み込みとして扱わず宣言を求める．`argv` には正式なサブコマンド名を書く |
| T-1a | T-1(2)の組み込みのサブコマンドは，Cargo 1.97.1の `cargo --list` に出る名前から，`cargo-<名前>` の実行ファイルに渡されるものと別名を除いた次の一覧とする: `add`，`bench`，`build`，`check`，`clean`，`config`，`doc`，`fetch`，`fix`，`generate-lockfile`，`help`，`info`，`init`，`install`，`locate-project`，`login`，`logout`，`metadata`，`new`，`owner`，`package`，`pkgid`，`publish`，`remove`，`report`，`run`，`rustc`，`rustdoc`，`search`，`test`，`tree`，`uninstall`，`update`，`vendor`，`verify-project`，`version`，`yank`（ADR-0013 C-3）．固定のツールチェーン（ADR-0006）を上げる担当Issueが一覧を見直し，契約の版を上げる |
| T-2 | ツールを自動で導入・更新しない（`cargo install`，`rustup component add`，`rustup toolchain install`，パッケージマネージャの呼出しをしない）．不足時は終了コード3と導入手順をstderrに出す |
| T-3 | 商用ツール（商用の要求管理・モデリング・AUTOSARツール，商用コンパイラ等）を暗黙に起動しない．起動するのは，`[tools]` に宣言され，対応するコマンド（例: P2の `export --target autosar`）を利用者が明示的に実行した場合だけである．購入・ライセンスの判断はオーナーの承認事項（`AGENTS.md` §2） |
| T-4 | 使った外部ツールの名前と版を，envelopeの `tools` と証跡に記録する（`EVD-01`，`OPS-01`） |

### 7.4 未対応機能

| ID | 規則 |
|---|---|
| U-1 | 契約にあるが実装していない・ゲートを通過していないコマンド・ターゲット・オプションは終了コード4（`unsupported.*`）で明示的に失敗する．何もせずに0を返さない |
| U-2 | 契約にないコマンド・オプション・設定キーは終了コード2．黙って無視しない |
| U-3 | 一部の検査・テストを実行できなかった場合は，それを `not_run` として記録し，終了コード0を返さない（§5.2） |
| U-4 | 影響分析で解析できなかった範囲は `unknown` として結果に含め，「影響なし」として扱わない（`IMP-02`） |

## 8. 既存Cargoコマンドとの併用

KataDriveは既存のCargoのワークフローに足す道具であり，置き換えない．次の規則により，`cargo build`・`cargo test`・`cargo clippy` 等をKataDriveの有無にかかわらず従来どおり使える．

| ID | 規則 | 併用への効果 |
|---|---|---|
| CG-1 | 実行ファイル名を `katadrive` とし，`cargo-*` の名前で初版を配布しない．Cargoの組み込みコマンド名（`build`，`test`，`check` 等）を上書きしない | `cargo check` と `katadrive check` は別の名前空間であり，衝突しない |
| CG-2 | `Cargo.toml`・`Cargo.lock`・`.cargo/config.toml`・`rust-toolchain.toml` を変更しない（W-3）．ターゲット側のcrateに依存・feature・ビルドスクリプトを足すことを求めない（ADR-0007 HO-1〜HO-5） | `katadrive.toml` を削除すれば導入前の状態に戻る（撤去工数の測定はE19-05） |
| CG-3 | `test`・`verify`・`bench` が起動するCargoには，§7.2 N-2の `--offline`・`--locked` と環境変数 `CARGO_NET_OFFLINE=true` 以外のフラグ・環境変数を足さない．`CARGO_TARGET_DIR` を変えないため，`target/` のビルドキャッシュを利用者の `cargo test` と共有する．KataDrive自身のファイルは `target/katadrive/`（Cargoが使わないサブディレクトリ）に置く | 同じコミットで `cargo test` と `katadrive test` を交互に実行しても再ビルドを強制しない（見込み．実装後に確認） |
| CG-4 | 起動した子プロセスのコマンド行（`argv`）を `info` ログと証跡に記録し，`--dry-run` で実行前に表示する | 利用者は同じコマンドを直接実行して結果を比べられる．E14-04の「各ツールを直接実行する方法の併記」の基礎 |
| CG-5 | `CARGO` 環境変数があればそのCargoを，なければ `PATH` 上の `cargo` を使う．KataDriveは `+toolchain` を付けないため，`rust-toolchain.toml` が選ぶツールチェーン（ADR-0006）がそのまま使われる．利用者が `argv` に書いた `+<toolchain>` は消さずに渡し，フラグをその後ろに足す（§7.2 N-2）．`+<toolchain>` はrustupの代理の実行ファイルが解釈するため，`CARGO` がrustupを介さないCargoを指す場合は失敗すると見込む（推測．確かめていない）．その場合も事前確認（§5.3）が同じ指定で失敗するため終了コード2になり，テストの失敗（1）とは混ざらない | `cargo` を直接実行した場合と同じツールチェーンになる |
| CG-6 | 子プロセスには利用者の環境変数をそのまま渡し，ビルドに影響する既知の変数（`RUSTFLAGS`，`RUSTDOCFLAGS`，`CARGO_BUILD_TARGET`，`CARGO_TARGET_DIR`，`CARGO_PROFILE_*`）の値を証跡に記録する．KataDrive自身の挙動は環境変数で変えない | 直接実行との差が環境変数による場合に追える |
| CG-7 | ワークスペースの情報は `cargo metadata --format-version 1` で得る．Cargoをライブラリとして組み込まない（Cargoの文書が推奨する方法．ADR-0013 文脈）．`--no-deps` の有無は用途で分ける: (a) グラフ抽出（`check`・`graph`・`impact`・`generate`．ADR-0011 決定1），`workspace.members` の照合，`init` は `--no-deps` を付ける（ワークスペースのパッケージ・feature・ターゲットだけを読み，依存を解決しない）．(b) `test`・`verify`・`bench` の事前確認（§5.3）は `--no-deps` を付けない（依存の解決とlockfileの一致を確かめるのが目的のため）．どちらにもN-2の `--offline --locked` を付けるため，`Cargo.lock` を書かない（ADR-0013 C-5） | 利用者のCargoと同じ解釈でパッケージ・featureを読む |
| CG-8 | Cargoのロックはそれを起動した子プロセスの間だけ保持される（Cargoの規則）．KataDriveは子プロセスの外でCargoのロックを取らない | `katadrive test` の実行中に別端末で `cargo build` を実行しても，Cargoの通常の待ち合わせになる |
| CG-9 | `cargo test` の終了コード（101）はKataDriveの終了コード1に写す（§5.3）．KataDriveの終了コードを `cargo` の終了コードとして返さない | CIスクリプトは0/1/2/3/4/5だけを扱えばよい |

## 9. 契約の版管理

- 本契約の版（`contract_version`）は `MAJOR.MINOR.PATCH`．初版は `0.1.0`．envelopeの `schema_version` と設定の `config_version` は，それぞれの形式の版であり，契約の版とは別に上げる（ADR-0007 決定5）．
- 互換性のない変更（終了コードの意味の変更，envelopeの必須項目の削除・型の変更，設定キーの削除・意味の変更，既定値の変更，コマンド・オプションの削除）は，版0の間は `MINOR`，`1.0.0` 以降は `MAJOR` を上げる．終了コードの意味の変更は新しいADRを要する．
- 互換性のある変更（コマンド・オプション・任意の設定キー・診断コード・envelopeの任意項目の追加，P1・P2のコマンドの実装による終了コード4の解消）は `MINOR`（版0の間は `PATCH` でもよい）を上げ，本書の変更履歴に書く．
- 読み手は知らない `MAJOR`（版0では `0.y`）のenvelope・設定を拒否する（ADR-0007 決定5(3)）．
- 実装Issueが本書を変える場合は，PRで変更箇所と版を示す．同じ節を複数のIssueが同時に変えない（`AGENTS.md` §6）．

## 10. 実装Issueへの申し送り

| Issue | 本書のうち実装・検査するもの |
|---|---|
| E14-02 | §1，§2，§4（読み込み・検証），§5（101の前提となる `panic = "unwind"` を含む），§6（envelope・版の文書・ログのヘッダ・ログ分離・スキーマ検証．`check`・`graph` の証跡の§6.7 EV-1〜EV-3），§3.1，§3.2，§7（W-1〜W-7，N-1〜N-3，T-1〜T-2，U-1〜U-2），§8 CG-1，CG-5，CG-7 |
| E14-03 | §3.3〜§3.5，§6.7（`katadrive.cli-run-result`，証跡の写像，EV-5のCIでの保存期間と `site: ci` の書き方，`network_allowed` 等の欄を `evidence-v0` に足す版上げの提案），§5.3（事前確認と `Cargo.lock` の変更の検出），N-2・N-2a（`+<toolchain>` の位置，外部サブコマンド），T-1・T-1a（`cargo` の外部サブコマンドの宣言），W-3（base/headの取り出しでGitの状態を変えない），W-7，§8 CG-3，CG-4，CG-6，CG-9 |
| E14-04 | §3.6，§3.7，T-2（Kani未導入で終了コード3と導入手順），§5.2（タイムアウトを `passed` にしない） |
| E16-05，E17-03，E21-03，E18-06 | §3.8〜§3.11，U-1 |
| （E23-03との照合） | E23-03はマージ済み．初版で申し送った欄のうち，`argv`（`commands[].cmd` の文字列），終了コード（`commands[].exit_code`），`timeout`／`error`／`not_run`（`commands[].result` と `reason`・`timeout_s`），ツール版（`tools`）は `evidence-v0` 0.1にある．`network_allowed`・環境変数・`config_version` の欄はなく，§6.7の写像の最終行のとおり `notes` で代替し，欄の追加はE14-03が提案する |

## 変更履歴

| 日付 | 契約版 | 変更 | Issue |
|---|---|---|---|
| 2026-12-07 | 0.1.0 | 初版 | E14-01 |
| 2026-12-07 | 0.1.0 | 独立レビューの指摘を反映（外部サブコマンドのオフライン（N-2，N-2a，CG-3），`+<toolchain>` の位置，T-1の外部サブコマンド，版の文書とログのヘッダの `schema`（§6.6），§3.1〜§3.5の終了コード4，条件付き必須の明確化，W-2の前提，101の前提）．未公開のため版は上げない | E14-01 |
| 2026-12-07 | 0.1.0 | 2回目の独立レビューの指摘を反映（O-4と証跡の矛盾の解消: `test`・`verify`・`bench` の `result` を `katadrive.cli-run-result` に変え，証跡を `evidence` で指す（§6.7）．ADR-0012に合わせて `requirements.format` を削除し例を `requirements/lighting.yaml` に変更．ADR-0011に合わせた `cargo metadata --no-deps` の使い分け（CG-7）．W-7の `.gitignore` の現状．証跡の命名・置き場所・CIでの保存（EV-1〜EV-5）と `evidence-v0` との照合）．未公開のため版は上げない | E14-01 |
