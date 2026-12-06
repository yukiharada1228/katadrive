# MBD・同期言語・形式検証・適格ツールチェーンの調査

状態: 調査（Issue E02-04，確認日 2026-12-07）．要求ID: RES-01，VFY-03，NG-03，NG-05．
本書はツールの導入（非目標）とMBDとの定量比較（E05-06の範囲）を含まない．
`docs/research/competitive-landscape.md` §4 の初期調査を詳細化したものであり，同節と食い違う点は §7 に示す．

## 0. 読み方

各記述に根拠の区分を付ける．出典は §8 に URL と確認日を示す．確認日はすべて 2026-12-07 である．

| 区分 | 意味 |
|---|---|
| **一次（全文）** | 公式文書・公式リポジトリのファイル・GitHub API の応答を直接取得して読んだ |
| **一次（要約）** | 公式ページを取得したが，取得ツールが生成した要約で読んだ．原文の全文は読んでいない |
| **ベンダー発表** | 当事者のブログ・製品ページ・プレスリリース．第三者の裏付けは未確認 |
| **二次** | 検索結果の要約，第三者のブログ・論文・パッケージ登録情報 |
| **未確認** | 調査者の事前知識，または今回の調査で出典を得られなかった |

注意:

- 「一次（要約）」の項目は，原文の細部（条件・例外）を取りこぼしている可能性がある．採用判断の根拠にする前に原文を読む．
- Ferrocene の公開文書 `public-docs.ferrocene.dev/main/` は開発ブランチのプレビューであり，ページ自身が「未署名の草稿で不完全・不正確な可能性がある」と記している．顧客向けの版別文書（`docs.ferrocene.dev`）はログインが必要で，今回は読んでいない．
- 規格（ISO 26262，IEC 61508，MISRA 等）の原文は読んでおらず，転載もしない．規格の条項に関する記述は，ツール提供者の文書の要約である．
- 版・ライセンス・適格範囲は変わり得る．E24-02（形式検証の対象選定ADR）と E04-03（ツールチェーン・ターゲットMCU選定ADR）の開始時に再確認する．

## 1. 位置付けの要約

| 領域 | 代表 | KataDriveとの関係 |
|---|---|---|
| MBD・Cコード生成 | Simulink/Embedded Coder，TargetLink | 車載制御の主流．代替しない（NG-03）．比較は E05-06 で可否を判断する |
| 同期言語 | SCADE/Lustre，Heptagon | 形式的な意味論と適格なコード生成器を持つ．設計の参考にとどめ，言語処理系は作らない（NG-05） |
| Rust形式検証 | Kani（モデル検査），Creusot・Verus・Prusti（演繹的検証） | VFY-03 の候補．初期は Kani を第一候補とし，演繹的検証は採用しない見込み（§5） |
| 適格ツールチェーン | Ferrocene | 将来の移行先候補．適格性は版・ターゲット・ホスト・利用条件に依存し，KataDrive や生成コードを認証するものではない |
| コーディング指針 | Safety-Critical Rust Coding Guidelines，MISRA C:2025 Addendum 6 | 確定した業界標準の Rust 規約はまだない．Lint 方針は暫定 |

## 2. MBD・同期言語（公開情報による位置付け）

