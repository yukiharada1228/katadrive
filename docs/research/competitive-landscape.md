# 既存技術・競合の初期調査

状態: 初期調査（2026-12-07）．計画立案のために公開情報を検索した結果であり，網羅的ではない．完成版はIssue E02-01〜E02-05で作成する．仕様書§2の `research/landscape.md` および§15.4の `docs/research/initial-survey.md` は，本書と `industrial-requirements.md` で代替する．

## 読み方

各記述に根拠の区分を付けた．

- **確認**: 2026-12-07に公開ページを検索し，記述を確かめた．出典を末尾に示す．検索結果の要約に基づくもので，一次文書の全文を読んだわけではない
- **ベンダー発表**: 出典が当事者のプレスリリースや製品ページであり，第三者による裏付けを確認していない
- **未確認**: 計画作成者の事前知識に基づく．M0で確認する

版やライセンスは変わり得る．M3・M5・M7の開始時に再確認する．

## 1. Rust組み込み・状態機械

| 技術 | 対象層 | ライセンス | 実行時コスト | KataDriveとの関係 | 根拠 |
|---|---|---|---|---|---|
| embedded-hal | ハードウェア抽象のtrait | MIT/Apache-2.0（未確認） | trait，静的ディスパッチ | 再利用する．Portは汎用HALを再発明しない | 未確認 |
| RTIC | 割り込み駆動の並行実行フレームワーク | 未確認 | 静的 | MCU統合で利用候補．競合しない | 未確認 |
| Embassy | async組み込みランタイムとHAL | 未確認 | 静的，async | MCU統合で利用候補．競合しない | 未確認 |
| statig | 階層型状態機械 | MIT | no_std，ヒープ割当なし．async機能はstd限定 | ベースラインDの第一候補．状態機械の記述はこれで足りる可能性がある | 確認 |
| smlang，typestate系crate | 状態機械DSL，Typestate補助 | 未確認 | マクロ生成 | 比較対象の候補 | 未確認 |
| Veecle OS | アクターベースの車載向けRustランタイム | Apache-2.0と記載 | FreeRTOS/Embassy/Linux上で動作 | 実行基盤であり，KataDriveの判断ロジック層・開発支援とは層が異なる | 確認（crate情報） |

含意: 状態機械の記述と実行基盤は既存crateがある．KataDriveのコアが提供するのは通常RustのADTと純粋関数の使い方であり，新しいフレームワークではない．独自APIは比較で価値が出たものだけにする（E07-05）．

## 2. 車載基盤OSSとAUTOSARのRust連携

| 技術 | 内容 | KataDriveとの関係 | 根拠 |
|---|---|---|---|
| AUTOSAR Adaptive「Explanation of ARA Applications in Rust」 | Adaptive Platform向けのRustバインディングの説明文書．R23-11，R24-11版がある | Adaptive向け．Classic向けの同等文書は今回の検索では見つからなかった | 確認（存在）．Classic向けは未確認 |
| AUTOSAR WG-SAF-Rust | AUTOSARでのRust利用を扱う作業部会．Adaptiveから始まりClassicへ拡張との記述 | Classic統合の標準的な方式が今後示される可能性がある．動向を追う | 二次情報で確認 |
| Classic上のRust SW-C（ハイブリッド構成） | RTE・BSW・MCALはCのまま，SW-CをRustで書く．RTEのCインターフェースへFFIでアクセスし，unsafeを低レベルのバインディングcrateに隔離する構成が紹介されている | 仕様書§6のC shim方式と同じ方向．方式自体は独自ではない | 二次情報で確認 |
| ベンダーのRust統合（AUTOSAR Classic BSW各社，AURIX向けRustコンパイラ） | ASIL D適格とされるRustコンパイラと，AUTOSAR Classic BSWへのRust SW-C統合が共同発表されている | 商用で先行している．KataDriveは同じ層で競合せず，ベンダー非依存のC ABI境界と移行手順・証跡に限定する | ベンダー発表 <!-- claims-allow: CLM-ASIL-01 理由: 第三者製品の公開情報の要約であり，本OSSの主張ではない --> |
| Eclipse S-CORE | SDV向けの安全を志向したOSS基盤．0.5を2025年11月に公開，その後0.9マイルストーンを発表．v1.0で安全認証可能な状態を目指すとの記述 | 対象は高性能ECU向けの基盤であり，Classicのアプリ層判断ロジックとは層が異なる．プロセスとトレーサビリティの方式は参考にする | 確認 |
| Eclipse OpenBSW | マイコン向けのC++製基本ソフトウェア．AUTOSARのBSW/RTEはライセンス上の理由で対象外．Rust対応は検討中との記述 | AUTOSARを使わないClassic風スタック．L2に到達できない場合の統合実証の候補になり得る | 確認 |

含意: AUTOSAR Classicへの統合方式（C shim，FFIの隔離）は既に知られており，商用の解もある．KataDriveの固有性はここにはない．実証できる範囲を証拠レベルで正直に示すことが，この領域での差別化になる（E18-01）．

