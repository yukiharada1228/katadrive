# ADR-0005: ワークスペース構成と抽象化導入ゲート

## ステータス

提案

- 日付: 2026-12-07
- Issue: E04-02（#51）
- 要求ID: ABS-01，ARCH-01，NG-04，NG-05（関連: CORE-01，CORE-04，ARCH-02，OPS-01，EVAL-01）

## 文脈

- 事実: 仕様書v0.2§3は構成案として `crates/` 7項目（domain-core，workflow，ports，ffi，platform-host，platform-mcu，platform-autosar）と `tools/` 7項目（graph，impact，generate，cli，trace，verify，bindings）を挙げ，同じ節で「初期は domain-core・host・最小グラフ/impact・例題を優先し，不要なcrateは作らない」「独自マクロ，ワークフローDSL，汎用Effectシステムは比較実験で価値が確認できるまで導入しない」「ホスト向けグラフ・CLI・生成器をターゲットの依存グラフから完全に分離する」と定める．§20.3は，通常Rustと既存ツールで同等の成果が得られる場合は独自APIを削減すると定める．§1の非目標は汎用DIコンテナ（NG-04）と独自言語処理系（NG-05）を含む．
- 事実: [ADR-0002](0002-differentiation-and-reuse.md)（E02-05）と [`build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2は，ドメインコア補助crate（F-01，`crates/domain-core` の補助API），型付き合成・独自マクロ・ワークフローDSL・汎用Effect（F-03），Typestate補助（F-05），汎用Port crate（F-06），汎用FFIフレームワーク（F-29），汎用DIコンテナ（F-41）を不採用とし，ドメインコードと出力Portは例題のコードとして通常のRustで書くとした．同文書§7はE04-02に「`domain-core`・`workflow`・`ports` は作らない」ことを初期構成の案として使うよう求めている．
- 事実: [ADR-0004](0004-architecture-and-dependency-rules.md)（E04-01）は6つの層（`domain`，`application`，`adapter`，`composition`，`host-tool`，`test-support`）と，各crateの `Cargo.toml` の `[package.metadata.katadrive]` に `layer` と `target` を宣言する方式，禁止依存の規則DR-00〜DR-10を定めた．パスの規約（ホストツールは `tools/`，例題のcrateは `examples/<例題名>/`）と層の宣言方式の最終決定，`domain` と `application` を1つのcrateにまとめる選択肢（同§8）の判断をE04-02またはE07-05に委ねた．
- 事実: 計画マニフェストの後続IssueのDeliverablesは，仕様書§3の名前でパスを書いている．`crates/domain-core`（E07-02，E07-03，E07-04，E08-02，E08-03，E09-01，E11-06，E24-01，E24-03），`crates/domain-core または crates/ports（ADRに従う）`（E09-02），`crates/platform-host`（E09-04，E15-01，E15-02，E15-03），`crates/ffi`（E15-03，E16-02，E16-03，E16-07），`crates/platform-mcu`（E17-01），`examples/cabin-lighting`（E09-04，E21-02），`tools/graph`・`tools/impact`・`tools/generate`・`tools/trace`・`tools/cli`・`tools/harness`（E11系，E12系，E13系，E23系，E14系，E05-01）．
- 事実: E07-05（M2ゲート）のScopeは，追加要素（型補助・合成補助・Port契約・Typestate適用）をBと比較し（記述量，Welcomeモード追加時の変更箇所，compile-failで検出できる誤りの種類），「抽象化導入ゲート（E04-02）による判定」を行うとする．E04-05は本ADRに従ってワークスペースの骨格（空crate）を作る．
- 事実: Cargoは，複数のパッケージが同じ依存を使うとき，同時にビルドする範囲で有効なfeatureの和集合でその依存をビルドする（feature unification）．このためfeatureは追加的（additive）であるべきとされ，`no_std` featureではなく `std` featureを定義する書き方が推奨されている．resolver 2以降では，dev-dependenciesのfeatureは，それを必要とするターゲット（テスト等）をビルドするときだけ有効になる（Cargo Book「Features」，https://doc.rust-lang.org/cargo/reference/features.html ，確認日: 2026-12-07．取得ツールの要約で確認）．
- 事実（机上実験，2026-12-07．下記「確認の記録」）: 本ADRの構成に沿った仮のワークスペースで，(1) ホストツールとターゲット側のcrateを1回の `cargo build -p … -p …` で同時にビルドすると，ホストツールが有効にした共有依存の `std` featureがドメイン側にも及んだ（共有依存は `feature="std"` 付きで1回だけコンパイルされた）．ドメイン単独の `-p` ビルドでは及ばなかった．(2) `cargo build --workspace --target thumbv7em-none-eabihf` は，ホスト用の `bin` が `std` を要求するため失敗した．(3) 分離の検査HS-1〜HS-4と抽象化の検知GT-*は，`cargo metadata`・`cargo tree`・正規表現の照合で，負例5件をすべて検出した．
- 推測: 基準がなければ，「将来の例題でも使える」という理由で汎用crate・マクロ・trait階層が増える（Issueの背景）．逆に，比較の証拠を毎回求めると手間が増え，ゲートが形骸化する（Issueのリスク）．検知を機械化し，証拠の様式を固定し，期限付きで削除を判定すれば，形骸化を抑えられる見込みである（未検証．E07-05で最初に使う）．
- 未確認: E04-06（ホストツールの内部構成．ADR-0007）は本ADRと並行して進んでおり，ホストツールの内部の分割は本ADRでは決めない．crate名の公開上の重複（E27-03）は未調査であり，本ADRのcrateはすべて公開しない（`publish = false`）前提で名前を付ける．

## 決定

### 1. ワークスペースの形

- リポジトリのルートに1つのCargoワークスペース（仮想マニフェスト．ルートはパッケージを持たない）を置く．`resolver = "3"`，`[workspace.package]` で `edition = "2024"`，`rust-version = "1.97"`（[ADR-0006](0006-toolchain-and-target.md) の版に合わせる），`license = "Apache-2.0"`（`LICENSE`），`publish = false` を共有する．ツールチェーンは既存の `rust-toolchain.toml`（ADR-0006）を使う．
- `members` はglobではなく，crateのパスを1行ずつ列挙する．crateの追加が必ずルートの `Cargo.toml` の差分として現れ，§8のゲートの検知（GT-crate）とレビューの対象になるようにするためである．
- 比較実験のベースライン（`benchmarks/`．A: C，B: 通常のRust，D: 状態機械OSS）はKataDriveのワークスペースに入れない．ルートの `workspace.exclude` に `benchmarks` を入れ，Rustのベースラインはそれぞれ自分の `Cargo.toml` に空の `[workspace]` を持つ独立したワークスペースとする．理由: ベースラインはADR-0004の層の規則に従わなくてよく（`overview.md` §1），ベースラインDの依存（statig等）をKataDriveの `Cargo.lock` とfeature解決に入れないため．ツールチェーンはルートの `rust-toolchain.toml` が下位ディレクトリにも効くため共通になる（確認の記録）．
- ターゲット向けのビルドは必ず `-p` でターゲット側のcrateを指定し，`--workspace --target <MCUターゲット>` を使わない（§5のHS-5）．

### 2. 初期crate集合

E04-05が骨格（空crate）を作り，各IssueがDeliverablesに従って中身を書く．初期に作るのは次の6つだけとする．すべて `publish = false`．

| # | パス | パッケージ名 | `layer` | `target` | 存在理由 | 対応要求ID | 中身を書くIssue |
|---|---|---|---|---|---|---|---|
| C1 | `examples/cabin-lighting/domain/` | `kd-lighting-domain` | `domain` | `any` | 照明例題の判断関数（`decide`）と状態・イベント・判断・値型・不変条件を置く．no_std・I/Oなしで，ホストとMCUの両方でビルドする．禁止依存の検査（ADR-0004 DR-01〜DR-05）の主な対象になる | CORE-01，CORE-02，CORE-03，CORE-04，CORE-05，ARCH-01，LGT-001〜LGT-005 | E07-02，E07-03，E07-04，E08-02，E08-03，E09-01，E11-06（遷移の宣言），E24-01，E24-03（`#[cfg(kani)]` のハーネス） |
| C2 | `examples/cabin-lighting/app/` | `kd-lighting-app` | `application` | `any` | 1イベントの処理手順，出力Port（applicationが所有する通常の `trait`），期限監視のロジック（時刻は引数）を置く．C1と別crateにすることで「ドメインがPortと処理手順を参照しない」ことをCargoの依存（ADR-0004 DR-01）で検査できる | ARCH-02，CORE-04，ARCH-01 | E09-02 |
| C3 | `examples/cabin-lighting/host/` | `kd-lighting-host` | `composition` | `host` | ホストの実行単位．ホスト用のアダプタ（入力の受信，仮想時計，判断と指令の記録，シナリオ再生，障害注入，ログ再生）をモジュールとして持ち，`main` でC2・C1に接続する | ARCH-02，CORE-04，SIM-01，SIM-02，LGT-006 | E09-04，E15-01，E15-02，E15-03 |
| C4 | `tools/graph/` | `kd-graph` | `host-tool` | `host` | 意味的依存グラフのコア（正規化・決定的シリアライズ・整合性検証）と抽出器．ADR-0002の自作F-10，F-11 | GRF-01，GRF-02 | E11-03，E11-04，E11-05，E11-07 |
| C5 | `tools/impact/` | `kd-impact` | `host-tool` | `host` | 差分・影響伝播・根拠経路・再検証計画．ADR-0002の自作F-13．C4のライブラリに依存する | IMP-01，IMP-02 | E12-03，E12-04 |
| C6 | `tools/harness/` | `kd-harness` | `host-tool` | `host` | 言語非依存の共通テストハーネス（C・Rustの実装を同じ入力列で実行し差分を報告）．比較実験と差分テストの前提で，ターゲット側のcrateにCargoで依存せず，実装を外部のプロセスまたはC ABI経由で呼ぶ | EXP-01，VFY-01，LGT-006 | E05-01，E16-04 |

- C1とC2を分けるのは検査のためであり（C2の存在理由），1つにまとめる選択肢（ADR-0004 §8）は保留する．E07-05で，分割による記述・ビルドの手間が分割で得た検出（C1からPortへの参照を依存の段階で拒否できること）を上回ると判断した場合は，C2をC1のモジュールに統合する（§8.7のD-1）．
- C3は，ホスト用のアダプタを別のcrate（`adapter` 層）に分けず，Composition rootのcrateのモジュールとして置く．アダプタを使う実行単位がホストに1つしかないためである．ホストのアダプタを2つ目の実行単位（例: テスト専用の実行器）から使う必要が出た場合に，`examples/cabin-lighting/adapter-host/`（`kd-lighting-adapter-host`，`adapter`，`host`）へ分ける．分割は§8のゲートの「計画済み」として扱う（§3の表に名前を予約する）．
- ホストツールの内部の構成（ライブラリとコマンドの分け方，IRの所有）はE04-06（ADR-0007）が決める．本ADRはC4〜C6がcrateとして存在することと，ターゲット側との分離（§5）だけを決める．

### 3. 後回しにするcrate（名前を予約し，担当Issueで作る）

次のcrateは，担当Issueに着手した時点で作る．ここに名前と層を予約したので，作るときは§8のゲートの証拠を省略し，PRに存在理由と要求IDを書くだけでよい（§8.2の「計画済み」）．それ以前に作らない．

| パス | パッケージ名 | `layer` | `target` | 作る契機（Issue） | 対応要求ID | 備考 |
|---|---|---|---|---|---|---|
| `examples/cabin-lighting/ffi/` | `kd-lighting-ffi` | `composition` | `any` | E16-01（C ABI契約）の後，E16-02 | INT-01，INT-02，INT-03，AG-02 | C ABI境界の変換・検査と，Cの既存ビルドがリンクする静的ライブラリの入口．誰もCargoで依存しないため，初期は境界（`adapter` 相当）と入口（`composition`）を1つのcrateにする．`extern "C"`・`unsafe` はこのcrateに閉じる（ADR-0004 DR-05）．境界を別の実行単位（MCU）からも使う場合は `adapter` のcrateへ分ける |
| `examples/cabin-lighting/mcu/` | `kd-lighting-mcu` | `composition` | `mcu` | E17-01 | CORE-01，RT-03，ARCH-02 | MCUの実行単位．embedded-hal・Embassy/RTICのアダプタをモジュールとして持つ（ADR-0004 §6） |
| `examples/cabin-lighting/adapter-host/` | `kd-lighting-adapter-host` | `adapter` | `host` | §2のC3の分割条件が成立したとき | SIM-01，ARCH-02 | 分割しなければ作らない |
| `tools/generate/` | `kd-generate` | `host-tool` | `host` | E13-01 | GEN-01，EVD-01 | ADR-0002の自作F-16 |
| `tools/trace/` | `kd-trace` | `host-tool` | `host` | E23-02 | VFY-02 | 要求追跡そのものはStrictDoc等を再利用する（ADR-0002 決定3）．このcrateは検査と取り込みだけ |
| `tools/cli/` | `kd-cli` | `host-tool` | `host` | E14-02 | CLI-01 | 実行ファイル名（例: `katadrive`）はCLI契約（E14-01）で決め，`[[bin]] name` で与える |

Cのソース（C shim，mock RTE，Cホストのテスト）はCargoのcrateではないため本表に含めない．置き場所はADR-0004 DR-10の暫定パスとE16系・E18系の決定に従う．

作らないもの（ゲートを通らない限り作らない）:

| 仕様書§3の項目 | 判断 | 根拠 |
|---|---|---|
| `crates/domain-core`（汎用の型・純粋関数の補助API） | 作らない．照明例題のドメインコードはC1に置く | ADR-0002 F-01，ABS-01 |
| `crates/workflow` | 作らない | ADR-0002 F-03，ABS-01 |
| `crates/ports` | 作らない．出力PortはC2の通常の `trait` | ADR-0002 F-06，NG-04 |
| `crates/ffi`（汎用FFIフレームワーク） | 作らない．例題の境界は `kd-lighting-ffi` | ADR-0002 F-29 |
| `crates/platform-host` | 独立のcrateにしない．C3のモジュール | 本ADR §2 |
| `crates/platform-mcu` | 独立のcrateにしない．`kd-lighting-mcu` | 本ADR §3 |
| `crates/platform-autosar` | 作らない．AUTOSAR Classicとの接続はC shim（Cのソース）と `kd-lighting-ffi` で行う | 仕様書§6，ADR-0004 §6 |
| `tools/verify` | 作らない．Kaniのハーネスは `kd-lighting-domain` の `#[cfg(kani)]` に置き（ADR-0004 §3），Kani等の呼出しは `kd-cli`（E14-04）が既存ツールを呼ぶ | ADR-0002 F-35（接続） |
| `tools/bindings` | 作らない．C ABIの対応表・ヘッダの生成（GEN-03）は `kd-generate`（E16-05）で行う | `build-reuse-integrate.md` §7 |
| 汎用DIコンテナ，サービスロケータ，登録・解決の仕組み | 作らない．Composition rootで手で接続する | NG-04，ADR-0002 F-41 |
| 独自の言語・DSLの処理系（遷移表DSL，ワークフローDSL，独自の属性言語の意味論） | 作らない．遷移メタデータ（E11-06）は属性・コメント・データファイルの宣言にとどめる | NG-05，ADR-0002 F-03，F-40 |

### 4. 計画マニフェストのパスとの対応

マニフェストと後続IssueのDeliverablesは仕様書§3の名前でパスを書いている．本ADRの決定後は次の表で読み替える．マニフェストの書き換えは本Issueの範囲外であり（AGENTS.md §3），E00系のIssueに提案する（「影響」）．

| マニフェスト上のパス・名前 | 本ADRでのパス（パッケージ） | 該当Issue |
|---|---|---|
| `crates/domain-core/src/`，`crates/domain-core`（該当箇所・設定型・宣言・採用した方式），`crates/domain-core/src/decide.rs` | `examples/cabin-lighting/domain/src/`（`kd-lighting-domain`） | E07-02，E07-03，E07-04，E08-02，E08-03，E09-01，E11-06 |
| `crates/domain-core/tests/`，`crates/domain-core/tests/compile_fail/` | `examples/cabin-lighting/domain/tests/`，同 `tests/compile_fail/` | E07-02，E08-03，E24-01 |
| `crates/domain-core/kani/ または tools/verify/harnesses/` | `examples/cabin-lighting/domain/src/` 内の `#[cfg(kani)]` モジュール | E24-03 |
| `crates/domain-core または crates/ports（ADRに従う）` | `examples/cabin-lighting/app/`（`kd-lighting-app`） | E09-02 |
| `crates/platform-host`，`examples/cabin-lighting（host実行）` | `examples/cabin-lighting/host/`（`kd-lighting-host`） | E09-04，E15-01，E15-02，E15-03 |
| `crates/ffi/`，`crates/ffi（記録フック・静的アサーション・更新）` | `examples/cabin-lighting/ffi/`（`kd-lighting-ffi`） | E15-03，E16-02，E16-03，E16-07 |
| `crates/platform-mcu/` | `examples/cabin-lighting/mcu/`（`kd-lighting-mcu`） | E17-01 |
| E09-03・E10-01の受入条件の「domain-core」「shell」「platform crate」 | それぞれ `kd-lighting-domain`，`kd-lighting-app`，`kd-lighting-host`（と作成後の `kd-lighting-mcu`） | E09-03，E10-01 |
| `tools/graph/`，`tools/impact/`，`tools/harness/`，`tools/generate/`，`tools/trace/`，`tools/cli/` | 同じパス（§2，§3のパッケージ名） | 各Issue |
| `examples/cabin-lighting/README.md` | 同じパス（例題のディレクトリの説明．Cargoのパッケージではない） | E21-02 |

ルートが仮想マニフェストのため，`examples/` はCargoの「examplesターゲット」の自動検出の対象にならない（ルートにパッケージがないため）．

### 5. ホストツールとターゲットの依存グラフの分離

ADR-0004 DR-08を，次の検査HS-1〜HS-5に具体化する．「ターゲット側のcrate」は `layer` が `domain`・`application`・`adapter`・`composition` のcrate，「ホストツール」は `layer = "host-tool"` のcrateと `tools/` 配下のパッケージ（宣言の誤りに備えて両方で判定する）を指す．検査の実装とCIへの組み込みはE09-03（受入条件「ホストツールcrateをターゲットcrateの依存に加える負例でCIが失敗する」），依存一覧の証跡の保存はE10-01が行う．

| ID | 検査の内容（違反の条件） | 検査方法（実行するコマンド） | ADR-0004との関係 |
|---|---|---|---|
| HS-1 | `host-tool` 以外のcrateが，ホストツールに依存する（`dependencies`・`build-dependencies`・`dev-dependencies` のすべて．`optional` を含む） | `cargo metadata --format-version 1 --no-deps --locked` の `packages[].dependencies[]` を，ホストツールの名前の集合と照合する | DR-08(a)と同じ |
| HS-2 | ホストツールが，ターゲット側のcrateにCargoで依存する（全種別） | 同上 | ADR-0004 §1（ホストツールはソースをファイルとして読む）を検査可能にしたもの |
| HS-3 | `target` が `any` または `mcu` のターゲット側のcrateについて，MCUターゲット向けに解決した依存木にホストツールが現れる | `cargo tree -p <crate> --target thumbv7em-none-eabihf -e normal,build --prefix none --format "{p}" --locked` の各行のパッケージ名をホストツールの集合と照合する | DR-08(b)を `mcu` のComposition rootから `any` のcrateにも広げた |
| HS-4 | 同じ対象について，MCUターゲット向けの依存木で `std` または `alloc` のfeatureが有効になっている | `cargo tree -p <crate> --target thumbv7em-none-eabihf -e features --prefix none --locked` の出力に `feature "std"` または `feature "alloc"` が現れる | DR-04(c)（自分のfeature）を依存のfeatureに広げた．CORE-01 |
| HS-5 | ターゲット向けのビルド・テストのコマンドが `--workspace` とMCUターゲットを同時に指定している | CIのワークフローファイルとスクリプトの照合（`--workspace` と `--target thumbv7em` が同じコマンド行にある） | feature unification（文脈）により，ホストツールのfeatureがターゲット側の成果物に混ざるのを防ぐ運用規則 |

- ターゲット向けの成果物は `cargo build -p kd-lighting-domain -p kd-lighting-app --target thumbv7em-none-eabihf`（作成後は `-p kd-lighting-mcu`，`-p kd-lighting-ffi` を加える）で作る．ホストの検査（`cargo test --workspace` 等）はワークスペース全体を対象にしてよい．
- 例外は認めない．ホストツールがターゲット側の型を使いたい場合は，ソースをファイルとして読む（E11系の抽出器）か，データ（JSON等のスキーマ）を介する．
- 机上実験で，HS-1〜HS-4は正例で違反0件，負例（ドメインがホストツールに依存，applicationがホストツールにdev依存，ホストツールがドメインに依存，ドメインが依存の `std` featureを有効化）でそれぞれ違反を検出した（確認の記録）．HS-5は照合の対象（CI設定）がまだないため試していない．

### 6. 命名規則

- パッケージ名は英小文字とハイフンで，接頭辞 `kd-` を付ける．例題のcrateは `kd-<例題の短い名前>-<役割>`（照明例題の短い名前は要求ID・要求仕様に合わせて `lighting`），ホストツールは `kd-<ツール名>` とし，ディレクトリ名と役割名・ツール名を一致させる．例題のディレクトリは `examples/<例題名>/<役割>/`（照明例題は `examples/cabin-lighting/`），ホストツールは `tools/<ツール名>/` とする．
- 役割名と層の対応: `domain` → `domain`，`app` → `application`，`adapter-<host|mcu|…>` → `adapter`，`host`・`mcu`・`ffi` → `composition`．層の正はADR-0004 §2の `layer` の宣言であり，名前と宣言が食い違う場合は検査で警告する（E09-03）．
- `kd-` は内部用の接頭辞であり，公開名ではない．crates.io等へ公開する場合の名前はE27-03（名称調査）とリリース（E21-05）で別に決める．CLIの実行ファイル名は `[[bin]] name` で与える（E14-01）．
- crate内の識別子は Rust API Guidelines の命名規約（型・トレイトは `UpperCamelCase`，関数・モジュールは `snake_case`，変換は `as_`/`to_`/`into_` 等）に従う（https://rust-lang.github.io/api-guidelines/naming.html ，確認日: 2026-12-07．本ADRの作成時に本文は再確認していない）．ドメインの型・関数・バリアントの名前は，ユビキタス言語の用語集（E07-01）の英語名を使い，用語集にない名前をドメインの公開APIに足す場合は用語集を先に更新する．
- 接頭辞・接尾辞で層を表す命名（`*-core`，`*-ports`，`*-platform` 等）は使わない．`core` のような汎用の名前は，汎用の補助APIを置く場所と誤解されるため使わない（F-01）．

### 7. feature方針

- `domain`・`application` のcrateは `[features]` を持たない（`default` を含む．ADR-0004 DR-04(c)を全featureに広げる）．車種差分（DDD-02，E07-04）はCargoのfeatureではなく，検証済みの設定値として実行時の引数で渡す．featureで分けるとホストとMCUで判断の分岐が変わり得て，同一入力で同一判断（CORE-04，LGT-006）の比較が弱まるためである．
- `#[cfg(kani)]` は許す（ADR-0004 §3）．`#[cfg(test)]` は `src/` に置かない（同DR-05）．
- ターゲット側のcrateが外部のcrateに依存する場合は `default-features = false` を書き，必要なfeatureだけを列挙する．`std`・`alloc` を有効にしない（HS-4）．
- `composition` のcrateのfeatureは，1つの実行単位の中の構成の切替えに限り，加算的（有効にしても機能を無効にしない）にする．相互に排他的なfeatureを作らない．Cargo Bookが推奨するとおり，featureは追加的であるべきとされるため（文脈）．
- ホストツールのfeatureは，重い依存（パーサ等）を省いたビルドが必要になった場合にだけ作る．作る場合も加算的にする．
- 新しいfeatureの追加は，`domain`・`application` では§8のゲート（G5）の対象とし，それ以外のcrateではPRに理由を書く．ワークスペース全体のfeatureの組合せの検査はE10-01が行う．

### 8. 抽象化導入ゲート

#### 8.1 対象

次のいずれかを導入・拡大する変更は，マージ前に本ゲートを通す．

| ID | 対象 | 機械的な検知（§8.8） |
|---|---|---|
| G1 | §2・§3の表にない新しいワークスペースのcrate（ホストツールを含む） | GT-crate |
| G2 | 独自のマクロ: `macro_rules!` と手続きマクロ（`proc-macro = true` のcrate，`#[proc_macro*]`）．ターゲット側のcrateの `src/` に置くもの全て．ホストツールでは複数のモジュールから使うもの | GT-macro，GT-procmacro |
| G3 | trait階層: ドメイン・applicationでのsupertrait，blanket impl，トレイトオブジェクト（`dyn`），関連型で合成を表すtrait，およびapplicationの出力Port以外のtrait | GT-supertrait，GT-blanket，GT-dyn，GT-trait |
| G4 | 合成・制御の独自の仕組み: ワークフローの合成子，Effectの表現，イベントバス，DIコンテナ・サービスロケータ，型レベルの状態機械の補助（Typestateの汎用部品），独自の属性・宣言の意味論 | レビュー（機械的な検知は困難） |
| G5 | `domain`・`application` のCargo feature | GT-feature |
| G6 | `domain`・`application` の外部依存（ADR-0004 DR-01・DR-02の許可リストへの追加．heapless等） | ADR-0004 DR-01，DR-02 |
| G7 | ビルド時のコード生成（`build.rs`，生成したRustのソースのコミット）でターゲット側のコードを作るもの | GT-build，レビュー |

#### 8.2 対象外と「計画済み」

- 対象外（通常のRust）: `enum`・`struct`・newtypeと `TryFrom`，網羅的 `match`，`Result`/`Option` と `?`，普通の関数とモジュール，`#[derive]` による標準トレイトの実装，ジェネリクスを持つ単一の関数，applicationが所有する出力Port（通常の `trait`．ADR-0004 §1）とアダプタでのその実装，`tests/` 内で1ファイルに閉じた `macro_rules!`（テスト表の展開等）．これらが基準線B（ベースラインBの書き方．`benchmarks/rust/`）である．
- 計画済み: §3の表のcrate，マニフェストのDeliverablesが明示的に求める要素（例: E08-03のTypestate適用，E11-06の遷移メタデータの宣言，E09-01で比べる合成の方式）．これらは導入時にゲートの「記録」（§8.6の様式のうち，存在理由・要求ID・削除条件）だけを書き，証拠（§8.3）と採否の判定はE07-05（ターゲット側）またはE19-08（ホストツール）で行う．計画済みでも判定で採用されなければ削除する（§8.7）．

#### 8.3 必要な証拠

導入を提案する者は，実装の前にPRまたはIssueのコメントで「比較の条件」（E-1〜E-3の対象と測り方）を書き，実装後に結果を同じPRに記録する．比較の条件を後から変えた場合はその旨と理由を書く．

| ID | 証拠 | 内容 |
|---|---|---|
| E-1 | 同じ課題のB版 | 導入する抽象（X）を使わず，§8.2の通常のRustだけで同じ要求・同じテストを満たす版．コミットSHAまたは差分で示す．X版とB版で同じテスト（共通のゴールデン入力列を含む）が通ること |
| E-2 | 強めたB（B+） | Bに既存のLint（Clippy等）・規約・普通の補助関数を足した版で同じ効果が得られるかの検討．得られる場合はB+を基準線にする（ADR-0002の反証条件(b-1)と同じ考え方） |
| E-3 | 便益の測定 | 次の中から事前に選んだ1つ以上について，X・B・B+の値: (a) 記述量（空行・コメントを除く行数．計数方法はE07-05が定める），(b) 変更箇所（Welcomeモード追加等の事前登録した変更タスク（`docs/evaluation-plan.md` T1〜）での変更ファイル数・差分の塊の数），(c) 検出できる誤り（意図的に入れた誤りのうち，コンパイル（compile-failテスト）・テストで検出された種類と数），(d) ホストツールの場合は当該機能のテストの網羅と変更時の差分量 |
| E-4 | 費用の測定 | Xそのものの行数とテスト，ビルド時間の差，ターゲット側の場合はMCU向けのコードサイズの差（性能予算E06-06が凍結されていればその範囲内か），追加した依存とライセンス（AG-03），新しいコンパイルエラーや利用者が読む文書の量 |
| E-5 | 検査への影響 | ADR-0004の規則（DR-00〜DR-10）と本ADR §5の検査に例外が要るか．要る場合はその規則IDと理由（例外が要るXは原則として採用しない） |
| E-6 | 削除手順 | XをB版に戻す手順と，戻したときに変わるファイルの範囲．戻せないXは採用しない |
| E-7 | 非目標との照合 | NG-04（汎用DIコンテナ）・NG-05（独自言語処理系）に当たらないことの説明．`build-reuse-integrate.md` §5の確認表の該当行 |

#### 8.4 判定の基準

- **採用**: 次をすべて満たす．(1) E-3で選んだ指標の少なくとも1つで，XがBとB+の両方より良い（数値で示す）．(2) E-4の費用が予算（ターゲット側はE06-06の性能予算，それ以外は比較の条件に書いた上限）を超えない．(3) E-5で規則の例外が要らない．(4) E-6の削除手順がある．(5) E-7で非目標に当たらない．
- **削除（導入しない）**: XがBまたはB+と同等以下の場合．ABS-01（通常Rustで同等なら独自APIを削減）に従い，同等は削除とする．
- **保留（期限付きの仮採用）**: 比較に必要なデータ（例: 変更タスクの実施）がまだない場合に限る．期限は次のゲート（ターゲット側はE07-05，ホストツールはE19-08）とし，期限までに証拠が揃わなければ削除する．保留は1つのXにつき1回までとする．

#### 8.5 承認者

| 対象 | 証拠の確認（レビュー担当） | 承認者 |
|---|---|---|
| G1（新しいcrate），G4（合成・制御の仕組み），G6（ターゲット側の外部依存），ターゲット側のG2・G3・G7 | 実装担当と別の担当（人間または別のエージェント）が，§8.3の各証拠と§8.4の基準を1項目ずつ判定する | プロジェクトオーナー．承認をPRのコメントに記録する |
| G5（domain・applicationのfeature） | 同上 | プロジェクトオーナー |
| ホストツールの内部だけに閉じるG2・G3 | 同上 | レビュー担当（オーナーの承認は不要．記録は同じ様式で残す） |
| 計画済み（§8.2）の導入時の記録 | レビュー担当が記録の有無を確認する | 判定はE07-05・E19-08で，その時点の承認者に従う |

実装担当は自分の提案を承認しない．エージェントが提案・レビューした場合も，オーナーの承認が要る対象はオーナーの明示の承認なしにマージしない．

#### 8.6 レビューの手順と記録の様式

1. 提案者は，実装前に比較の条件（E-1〜E-3の対象と指標，E-4の上限）をPRの下書きまたはIssueのコメントに書く．
2. 提案者はX版とB版（必要ならB+版）を作り，同じテストを実行して結果を記録する．
3. レビュー担当は，PR本文の「抽象化導入ゲート記録（ADR-0005）」の節を1項目ずつ判定し，根拠（実行したコマンド・結果・証拠パス）を書く．未実行の比較を満たしたと書かない．
4. 承認者が採用・削除・保留を決め，PRのコメントに残す．保留の場合は期限（Issueキー）を書く．
5. 採用した場合は，次のゲート（E07-05またはE19-08）の判定の一覧に入る．採用は恒久的ではなく，§8.7の削除条件で再判定する．

PR本文に置く節の様式（見出しは検索できるようにこの文字列で固定する．`gh pr list --search "抽象化導入ゲート記録"` で一覧できる）:

```markdown
## 抽象化導入ゲート記録（ADR-0005）

- 対象ID: G1 | G2 | G3 | G4 | G5 | G6 | G7（計画済みの場合はその旨とIssueキー）
- 導入する抽象（X）: <名前・場所>
- 存在理由と要求ID: 
- 比較の条件（事前に記録した場所のURL）: 
- E-1 B版: <コミット/差分>  E-2 B+版または検討結果: 
- E-3 便益（指標・X・B・B+の値）: 
- E-4 費用（行数・ビルド時間・コードサイズ・依存・ライセンス）: 
- E-5 規則の例外: なし | <規則ID・理由>
- E-6 削除手順: 
- E-7 非目標との照合: 
- 判定: 採用 | 削除 | 保留（期限: <Issueキー>）
- レビュー担当: <名前>  承認者: <名前・承認コメントのURL>
- 削除条件（§8.7のうち該当するもの）: 
```

#### 8.7 削除条件

採用・保留したXは，次のいずれかが成立したら削除し，B版に戻す．削除は「判定した」だけでなく，コードから実際に取り除き，同じテストが通ることを確かめて完了とする（E07-05の受入条件「削除と判断した要素が実際に削除されている」）．

| ID | 条件 | 判定する時点 |
|---|---|---|
| D-1 | 次のゲート（E07-05，E19-08）の比較で，XがBまたはB+と同等以下になった（記述量・変更箇所・検出できる誤りのいずれでも優位がない） | E07-05，E19-08 |
| D-2 | 保留の期限までに証拠が揃わなかった | 期限のIssue |
| D-3 | Xの利用箇所（マクロの展開箇所，traitの実装，crateの依存元）が1つしかない状態が，導入から次のゲートまで続いた | E07-05，E19-08 |
| D-4 | 性能予算（E06-06）の超過の原因がXにあると計測で分かった | E17-05 |
| D-5 | XのためにADR-0004・本ADRの検査規則に例外が必要になった | 例外の申請時（E09-03の手続き） |
| D-6 | ツールチェーンの更新（ADR-0006の更新方針）でXだけが修正を要した回数が，同じ期間にB版で要した修正より多い | 更新のPR，E19-08 |

#### 8.8 機械的な検知

ゲートを通さない導入を見落とさないため，次の検知を置く．検知は「ゲートの記録があるか」をレビュー担当に確かめさせるためのものであり，検知されたこと自体は違反ではない．実装はE09-03（禁止依存検査と同じ仕組みで警告として出す）が行う．

| ID | 検知の内容 | 方法 |
|---|---|---|
| GT-crate | `cargo metadata --no-deps` のパッケージ名が，§2・§3の表の名前の集合にない | パッケージ名の照合 |
| GT-macro | ターゲット側のcrateの `src/` に `macro_rules!` がある | 正規表現 |
| GT-procmacro | `targets[].kind` に `proc-macro` を持つパッケージがある | `cargo metadata` |
| GT-supertrait | `domain`・`application` の `src/` に `trait 名前: …`（supertrait）がある | 正規表現 |
| GT-blanket | 同じく `impl<T…> Trait for T`（blanket impl）がある | 正規表現 |
| GT-dyn | 同じく `dyn` がある | 正規表現 |
| GT-trait | `domain` の `src/` に `trait` の定義がある（ドメインはtraitを定義しない．Portはapplicationが所有する） | 正規表現 |
| GT-feature | `domain`・`application` の `features` が空でない | `cargo metadata` |
| GT-build | ターゲット側のcrateに `build.rs`（`targets[].kind` が `custom-build`）がある | `cargo metadata` |

正規表現の照合は文脈を理解しないため，偽陽性（文字列リテラル中の語）と偽陰性（マクロの中で定義したtrait等）がある（ADR-0004「影響」と同じ制限）．G4（合成・制御の仕組み）はレビューでのみ判定できる．

#### 8.9 E07-05での使い方

E07-05は，(1) 計画済みの要素（Typestate適用，遷移メタデータの宣言，合成の方式，Port契約）と，(2) PRの「抽象化導入ゲート記録（ADR-0005）」を検索して得た採用・保留の要素を一覧にし，各要素に§8.4の基準と§8.7のD-1〜D-3を当てはめて採用・削除・保留を決める．E07-05のScopeの3つの比較（記述量，Welcomeモード追加時の変更箇所，compile-failで検出できる誤りの種類）は，それぞれE-3の(a)・(b)・(c)に当たる．C1とC2の分割（§2）も同じ一覧に入れて判定する．「コアはBと実質同等」となった場合は，独自の要素を削除し，C1・C2が通常のRustだけで書かれている状態を結論として記録する．E19-08はホストツールについて同じことを行う．

### 9. 検討して却下・保留した選択肢

| 選択肢 | 判断 | 理由 |
|---|---|---|
| 仕様書§3の構成案のとおり `crates/` 7個と `tools/` 7個を作る | 却下 | ADR-0002でF-01・F-03・F-06・F-29を不採用とした．空のcrateも検査・CI・文書の対象を増やす |
| マニフェストのパス（`crates/domain-core`，`crates/platform-host` 等）を例題のcrateの置き場所としてそのまま使う | 却下 | 名前が汎用の補助APIの置き場所を示し（F-01），汎用のAPIを足す誘因になる．2つ目の例題を足すと名前が衝突する．ADR-0004 §2の暫定のパス規約（例題は `examples/<例題名>/`）とも食い違う．読み替えは§4の表で行い，マニフェストの更新をE00系に提案する |
| ホストツールとターゲット側を別々のCargoワークスペースにする | 保留 | `Cargo.lock` とfeature解決が完全に分かれ，分離は最も強い．一方で，2つのロックファイルとCIの手順が増える．§5のHS-1〜HS-5で同じ性質を検査でき，机上実験で負例を検出できたため，単一のワークスペースから始める．HS-4の違反（ホストツール由来のfeatureの混入）がCIで繰り返し起きた場合，またはロックファイルの版の衝突でターゲット側の依存の版を選べなくなった場合に分ける |
| 例題のcrateをもっと細かく分ける（ADR-0004 §6のアダプタごとに `adapter` のcrateを作る） | 却下 | 照明例題では各アダプタを使う実行単位が1つずつしかない．分割の条件（§2のC3，§3の `kd-lighting-ffi`）を定め，必要になってから分ける |
| `domain` と `application` を1つのcrateにまとめる（ADR-0004 §8） | 保留（E07-05で判定） | まとめると「ドメインがPortを参照しない」ことを依存で拒否できず，語句の照合に弱まる．分割の手間が上回る場合にE07-05で統合する（§8.7 D-1） |
| ベースラインもワークスペースのメンバーにする | 却下 | ベースラインは層の規則に従わず（`overview.md` §1），ベースラインDの依存がKataDriveのロックファイルに入る．`workspace.exclude` で外し，それぞれ独立させる |
| 抽象化の判断をE07-05・E19-08のゲートでの一括判定だけにし，導入時の記録を求めない | 却下 | 導入の理由と比較の条件が後から復元できず，事後的な比較になる（比較の条件の事前登録の原則．`docs/project-mission.md`「計画上の原則」） |
| 検知（§8.8）を違反として扱いCIを失敗させる | 却下 | 正規表現の偽陽性で正当な変更（計画済みのTypestate等）が止まる．検知は警告とし，記録の有無をレビューで確かめる |
| crate名に公開名（`katadrive-*`）を使う | 保留（E27-03，E21-05） | 名称の重複が未調査．内部の接頭辞 `kd-` と `publish = false` で公開を避ける |

## 影響

- 良い影響: 初期のcrateは6つ（例題3，ホストツール3）に限られ，それぞれに存在理由・要求ID・担当Issueがある．マニフェストの `crates/domain-core` 等は§4の表で一意に読み替えられる．新しい抽象は導入時に記録され，E07-05・E19-08が同じ様式で採否と削除を判定できる．ホストツールとターゲットの分離は既存ツール（`cargo metadata`，`cargo tree`）の出力で検査できる．
- 悪い影響・リスク: (1) マニフェストのDeliverablesのパスと実際のパスが食い違う．後続Issueの担当が本ADRを読まずにマニフェストのパスで作る恐れがある．E07-02等は依存（Blocked by）を通じてE04-02の後に来るが，読み替えを確実にするにはマニフェストの更新が要る．(2) ゲートの手間が大きいと記録が省かれ形骸化する．(3) 単一のワークスペースでは，`-p` を付け忘れたホストの一括ビルドでターゲット側のcrateが `std` featureの有効な依存とビルドされることがある（HS-5は運用規則とCI設定の照合で守り，ホスト側の成果物はターゲットに使わない）．(4) 正規表現の検知の偽陽性・偽陰性．
- 後続Issueへの影響: E04-05（ルートの `Cargo.toml` を§1・§2で作る．`members` の列挙，`workspace.exclude`，`[workspace.package]`），E05-01（`tools/harness`），E05-03・E05-04（`benchmarks/` の独立ワークスペース），E07-02〜E09-02・E11-06・E24-01・E24-03（§4の読み替え），E09-03（HS-1〜HS-5，GT-*，名前と層の食い違いの警告），E09-04・E15系（C3），E10-01（`-p` によるターゲットビルドとHS-3・HS-4の証跡），E16-02・E17-01（§3の名前），E07-05・E19-08（§8.9），E14-01（CLIの実行ファイル名），E27-03（公開名）．
- マニフェストへの提案（E00系で扱う．本PRでは編集しない）: 後続IssueのDeliverablesのパスを§4の表のとおりに更新すること．
- 見直しの条件: (a) §9の「別々のワークスペース」の保留条件が成立した場合，(b) E07-05でC1とC2の統合を決めた場合，(c) 2つ目の例題を追加する場合（命名規則と `examples/` の構成を確かめる），(d) ゲートの記録が1つも作られないまま新しい抽象が検知された事例が出た場合（形骸化）．見直しは新しいADRで行い，本ADRを置換にする．§2・§3の表へのcrateの追加も同様とする．

## 仮定

| 仮定 | 確認方法 | 担当Issue |
|---|---|---|
| マニフェストのパスの読み替え（§4）を後続Issueが参照する | マニフェストのDeliverablesの更新をE00系で提案し，それまでは各PRのレビューで§4との一致を確かめる | E00系，各Issueのレビュー |
| 単一のワークスペースでもHS-1〜HS-5で分離が保てる | E09-03でCIに組み込み，負例で失敗することを確かめる．E10-01で依存一覧を証跡として保存する | E09-03，E10-01 |
| ゲートの証拠（E-1〜E-7）は1つの抽象につきPR1件の範囲で用意できる | E07-05で最初にゲートを使ったときの手間を記録する | E07-05 |
| 記述量・変更箇所・検出できる誤りの3指標で，ターゲット側の抽象の便益を判定できる | E07-05で判定不能になった要素があればその理由を記録し，指標を見直す | E07-05 |
| ホストツールの内部構成（E04-06）はC4〜C6のcrateの分け方と両立する | ADR-0007と照合し，食い違えば§2の表を新しいADRで更新する | E04-06 |
| `kd-` 接頭辞と `publish = false` で名前の問題を先送りできる | 公開前に名称調査の結果を確認する | E27-03，E21-05 |

## 確認の記録

### 机上実験: ワークスペースの構成と分離の検査（2026-12-07）

目的: §1の構成（仮想マニフェスト，`resolver = "3"`，edition 2024，ベースラインの除外）がローカルのツールチェーンで成立するか，§5のHS-1〜HS-4と§8.8のGT-*が既存ツールの出力で検出できるかを確かめる．crateの実装はNon-goalであり，検査の実装はE09-03の範囲のため，作業はリポジトリ外の作業領域で行い，スクリプトは本リポジトリに含めない．

環境: macOS 26.5（arm64），cargo 1.97.1（c980f4866 2026-06-30．リポジトリの `rust-toolchain.toml` を写して使用），Python 3.14.2．

入力: 仮のワークスペース（`kd-lighting-domain`（`domain`，`any`），`kd-lighting-app`（`application`，`any`），`kd-lighting-host`（`composition`，`host`，bin），`kd-graph`・`kd-impact`・`kd-harness`（`host-tool`），共有の依存の代わりとして `std` featureを持つ空のcrate `kd-shared`（`kd-graph` だけが `std` を有効にする），`benchmarks/rust/`（空の `[workspace]` を持つ独立パッケージ））．作成スクリプト `setup.sh`（SHA-256 `fd5dcd7c4c66ee73c20886bc361f2c578a03360ceab5d9e00102c2ac8ea8b90a`），検査スクリプト `check_separation.py`（82行，SHA-256 `b2231cb6d83dbe63569ca608d0ce7e7c2f95b9d9cd31e6a6426d2090fde3f198`），負例の適用スクリプト `negatives.sh`（SHA-256 `a6a1c628c3088b0097303e32403d174f72bc630036917d7a965316bb78de8e45`）．外部のcrateは取得していない（`--offline`）．

| ケース | 内容 | 結果 |
|---|---|---|
| 構成 | `cargo metadata --no-deps`（ルート） | メンバーは6＋`kd-shared` の7パッケージ．`baseline-b` は含まれない．`benchmarks/rust` で実行すると `workspace_root` は `benchmarks/rust` 自身 |
| ツールチェーン | リポジトリの `docs/` で `cargo --version` | `cargo 1.97.1`（ルートの `rust-toolchain.toml` が下位ディレクトリに効く） |
| ターゲットビルド | `cargo build -p kd-lighting-domain -p kd-lighting-app --target thumbv7em-none-eabihf --offline` | 成功 |
| `--workspace` でのターゲットビルド | `cargo build --workspace --target thumbv7em-none-eabihf --offline` | 失敗（`can't find crate for std`．ホスト用のbinを含むため）．HS-5の根拠 |
| feature unification | `cargo build -p kd-lighting-domain -p kd-graph -v` | `kd_shared` は1回だけ，`--cfg 'feature="std"'` 付きでコンパイルされた．`cargo build -p kd-lighting-domain -v` 単独では `feature="std"` は0件 |
| 正例 | `check_separation.py`（HS-1〜HS-4，GT-*） | 違反0件，終了コード0 |
| 負例N1 | ドメインが `kd-graph` に依存 | HS-1（1件），HS-3（domain・appの2件），HS-4（2件．`kd-graph` 経由で `kd-shared` の `std` が有効），終了コード1 |
| 負例N2 | applicationが `kd-harness` にdev依存 | HS-1（`kind=dev`）1件，終了コード1 |
| 負例N3 | `kd-graph` が `kd-lighting-domain` に依存 | HS-2の1件，終了コード1 |
| 負例N4 | ドメインが `kd-shared` の `std` featureを有効化 | HS-4の2件（domain，app），終了コード1 |
| 負例N5 | ドメインにfeature `fast`，`macro_rules!`，supertrait，blanket impl，`dyn` を追加 | GT-feature，GT-macro，GT-supertrait，GT-blanket，GT-dynの各1件，終了コード1 |

各負例は新しく作り直したワークスペースに適用した．

制限: 実験の `members` はglob（`examples/cabin-lighting/*` 等）で書いた（§1の列挙方式は試していない）．HS-5（CI設定の照合），GT-crate・GT-procmacro・GT-trait・GT-buildは試していない．実験のHS-3・HS-4は `--locked` ではなく `--offline` で実行した．外部のcrate（feature・推移的依存が多いもの）では試していない．正規表現の偽陽性・偽陰性は評価していない．

## 参考

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §1（非目標），§3（構成案，分離，抽象化の方針），§4（ABS-01の元になる記述，CORE-01，CORE-04，ARCH-01），§20.3
- [ADR-0002](0002-differentiation-and-reuse.md)，[`docs/research/build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2，§5，§7
- [ADR-0004](0004-architecture-and-dependency-rules.md)，[`docs/architecture/overview.md`](../architecture/overview.md)
- [ADR-0006](0006-toolchain-and-target.md)，`rust-toolchain.toml`
- `docs/evaluation-plan.md`（変更タスクT1〜，MET-02，MET-05）
- `docs/project-mission.md`「計画上の原則」
- Cargo Book「Features」（feature unification，追加的なfeature，resolver 2の挙動）— https://doc.rust-lang.org/cargo/reference/features.html （確認日: 2026-12-07．取得ツールの要約で確認）
- Cargo Book「Workspaces」（`members`，`exclude`，`[workspace.package]`）— https://doc.rust-lang.org/cargo/reference/workspaces.html （確認日: 2026-12-07．本文は再確認しておらず，挙動はローカルの cargo 1.97.1 の実行結果で確認した）
- Rust API Guidelines「Naming」— https://rust-lang.github.io/api-guidelines/naming.html （確認日: 2026-12-07．本文は再確認していない）