| 技術 | 内容 | ライセンス | 適格性・認証に関する公開情報 | 根拠 |
|---|---|---|---|---|
| Simulink / Embedded Coder（MathWorks） | ブロック線図のモデルから C/C++ コードを生成する．AUTOSAR 向けコード生成機能を持つ | 商用 | IEC Certification Kit が ISO 26262:2018，IEC 61508:2010 等に向けたツール分類・適格化の作業成果物，テンプレート，TÜV SÜD の証明書・評価報告書を提供するとの記述．対応表では Embedded Coder の ISO 26262:2018 対応が R2012a〜R2026a と記載 | ベンダー発表（検索結果の要約．対応表の原文は未読） |
| TargetLink（dSPACE） | Simulink/Stateflow モデルからの量産向け C コード生成器 | 商用 | TargetLink 5.0 が ISO 26262:2018 に向けて TÜV SÜD の認証を受けたとの記述．TCL・ASIL の具体値は見つからなかった | ベンダー発表（検索結果の要約）．TCL・ASIL: 未確認 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| SCADE Suite / KCG（Ansys．現在の提供元・製品体系の変化は未確認） | Lustre 系の同期データフロー言語 Scade のモデルから C/Ada コードを生成 | 商用 | 2021 R2 のデータシートで，KCG が DO-178C/DO-330 TQL-1 として適格化可能，ISO 26262:2011 TCL3/ASIL D で認証，との記述．最新版の状況は未確認 | ベンダー発表（検索結果の要約．データシート原文は未読） |
| Lustre（Verimag Lustre V6） | 同期データフロー言語．V6 は学術版コンパイラの最終版との記述 | README は Proprietary（all rights reserved）と記載する一方，Verimag のページは open-source と記載．食い違いを解消していない | 適格化の公開情報は見つからなかった | 二次（検索結果の要約）．ライセンス: 未確定 |
| Kind 2（アイオワ大学） | Lustre プログラムを対象とする SMT ベースのモデル検査器 | Apache-2.0（同梱部品に LGPL-3.0 との記述） | 該当なし | 二次（検索結果の要約） |
| Heptagon（Inria/ENS PARKAS） | Lustre に着想を得た同期データフロー言語．switch やモードオートマトンの構文を持つ | GPL-3.0-or-later（opam の登録情報）．GitLab の LICENSE 原文は未読 | 適格化の公開情報は見つからなかった | 二次（検索結果の要約） |

含意（推測）:

- 車載で安全関連のコード生成器として使われている MBD・同期言語のツールは，ツール提供者が適格化キットや認証書を用意している．KataDrive が同じ層（モデルからのコード生成）を作れば，同等の適格化資料が必要になり，研究開発の範囲を超える．NG-03・NG-05 は妥当と判断する．
- 同期言語の「1周期ごとの純粋な状態遷移」という意味論は，KataDrive のドメインコア（純粋な遷移関数）と考え方が近い．設計上の参考にするが，言語や処理系は作らない．
- 既存の MBD 資産との共存（生成された C コードとの ABI 境界）は E05-06 と統合系 Issue の範囲であり，本書では扱わない．

## 3. Rust 形式検証ツール

### 3.1 比較表

「固定版」は各リポジトリの既定ブランチにある `rust-toolchain(.toml)` の値を GitHub API で読んだもの（一次（全文））．

| 項目 | Kani | Creusot | Verus | Prusti |
|---|---|---|---|---|
| 方式 | ビット精度の有界モデル検査（CBMC を利用）．関数契約・ループ契約・ループ停止性の注釈で非有界の証明へ拡張 | 演繹的検証．Rust を Why3 の中間言語 Coma に変換し，SMT ソルバ等で証明 | 演繹的検証．SMT ソルバ（Z3）を利用．仕様と証明を Rust 風の構文で書く | 演繹的検証．Viper 基盤を利用 |
| 検証対象 | 未定義動作（特に unsafe），panic（`unwrap` 等），算術オーバーフロー，`assert!` で書いた性質，関数契約 | panic・オーバーフロー・assertion 失敗の不在．注釈を足せば関数の正しさ | 仕様（事前・事後条件，不変条件）を満たすことの全実行に対する静的証明．一部の raw pointer 操作も対象 | 整数オーバーフローと panic の不在（既定），事前・事後条件，ループ不変条件 |
| 主な制約 | 並行性は対象外（警告を出して逐次として解析）．インラインアセンブリ非対応．panic の unwinding 非対応．エイリアス規則違反・不正値の生成は検出対象外．浮動小数点の三角関数・`sqrt` は過大近似．ループは unwind 上限または契約が必要 | アドレスを扱う推論は対象外（二次）．並行性・unsafe の扱いは未確認 | Rust の部分集合のみ対応．開発中で機能の欠落・不具合があり得ると README が明記．並行コード向けの状態機械ガイドあり．ポインタのエイリアスと provenance の完全なモデル化はしない（二次） | 主に safe Rust．並行性は非対応，内部可変性は推論できない（二次） |
| no_std | 対応．0.68.0 で「no_std crate がそのまま動くよう kani crate を強制ロード」する変更．`tests/cargo-kani/no-std` にテストあり | 未確認 | 未確認 | 未確認 |
| 固定版（ツールチェーン） | 既定ブランチ: `nightly-2026-11-23`．0.68.0 のリリースノート: `nightly-2026-08-21` へ更新 | `nightly-2026-10-26` | 安定版 `1.100.1` | `nightly-2026-08-15` |
| 最新リリース | `kani-0.68.0`（2026-09-16）．前版 0.67.0（2026-01-16） | `v0.16.0`（2026-12-02） | `release/0.2026.11.29.f823b28`（2026-11-30）．rolling リリースもあり | `v-2026-11-27-1309`（2026-11-27．日付タグの継続リリース） |
| 対応ホスト | x86_64 Linux，Intel/Apple Silicon macOS．他はソースからのビルドまたは未対応 | 未確認 | 未確認 | Ubuntu，Windows，macOS のビルド済みバイナリ（README） |
| ライセンス | MIT と Apache-2.0 の併記（README）．GitHub API の検出結果は Apache-2.0 | LGPL-2.1（LICENSE と GitHub API） | MIT（LICENSE と GitHub API） | 自作部分は MPL-2.0（LICENSE）．例外ファイルあり．GitHub API は NOASSERTION |
| リポジトリ | model-checking/kani | creusot-rs/creusot | verus-lang/verus | prusti/prusti（旧 viperproject/prusti-dev から転送） |
| 根拠 | 一次（全文: README，toolchain，リリースノート，テストファイル）．制約: 一次（要約: Kani book） | 一次（全文: README，LICENSE，toolchain）．制約: 二次 | 一次（全文: README，LICENSE，toolchain）．制約: 一次（README）＋二次（論文） | 一次（全文: README，LICENSE，toolchain）．制約: 二次 |
| 確認日 | 2026-12-07 | 2026-12-07 | 2026-12-07 | 2026-12-07 |