## 3. 要求追跡・変更影響分析・成果物生成

この領域がKataDriveの独自価値の中心であり，最も慎重な調査が必要である（E02-03）．

| 技術 | 内容 | 追跡の粒度 | Rust対応 | ライセンス | 根拠 |
|---|---|---|---|---|---|
| Sphinx-Needs | Sphinx拡張．要求などを「need」として記述し，リンクと表を生成 | 文書要素．コードは別途リンク | 言語非依存 | 未確認 | 未確認 |
| Eclipse S-CORE docs-as-code | Sphinx＋sphinx-needsによる双方向トレース．Bazelと連携するソースコードリンカで実装・テスト・文書を結ぶ．リポジトリ間のリンクにも対応．標準化とリポジトリ間統合，要求の版管理は未解決の課題と自己評価している | ファイル・コード位置 | Rustカバレッジ報告の記述あり．詳細は未確認 | 未確認 | 確認 |
| StrictDoc | 要求管理と文書化のOSS．要求とソースコード・テストの双方向トレース | ソースの範囲・関数（未確認） | 未確認 | 未確認 | 確認（機能の概要） |
| OpenFastTrace | 要求トレースのスイート．Java製．速度と自動化を志向 | ソース中のタグ | タグ方式のため言語を問わない可能性（未確認） | 未確認 | 確認（概要） |
| BMW LOBSTER / TRLC | 追跡証跡ツールと要求記述言語．Rustは第三者プラグイン（lobster-rust）で，コードのみ対応との記述 | 関数単位（未確認） | 限定的 | LOBSTERはAGPL-3.0との記述．要確認 | 確認 |
| 商用ALM（Polarion，DOORS，codebeamer等） | 要求管理，suspect link，トレーサビリティ上の影響分析 | 作業成果物間 | コードの意味解析は対象外（未確認） | 商用 | 概要のみ確認 |
| rust-analyzer / SCIP / rustdoc JSON | Rustコードの意味情報（定義・参照・型）を得る基盤 | シンボル | 対象そのもの | 未確認 | 未確認 |
| cargo-semver-checks | 公開APIの破壊的変更の検出 | 公開API | 対象そのもの | 未確認 | 未確認 |

既存技術で得られるもの（現時点の理解）:

- 要求→コード位置→テストのリンクと，その欠落の検出，対応表の生成
- 要求や文書が変わったときのsuspect link（リンクの両端を見直せ，という通知）
- Rustコードの定義・参照関係

既存技術で得られないと見込むもの（仮説．E02-03で検証する）:

- 「要求LGT-003を実装する遷移Fault→Off」のような，型・バリアント・遷移の粒度での意味ノード
- 2つのコミットの差分から，辺の種類ごとの規則で影響を伝播させ，根拠経路と解析不能範囲を明示する分析
- 上記と，状態図・対応表・検証レポートの再生成，証跡のコミット・構成・ツール版への結び付けを一つのデータモデルで行うこと

反証条件: 既存の追跡ツールとrust-analyzer等の組み合わせで同じ情報が得られるなら，KataDriveはグラフと追跡を自作せず，それらの接続に範囲を縮小する．

再利用の方針（暫定）: 要求の記述形式とトレース表は既存形式の採用を先に検討する（E23-01）．採用企業の要求管理ツールを正本としたまま使える経路を用意する（E23-05）．

## 4. MBD・同期言語・形式検証・ツールチェーン

| 技術 | 内容 | KataDriveとの関係 | 根拠 |
|---|---|---|---|
| Simulink / Embedded Coder，TargetLink | 車載制御の主流のモデルベース開発とCコード生成 | 代替を目指さない（非目標）．比較は環境が得られた場合のみ（E05-06） | 未確認 |
| SCADE / Lustre，Heptagon | 同期データフロー言語．形式的な意味論と検証 | 設計の参考．言語処理系は作らない（非目標） | 未確認 |
| Kani | Rustのモデル検査器（有界検査が基本．論文は関数契約・ループ契約による拡張に言及）．言語機能の多くに対応するが並行性は対象外．Ubuntu/macOSで検証．リリースごとにRustのnightlyへ同期する．ASE 2026に論文 | 不変条件の検証に利用する候補（E24）．固定ツールチェーンとの整合を確認する必要がある | 確認 |
| Creusot，Verus，Prusti | Rustの演繹的検証ツール | 調査対象．初期は採用しない見込み | 未確認 |
| Ferrocene | 適格性評価済みのRustツールチェーン．コンパイラはISO 26262 ASIL D，IEC 61508 SIL 3等で適格とされる．coreライブラリの一部がIEC 61508 SIL 2（2025年12月），ISO 26262 ASIL B（26.02.0）で認証との報道．対象ターゲットとしてArmv7E-M，Armv8-Aの記述 | 将来の移行先．適格性は対象版・ターゲット・利用条件に依存し，本OSSや生成コードを認証するものではない．MCU選定の条件になる（E04-03） | コンパイラ: 確認．coreの範囲と対象ターゲット: 二次情報 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品の公開情報の要約であり，本OSSの主張ではない --> |
| Safety-Critical Rust Consortium | Rust Foundation傘下．コーディング指針は策定の初期段階．2026年にMISRA C・CERT CのRustへの対応付けを目標とする記述．Clippyへの安全向けLintの追加がRustプロジェクトの2026年目標にある | コーディング規約の参照先．確定した規約はまだない | 確認 |
| MISRA C:2025 Addendum 6 | MISRA C:2025のRustへの適用可能性に関する文書 | Cのベースラインと，Rustの規約の参考 | 二次情報で確認 |