補足（参考．比較表の対象外）: Aeneas（AeneasVerif/aeneas，Apache-2.0，一次（GitHub API））は Rust を Lean 等の証明支援系へ変換する検証ツールチェーンである．Kani のテストディレクトリにも `llbc`（Aeneas 系の中間表現）関連のテストがある．Rust 標準ライブラリの検証の取り組み（model-checking/verify-rust-std）では Kani が大規模に使われているとの記述がある（二次）．

### 3.2 横断的な制約

1. **ツールチェーンの不一致**: Kani・Creusot・Prusti は nightly の特定日付に固定され，Verus は特定の安定版に固定される．各ツールは自前の固定ツールチェーンでコードをコンパイルし直すため，製品ビルドに使うコンパイラ（例: Ferrocene の版）と検証時のコンパイラは一致しない．検証結果を製品ビルドの成果物に結び付けるには，ソースが同一であること，言語機能の差がないこと，検証で使った版を証跡に記録することが必要になる（仕様書§7「ツール版の保存」）．
2. **ターゲット依存の差**: 検証はホスト上で行う．Kani がクロスターゲット（例: `thumbv7em-none-eabihf`）の `cfg` やポインタ幅で解析できるかは未確認．ターゲット固有コードは HAL 側に隔離し，検証対象は移植可能な純粋コアに限る方針が必要（推測）．
3. **並行性**: Kani と Prusti は対象外．Verus は並行性の推論手段を持つが学習コストが高い（推測）．KataDrive のドメインコアは純粋関数で並行性を持たない設計のため，初期の検証対象では問題になりにくい（推測）．割り込み・RTOS との相互作用は形式検証の対象外とし，テスト・HIL 等で扱う．
4. **ツール自体の適格性**: 調べた範囲で，Kani・Creusot・Verus・Prusti のいずれも ISO 26262 等のツール適格化資料を公開していなかった（未確認．見つからなかったことは不存在の証明ではない）．したがって検証結果は社内の追加的な証拠であり，それだけで安全規格上の検証活動の代替になるとは主張しない．

## 4. 適格ツールチェーン: Ferrocene

### 4.1 適格範囲（コンパイラ・ツールチェーン）

| 項目 | 記述 | 根拠 |
|---|---|---|
| 概要 | Ferrous Systems が保守する rustc の下流ビルド．バイナリは顧客・パートナー向け（`releases.ferrocene.dev`，要ログイン） | 一次（要約: GitHub README） |
| ソースのライセンス | MIT または Apache-2.0 の選択（一部の第三者ファイルを除く） | 一次（要約: GitHub README）．GitHub API は Apache-2.0 と検出 |
| 適格性の規格と水準（Qualification Plan） | ISO 26262:2018 に対して TCL 3 / ASIL D．IEC 61508:2010 に対してツールクラス T3．EN 50716:2023 に対して T3．IEC 62304（2006 + AMD1:2015）も対象（クラスの記載は要約に現れず） | 一次（要約: Qualification Plan．開発ブランチの未署名草稿） |
| 適格化された対象ツール | Qualification Plan の要約では rustc のみ明示．cargo 等の他ツールが対象かは未確認 | 一次（要約）．他ツール: 未確認 |
| 初回の適格性 | Ferrocene 23.06.0（Rust 1.68 ベース）が TÜV SÜD により ISO 26262（ASIL D まで）と IEC 61508（SIL 4）で認証されたとの発表（2023年） | ベンダー発表 |
| ISO 26262 のツール評価の構成 | ISO 26262-8 の第11節（ソフトウェアツールの信頼度）に沿い，評価計画・評価報告・適格化計画・適格化報告・Safety Manual の5文書で構成．使用実績による論拠（11.4.7 相当）は使用データ未収集のため適用外とし，開発プロセスの評価による論拠に依る旨の記述 | 一次（要約: Evaluation Plan の ISO 26262 対応ページ） |
| 最新の公開リリース一覧 | 23.06.0 から 26.11.0 まで（27.02 系は次期）．26.11.0 は Rust 1.98〜1.99 系の変更を含む | 一次（要約: 開発ブランチのリリースノート） |

### 4.2 対象ターゲット（Qualified targets）

開発ブランチのユーザーマニュアル「Supported targets」の Qualified の表（一次（全文: HTML を取得してタグを除去したテキストを読んだ））:

| ターゲット | タプル | 条件 |
|---|---|---|
| Armv8-A ベアメタル（hard-float） | `aarch64-unknown-none` | x86-64 Linux（glibc）からのクロスコンパイル時のみ適格 |
| Armv7-R ベアメタル（hard-float） | `armv7r-none-eabihf` | 同上 |
| Armv7E-M ベアメタル（soft-float） | `thumbv7em-none-eabi` | 同上 |
| Armv7E-M ベアメタル（hard-float） | `thumbv7em-none-eabihf` | 同上 |
| Armv8-M Mainline ベアメタル（soft-float） | `thumbv8m.main-none-eabi` | 同上（26.11.0 で追加と記載） |
| Armv8-M Mainline ベアメタル（hard-float） | `thumbv8m.main-none-eabihf` | 同上（26.11.0 で追加と記載） |
| x86-64 Linux（glibc） | `x86_64-unknown-linux-gnu` | ホスト |

同ページの条件（一次（全文））:

- 適格なのは Qualified ターゲットの**安定版リリース**のみ．beta 等は Quality Managed として扱う．
- Qualified ターゲットの支援期間はリリースから2年．告知から1年の非推奨期間を経て削除され得る．
- `aarch64-apple-darwin`（Apple Silicon macOS ホスト）は Quality Managed で，適格ではない．

未解決の食い違い: 26.02.0 のリリースノートは「新たに適格となったターゲット」として `thumbv7em-m4-none-eabihf`（Cortex-M4）と `aarch64-a53-none`（Cortex-A53）を挙げるが，開発ブランチのターゲット表にはこの2つのタプルが見当たらない．改名・統合・削除のいずれかは未確認．特定の版で使うターゲットは，その版の顧客向け文書で確認する必要がある．

### 4.3 証明済みライブラリ（core / alloc の部分集合）