## 5. 差別化の暫定結論

1. ドメインコア（型，状態遷移，Port）は通常のRustと既存crateで実現できる．ここに独自性を求めない
2. AUTOSAR統合の方式は既知で，商用の解がある．KataDriveは証拠レベルを区別した実証と段階移行の手順に限定する
3. 要求追跡は既存OSSがあり，再利用を優先する
4. 独自性の候補は，型・遷移レベルの意味的依存グラフ，根拠つき影響分析，成果物の決定的再生成，証跡の一体化である．これが既存技術の組み合わせで得られないことは，まだ示せていない
5. したがってM0の最重要の成果は，E02-03（追跡・影響分析ツールの調査）とE02-05（自作・再利用・接続の判断）である

## 6. 名称について

「KataDrive」「katadrive」でソフトウェア・クレート・商標を検索した範囲では，同名のプロジェクトは見つからなかった．商標データベースは未調査である（E27-03）．

## 出典（2026-12-07に検索で確認）

- AUTOSAR AP EXP ARARustApplications R24-11: https://autosar.org/fileadmin/standards/R24-11/AP/AUTOSAR_AP_EXP_ARARustApplications.pdf
- AUTOSAR Classic Platform: https://autosar.org/standards/classic-platform
- AUTOSAR FAQ（パートナーシップ）: https://www.autosar.org/faq
- AUTOSAR Associate Partner [Light]: https://www.autosar.org/news-events/detail/lowering-the-hurdles-associate-partner-light-program-within-autosar
- Synopsys「Validation of AUTOSAR Classic ECUs Running Rust SWCs」: https://synopsys.com/blogs/chip-design/validation-of-autosar-classic-ecus-running-rust-swcs-a-safer-path-to-automotive-software.html
- Intellias「Rust AUTOSAR migration」: https://intellias.com/rust-autosar-migration/
- HighTec Rust: https://hightec-rt.com/rust
- Vector・HighTecの発表（eeNews Europe）: https://www.eenewseurope.com/en/vector-hightec-team-on-functional-safety-with-rust-and-autosar/
- Elektrobit・HighTecの発表: https://www.elektrobit.com/hightec-and-elektrobit-bundle-up-for-rust-and-autosar-classic-with-infineons-drive-core/
- Eclipse S-CORE リリース: https://eclipse-score.github.io/score/main/score_releases/index.html
- Eclipse S-CORE docs-as-code: https://eclipse-score.github.io/docs-as-code/main
- Eclipse S-CORE 双方向トレーサビリティの設計判断: https://eclipse-score.github.io/score/main/design_decisions/DR-004-infra.html
- Eclipse S-CORE Documentation & Traceability: https://eclipse-score.github.io/infrastructure/main/explanation/09-documentation-infrastructure.html
- Eclipse OpenBSW: https://projects.eclipse.org/projects/automotive.openbsw
- Veecle（GitHub）: https://github.com/veecle/veecle-pxros
- veecle-os crate: https://docs.rs/crate/veecle-os/0.1.0
- statig: https://docs.rs/statig
- OpenFastTrace: https://github.com/itsallcode/openfasttrace/blob/main/doc/user_guide.md
- StrictDoc: https://strictdoc.readthedocs.io/en/stable/strictdoc_20_L1_Open_Requirements_Tool.html
- BMW LOBSTER: https://github.com/bmw-software-engineering/lobster/wiki
- BMW TRLC: https://www.github.com/bmw-software-engineering/trlc
- Kani: https://model-checking.github.io/kani/limitations.html
- Kani論文（arXiv 2607.01504）: https://arxiv.org/abs/2607.01504
- Ferrocene 適格性の発表: https://ferrous-systems.com/blog/officially-qualified-ferrocene/
- Ferrocene coreライブラリの認証: https://ferrous-systems.com/blog/ferrocene-libcore-news-release/
- Ferrocene 26.02.0（eeNews Europe）: https://www.eenewseurope.com/en/ferrocene-26-02-0-automotive-core-certification
- Safety-Critical Rust Consortium: https://rustfoundation.org/safety-critical-rust-consortium/
- Safety-Critical Rust Coding Guidelines: https://github.com/rustfoundation/safety-critical-rust-coding-guidelines
- Rust project goals 2026（Safety-Critical Rust）: https://rust-lang.github.io/rust-project-goals/2026/roadmap-safety-critical-rust.html
- Eclipse S-CORE Rust coding guidelines: https://eclipse-score.github.io/score/main/contribute/development/rust/coding_guidelines.html