| 項目 | 記述 | 根拠 |
|---|---|---|
| 規格と水準 | core と alloc の部分集合が IEC 61508 SIL 2，ISO 26262 ASIL B（SEooC として），EN 50716 SIL 2 | 一次（要約: Library Certification の scope．開発ブランチの未署名草稿） |
| 経緯 | 25.11.0 で core の部分集合が IEC 61508 SIL 2（TÜV SÜD，2025年12月発表），26.02.0 で部分集合を拡大し ISO 26262 ASIL B，26.11.0 で alloc の部分集合を追加（認証済みのアロケータを利用者が用意する必要がある） | 一次（要約: リリースノート）＋ベンダー発表 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| 対象ターゲット | 「Qualified targets 上で」と記載．25.11.0 の発表は Armv7E-M と Armv8-A を挙げる．26.02.0 以降，証明済み core を持つターゲットには最小の証明済み panic 実装を含む `*-ferrocene-*` 版がある | 一次（要約）＋ベンダー発表．ターゲットごとの対応表: 未確認 |
| 範囲外 | std，test，proc_macro，core・alloc のうち部分集合外の部分は現行の証明の範囲外であり，利用者が自ら証明する必要がある | 一次（要約: ターゲットページ） |
| 前提 | 部分集合の全公開関数を安全関連として扱う．要求の文書化・未試験コードの不在・カバレッジ・コーディング指針の遵守に依存する | 一次（要約: scope） |

### 4.4 KataDrive にとっての含意（推測を含む）

- KataDrive のドメインコアが `no_std` かつ allocator 不要であれば（E10-01），使う core の API が証明済みの部分集合に収まるかを機械的に検査する意味がある．Ferrocene の `ferrocene::prevalidated` 属性などの仕組みとの関係は未確認．
- 適格なホストは x86-64 Linux（glibc）に限られる．macOS 上の開発は可能だが，適格性の主張に使うビルドは Linux ホストで行う必要がある．
- ターゲットMCUの選定（E04-03）では，Armv7E-M（Cortex-M4/M7 系）または Armv8-M Mainline を選ぶと Ferrocene の Qualified ターゲットと一致する．車載で多い TriCore（AURIX）や RH850 は表に無い（Ferrocene に関して．他社の Rust コンパイラについては `competitive-landscape.md` §2 を参照）．
- Ferrocene のバイナリ・顧客向け文書の入手は有償契約が前提と見られる（未確認）．購入はプロジェクトオーナーの承認事項であり，本 Issue では行わない．

## 5. Kani の採用可否に関する予備判断

### 5.1 予備判断

**判断: VFY-03 の第一候補として Kani を採用する方向で E24-02 に提案する（条件付き・予備的）．** Creusot・Verus・Prusti は初期には採用しない．

理由:

1. 対象の適合: KataDrive で検証したい性質（初期状態と遷移に対する不変条件，有限イベント列での到達性，整数演算の安全性．仕様書§7）は，有限の入力範囲で表せる．Kani の有界モデル検査は注釈なしでも panic・オーバーフローを検出し，ハーネスを書けば不変条件を確認できる．演繹的検証ツールより導入時の注釈量が少ない見込み（推測）．
2. no_std への対応が明示されている（0.68.0 のリリースノートとテスト）．
3. ライセンスが MIT/Apache-2.0 で KataDrive（Apache-2.0）と組み合わせやすい．Creusot（LGPL-2.1）と Prusti（MPL-2.0）は検証時のみ使う開発ツールなら配布上の問題は小さいと見込むが，確認が要る（未確認）．
4. 継続性: 2026年に 0.67.0・0.68.0 の2リリースがあり，既定ブランチは 2026-12-06 時点で更新されている．標準ライブラリ検証で大規模に使われているとの記述がある（二次）．
5. 機械可読な出力（0.68.0 の `--export-json`，SARIF 出力）があり，KataDrive の証跡（仕様書§7「検証済みの関数・対象モデル・仮定・上限・ツール版・結果・反例を保存」）へ取り込みやすい見込み．

採用しない場合の条件（反証条件）: E24-02 で代表的な遷移関数に対するハーネスが妥当な時間で終わらない，または固定 nightly と KataDrive の MSRV・Ferrocene の版の差によってコアがコンパイルできない場合，Kani は採用せず proptest 等のプロパティテストに留める．

### 5.2 Kani の未確認事項（E24-02 で確認する）

| # | 未確認事項 | 確認方法 |
|---|---|---|
| K1 | KataDrive の MSRV／製品ビルド用ツールチェーン（Ferrocene を含む）と，Kani が固定する nightly との言語機能の差が検証対象コードに影響しないか | 実コードで `cargo kani` と製品ビルドを両方実行し，ツール版を記録 |
| K2 | クロスターゲット（`thumbv7em-none-eabihf` 等）の `cfg` やポインタ幅で解析できるか．できない場合，ホストで検証した結果がターゲットに対して何を意味するか | Kani の文書・Issue の確認と小さな実験 |
| K3 | 代表的な遷移関数（列挙型の状態×イベント）とイベント列長 N に対する検証時間・メモリ．unwind 上限の決め方 | E24-02 で N を変えて計測し，探索上限を記録（VFY-03） |
| K4 | 関数契約・ループ契約・`loop_decreases`・stubbing の安定度（unstable フラグの要否） | 0.68.0 以降の文書とリリースノートの確認 |
| K5 | Kani 自体のツール信頼度の扱い．ツール適格化資料は見つからなかった．安全関連の主張に使う場合のツール評価の方法 | 機能安全の担当 Issue で扱う．KataDrive は Kani の結果を安全規格上の証拠として主張しない |
| K6 | CI での実行環境（Linux x86_64 ランナー），CBMC の版固定，キャッシュ，実行時間 | CI 追加時に確認．外部アクションは SHA で固定 |
| K7 | Kani の README（MIT と Apache-2.0）と GitHub API の検出（Apache-2.0）の表記差．配布物に含めない限り影響しない見込み | LICENSE ファイルの確認 |
| K8 | Kani book の Limitations 配下ページの原文（今回は要約で読んだ） | 原文の通読 |

### 5.3 演繹的検証ツールを初期に採用しない理由（予備判断）

- Verus は README 自身が開発中で機能の欠落・不具合があり得ると明記し，独自の仕様構文を学ぶ必要がある．Creusot と Prusti も注釈（仕様・ループ不変条件）が前提で，導入コストが Kani より高い見込み（推測）．
- 3ツールとも Ferrocene と異なるツールチェーンに固定される点は Kani と同じで，有利にならない．
- VFY-03 は SHOULD であり，最初の目的は「選択した不変条件」の検証である．非有界の証明が必要になった時点で再評価する（E24-02 以降）．

## 6. コーディング指針（MISRA / Safety-Critical Rust）の現状

| 項目 | 現状 | 根拠 |
|---|---|---|
| Safety-Critical Rust Coding Guidelines | Safety-Critical Rust Consortium が策定中．Sphinx/Sphinx-Needs で公開．目標として IEC 61508・ISO 26262・DO-178 に整合する指針，MISRA Compliance:2020 の分類（Mandatory/Required/Advisory/Disapplied）の利用，指針ごとの決定可能性のラベル，適合例・不適合例，対応する安定版 Rust の版でのタグ付け，Clippy Lint の作成，機械可読の `needs.json` と内容ハッシュを掲げる．初版で言語全体を網羅することは非目標．正式版のリリースは見つからなかった | 一次（全文: README，GOALS.md）．リリース状況: 二次 |
| ライセンス（同指針） | Apache-2.0 と MIT の併用．文書は CC-BY-4.0 | 一次（全文: COPYRIGHT） |
| Rust プロジェクトの 2026 年目標 | 安全クリティカル向けの基盤（仕様 FLS の安定版追従，unsafe の文書化，Lint 等）．Clippy に Consortium の Lint の恒久的な置き場を設ける目標．これらの目標は Rust を認証するものではなく，認証は製品とツールチェーンごとと明記 | 二次（検索結果の要約） |
| 2026 年の MISRA C・CERT C との対応付け | Consortium のコーディング指針小委員会が 2026 年に MISRA C と CERT C の Rust への対応付けを目指すとの記述 | 二次（Eclipse S-CORE の文書経由） |
| MISRA C:2025 Addendum 6 | 「Applicability of MISRA C:2025 to the Rust Programming Language」．MISRA C の各指針の Rust への適用可能性を評価する文書と紹介されている．原文は未読（入手条件も未確認） | 二次 |
| SAE JA1020_202603 | Rust を重要システムで使う際の安全・サイバーセキュリティの推奨（2026年3月発行との記載）．Consortium の指針とは別の文書．内容は未読 | 二次（SAE の登録ページの検索結果） |

含意: 現時点で採用できる確定した Rust のコーディング規約はない．KataDrive は Clippy の既定 Lint と `unsafe` の禁止（コア）を暫定方針とし，Consortium の指針が版付きで公開された時点で対応表を作る（推測．決定は別 Issue）．

## 7. 既存文書（`competitive-landscape.md` §4）との差異

| 箇所 | 既存の記述 | 本調査の結果 |
|---|---|---|
| Ferrocene の IEC 61508 | 「IEC 61508 SIL 3 等で適格」 | 2023年の発表と GitHub README は SIL 4 と記載．Qualification Plan はツールクラス T3 と記載（SIL とは別の尺度）．「SIL 3」を裏付ける出典は今回見つからなかった |
| Ferrocene の対象ターゲット | 「Armv7E-M，Armv8-A の記述」（二次情報） | 開発ブランチの文書で Qualified ターゲット7種を一次情報として確認（§4.2）．26.02.0 の記述との食い違いが残る |
| Creusot，Verus，Prusti | 「未確認」 | ライセンス・固定版・最新リリースを一次情報で確認．制約は一部二次情報 |
| SCADE/Lustre，Heptagon，Simulink，TargetLink | 「未確認」 | ベンダー発表・二次情報で位置付けを確認（§2） |

`competitive-landscape.md` は E02 の初期調査として残し，本書を詳細の正本とする．同文書の修正は E02-05 でまとめて行う（本 PR では編集しない）．

## 8. 出典（確認日はすべて 2026-12-07）

区分は §0 による．

### Kani

- Kani リポジトリ（README，LICENSE 表記，`rust-toolchain.toml`，`tests/cargo-kani/no-std/src/lib.rs`）: https://github.com/model-checking/kani — 一次（全文，GitHub API 経由）
- Kani 0.68.0 リリースノート: https://github.com/model-checking/kani/releases/tag/kani-0.68.0 — 一次（全文の一部を grep で確認）
- Kani book: Limitations: https://model-checking.github.io/kani/limitations.html — 一次（要約）
- Kani book: Rust feature support: https://model-checking.github.io/kani/rust-feature-support.html — 一次（要約）
- Kani book: Installation: https://model-checking.github.io/kani/install-guide.html — 一次（要約）
- Kani 論文（arXiv 2607.01504）: https://arxiv.org/abs/2607.01504 — 二次（検索結果のみ．本文は未読）
- Verify Rust std の Kani 紹介: https://model-checking.github.io/verify-rust-std/tools/kani.html — 二次（検索結果の要約）

### Creusot・Verus・Prusti・その他

- Creusot（README，LICENSE，`rust-toolchain`，リリース）: https://github.com/creusot-rs/creusot — 一次（全文，GitHub API 経由）
- Verus（README，LICENSE，`rust-toolchain.toml`，リリース）: https://github.com/verus-lang/verus — 一次（全文，GitHub API 経由）
- Prusti（README，LICENSE，`rust-toolchain`，リリース）: https://github.com/prusti/prusti （旧 https://github.com/viperproject/prusti-dev ） — 一次（全文，GitHub API 経由）
- Verus 論文（arXiv 2303.05491）: https://arxiv.org/abs/2303.05491 — 二次（検索結果の要約）
- 内部可変性の推論に関する論文（arXiv 2405.08372）: https://arxiv.org/abs/2405.08372 — 二次（検索結果の要約．Prusti・Creusot の制約の記述）
- Rust 検証ツールの調査を含む論文（arXiv 2609.04372）: https://arxiv.org/abs/2609.04372 — 二次（検索結果の要約．Prusti の並行性非対応の記述）
- Aeneas: https://github.com/AeneasVerif/aeneas — 一次（GitHub API のライセンス情報のみ）

### Ferrocene

- Ferrocene リポジトリ: https://github.com/ferrocene/ferrocene — 一次（要約）＋GitHub API
- 公開文書の索引（開発ブランチ）: https://public-docs.ferrocene.dev/main/index.html — 一次（要約）
- Supported targets: https://public-docs.ferrocene.dev/main/user-manual/targets/index.html — 一次（全文: タグ除去テキスト）
- Qualification Plan: https://public-docs.ferrocene.dev/main/qualification/plan/index.html — 一次（要約）
- Evaluation Plan（ISO 26262 との対応）: https://public-docs.ferrocene.dev/main/qualification/evaluation-plan/link-with-iso-26262-requirements.html — 一次（要約）
- Library Certification: https://public-docs.ferrocene.dev/main/certification/library/index.html — 一次（要約）
- Library Certification scope: https://public-docs.ferrocene.dev/main/certification/library/safety-plan/scope.html — 一次（要約）
- リリースノート一覧: https://public-docs.ferrocene.dev/main/release-notes/index.html — 一次（要約）
- 26.02.0 リリースノート: https://public-docs.ferrocene.dev/main/release-notes/26.02.0.html — 一次（全文: 該当行をタグ除去テキストで確認）
- 26.11.0 リリースノート: https://public-docs.ferrocene.dev/main/release-notes/26.11.0.html — 一次（要約）
- 適格性の発表（2023年）: https://ferrous-systems.com/blog/officially-qualified-ferrocene/ — ベンダー発表（要約）
- core ライブラリの認証の発表（2025年12月）: https://ferrous-systems.com/blog/ferrocene-libcore-news-release/ — ベンダー発表（要約）

### MBD・同期言語

- MathWorks: Embedded Coder の適格化（IEC Certification Kit）: https://www.mathworks.com/help/ecoder/ug/qualify-code-generator-using-iec-cert-kit.html — ベンダー発表（検索結果の要約）
- MathWorks: IEC Certification Kit の対応製品: https://www.mathworks.com/help/certkitiec/ug/products-supported-by-iec-certification-kit-for-eachmathworks-release.html — ベンダー発表（検索結果の要約）
- dSPACE: TargetLink 5.0 と ISO 26262:2018: https://www.dspace.com/en/inc/home/news/targetlink-50-iso-26262201.cfm — ベンダー発表（検索結果の要約）
- dSPACE: TargetLink の認証: https://dspace.com/de/gmb/home/products/sw/pcgs/targetlink/targetlink-certifications.cfm — ベンダー発表（検索結果の要約）
- Ansys SCADE Suite: https://www.ansys.com/products/embedded-software/ansys-scade-suite — ベンダー発表（検索結果の要約）
- Ansys SCADE Suite 2021 R2 データシート: https://www.ansys.com/content/dam/product/embedded-software/ansys-scade-suite/ansys-scade-suite-2021-r2-datasheet.pdf — ベンダー発表（検索結果の要約）
- Verimag Lustre V6: https://www-verimag.imag.fr/Lustre-V6.html — 二次（検索結果の要約）
- Lustre V6 README: https://gricad-gitlab.univ-grenoble-alpes.fr/verimag/synchrone/lustre-v6 — 二次（検索結果の要約）
- Kind 2: https://kind.cs.uiowa.edu/ — 二次（検索結果の要約）
- Heptagon（Inria GitLab）: https://gitlab.inria.fr/synchrone/heptagon — 二次（検索結果の要約）
- Heptagon（opam）: https://ocaml.org/p/heptagon/1.04.00 — 二次（検索結果の要約）

### コーディング指針

- Safety-Critical Rust Coding Guidelines（README，GOALS.md，COPYRIGHT）: https://github.com/rustfoundation/safety-critical-rust-coding-guidelines — 一次（全文，GitHub API 経由）
- Safety-Critical Rust Consortium: https://rustfoundation.org/safety-critical-rust-consortium/ — 未読（Issue の参照として掲載）
- Rust project goals 2026（Safety-Critical Rust）: https://rust-lang.github.io/rust-project-goals/2026/roadmap-safety-critical-rust.html — 二次（検索結果の要約）
- Eclipse S-CORE Rust coding guidelines: https://eclipse-score.github.io/score/main/contribute/development/rust/coding_guidelines.html — 二次（検索結果の要約）
- Parasoft「MISRA C:2025 and Rust」: https://parasoft.com/blog/misra-c-2025-rust-challenges/ — 二次（検索結果の要約）
- SAE JA1020_202603: https://saemobilus.sae.org/standards/ja1020_202603-safety-cybersecurity-recommendations-use-rust-language-critical-systems — 二次（検索結果の要約）
