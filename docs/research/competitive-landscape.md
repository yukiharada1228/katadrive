# 既存技術・競合の調査（統合版）

状態: 統合版（2026-12-07）．Issue E02-05（#40）で，初期調査（計画立案時）とE02-01〜E02-04の詳細調査（`docs/research/landscape/*.md`）を統合した．各領域の詳細・一次情報の確認方法・出典は詳細調査の文書を正本とし，本書はその要約と，初期調査からの訂正，差別化の結論を示す．仕様書§2の `research/landscape.md` および§15.4の `docs/research/initial-survey.md` は，本書と `landscape/`・`industrial-requirements.md` で代替する．

要求ID: `RES-01`（事実・推測・未確認の分離と比較），`EVAL-01`，`ABS-01`，`NG-01`〜`NG-05`．候補機能ごとの自作・再利用・接続・不採用の判断は [`build-reuse-integrate.md`](build-reuse-integrate.md)，その決定の記録は [ADR-0002](../adr/0002-differentiation-and-reuse.md) にある．

## 読み方

各記述に根拠の区分を付けた．詳細調査の文書はこれをさらに細分化している（例: 一次確認，公式ページ要約，検索要約のみ，確認（机上実験））．本書の区分は次の3つに集約したものである．

- **確認**: 2026-12-07に公開ページ・リポジトリ・レジストリ等で記述を確かめた．一次文書の全文を読んだものと検索結果の要約によるものが混じる．区別は詳細調査の該当箇所を参照する
- **ベンダー発表**: 出典が当事者のプレスリリースや製品ページであり，第三者による裏付けを確認していない
- **未確認**: 確認できなかった，または調べていない．計画作成者の事前知識に基づく記述を含む

版やライセンスは変わり得る．M3・M5・M7の開始時に再確認する．ライセンスの法的評価は行っていない．

| 詳細調査 | 範囲 | Issue |
|---|---|---|
| [`landscape/rust-embedded.md`](landscape/rust-embedded.md) | Rust組み込み・状態機械エコシステム | E02-01 |
| [`landscape/automotive-platforms.md`](landscape/automotive-platforms.md) | 車載基盤OSS・AUTOSARのRust連携 | E02-02 |
| [`landscape/traceability-impact.md`](landscape/traceability-impact.md) | 要求追跡・変更影響分析・成果物生成 | E02-03 |
| [`landscape/mbd-verification.md`](landscape/mbd-verification.md) | MBD・同期言語・形式検証・適格ツールチェーン | E02-04 |

## 1. Rust組み込み・状態機械

詳細: [`landscape/rust-embedded.md`](landscape/rust-embedded.md)．

| 技術 | 対象層 | ライセンス | 実行時の性質 | KataDriveとの関係（判断ID） | 根拠 |
|---|---|---|---|---|---|
| embedded-hal 1.0 | HALのtrait | MIT OR Apache-2.0 | traitのみ，no_std | 再利用（F-07）．Portで汎用HALを再発明しない | 確認 |
| RTIC 2.x | 割り込み駆動の並行実行フレームワーク | MIT OR Apache-2.0 | 静的，動的確保に依存しないとプロジェクトが主張 | 再利用（F-08）．MCU統合の実行基盤候補 | 確認（主張はプロジェクト自身のもの） |
| Embassy | async組み込みランタイムとHAL | MIT OR Apache-2.0 | no_std．executorはホストでも動かせる | 再利用（F-08） | 確認 |
| statig 0.4.1 | 階層型状態機械 | MIT | no_std，ヒープ確保なし．0.4.1の `async` featureは追加依存なし | 再利用（F-04）．ベースラインDの第一候補．KataDriveの依存にはしない | 確認 |
| smlang 0.8.0 | 遷移表DSL（手続きマクロ） | MIT OR Apache-2.0 | no_std．入力状態のワイルドカード・パターン．階層状態の記述はない | 再利用（F-04）．ベースラインDの代替候補 | 確認 |
| rust-fsm，finny | 状態機械DSL・ビルダー | MIT／MIT OR Apache-2.0 | rust-fsmはMermaid図を生成 | 候補外（状態データの扱い等が未確認） | 確認 |
| typestate，sm | Typestate・状態機械 | MIT OR Apache-2.0 | — | 候補外（リポジトリがarchived）．Typestateは通常Rustで書く（F-05） | 確認 |
| heapless | 動的確保なしのコレクション | MIT OR Apache-2.0 | no_std | 再利用（F-02，必要時のみ） | 確認 |
| cbindgen | RustからCヘッダ生成 | MPL-2.0 | ホスト専用 | 再利用（F-18）．生成物へのライセンス上の影響は未評価 | 確認 |
| Veecle OS | アクターベースのRustランタイム | Apache-2.0 | FreeRTOS/Embassy/std上 | 不採用（F-42）．実行基盤で層が異なる | 確認 |

含意: ドメインコア（排他的な状態，検証済みの値，純粋な遷移関数）は通常のRust（`enum`，newtype＋`TryFrom`，`match`）で書ける見込みである（記述量は推測．実測はE05-03・E05-04）．KataDriveはここに独自API・crateを置かない（F-01，F-03，F-06）．

## 2. 車載基盤OSSとAUTOSARのRust連携

詳細: [`landscape/automotive-platforms.md`](landscape/automotive-platforms.md)．

| 技術 | 内容 | KataDriveとの関係（判断ID） | 根拠 |
|---|---|---|---|
| AUTOSAR AP「Explanation of ARA Applications in Rust」（Document ID 1079） | Adaptive Platform向けのRustの説明文書．R23-11が初版，R24-11・R25-11は内容変更なし | 無関係（初期対象はClassicのアプリ層） | 確認 |
| AUTOSAR CPのRust文書 | R24-11・R25-11のCPリリース概要に「Rust」の語はない | Classic上のRustは標準のRTEのC APIをFFIで呼ぶ実装上の工夫として扱われている（推測） | 確認（リリース概要の範囲．仕様書本文は未確認） |
| AUTOSAR WG-SAF内のRustサブグループ | 2022年4月にAP向けの説明とコーディング指針案を目的に発足 | 動向を追う．Classicへの拡張は一次資料で裏付けられなかった | 確認（公式ページ要約）．Classicへの拡張は未確認 |
| Classic上のRust SW-C（ハイブリッド構成） | RTE・BSW・MCALはCのまま，SW-CのRunnableをRustで書き，RTEのC APIへFFIで接続．FFI宣言を低レベルのcrateに隔離 | 仕様書§6のC shim方式と同じ．方式に独自性はない．例題用の最小のC shimとmock RTE（L1）だけを作る（F-31） | ベンダー発表 |
| 商用のRust統合（HighTec，Vector，Elektrobit，Synopsys Silver等） | ASIL D適格とされるRustコンパイラ，Classic BSWとRust SW-Cの統合，仮想ECU | 接続（F-32）．入手はE03-03．性能・安全面の主張はすべて第三者の検証がない | ベンダー発表 <!-- claims-allow: CLM-ASIL-01 理由: 第三者製品のベンダー発表の要約であり，本OSSの主張ではない --> |
| Eclipse S-CORE | 高性能ECU向けのOS上のミドルウェア．Apache-2.0（本体リポジトリ）．各リリースはQM水準で安全認証済みではなく，v1.0は2026年12月が目標とされる | 不採用（F-42．層が異なる）．docs-as-code（要求追跡）は§3で比較 | 確認 |
| Eclipse OpenBSW | マイコン向けのC++製BSW．Apache-2.0．AUTOSARのBSW/RTEを含まない | L2に届かない場合の統合実証先の候補．AUTOSAR互換の証拠にはならない | 確認（AUTOSAR層を含まない理由は検索要約のみ） <!-- claims-allow: CLM-AUT-03 理由: 互換の証拠にならないことを述べる否定文であり，互換を主張していない --> |
| autosar-data | ARXMLを読み書きするRust crate | 再利用（F-33，必要時．E27-02の確認後） | 確認 |
| Trampoline，ERIKA v3，autoas/as | OSEK/VDX風のOSS | 代替の統合実証先の候補．GPL系のため取り込まない．INT-04の代替にはならない | 確認（ERIKAは検索要約のみ） |

含意: Classicへの統合方式は既知で，商用の解が発表されている．KataDriveはRTE・BSW・OSを作らず（F-30，NG-01），証拠レベルL0〜L4を区別した記録（E18-01）と，例題の標準非依存のC ABI境界（F-28）に限定する．「Classic上でRustを動かせる」ことは差別化にならない．

## 3. 要求追跡・変更影響分析・成果物生成

詳細: [`landscape/traceability-impact.md`](landscape/traceability-impact.md)．

| 技術 | 内容 | 追跡の粒度（Rust） | ライセンス | KataDriveとの関係（判断ID） | 根拠 |
|---|---|---|---|---|---|
| StrictDoc | 要求管理・文書化（SDoc形式）．doc comment内の `@relation` でRustのモジュール・関数・enum・バリアント・`match` の腕へ結び付ける．cargo-nextestのJUnit XMLを取り込む | バリアント，`match` の腕まで（腕の意味は解釈しない） | Apache-2.0 | 再利用の第一候補（F-17，F-20） | 確認（一次文書・ソース） |
| Sphinx-Needs＋sphinx-codelinks | 文書内の要求（need）とソースコメントからのリンク | enum・関数まで（バリアント・腕は対象外） | MIT（codelinksはMIT AND Apache-2.0 WITH LLVM-exception） | 再利用の第二候補（F-17，F-20） | 確認（ソース） |
| Eclipse S-CORE docs-as-code | Sphinx＋sphinx-needs．`req-Id:` コメントでコードを要求へ結ぶ．標準化・リポジトリ間統合・要求の版管理を未解決の課題と自己評価 | コメントの位置とビルドターゲット | Apache-2.0 | Sphinx-Needs系の採用企業向けの入力経路（F-21） | 確認 |
| OpenFastTrace | 要求トレースのスイート（Java）．仕様項目のリビジョンを上げると既存リンクを無効化 | タグを書いた位置 | GPL-3.0 | 方式を参考にし，要求側のsuspectは接続（F-15）．ツールは組み込まない | 確認 |
| BMW LOBSTER，lobster-rust，TRLC | 追跡証跡レポートと共通交換形式（JSON），Rust変換（関数単位．状態は「suspended」），要求記述言語 | 関数まで | AGPL-3.0，BSD-3-Clause，GPL-3.0 | 交換形式での出力は接続候補（F-22）．法務確認まで保留 | 確認 |
| 商用ALM（Polarion，DOORS Next，codebeamer） | work item間のリンクとsuspect，上流・下流の伝播 | 作業成果物間．コードの意味解析は確認できず | 商用 | 接続（F-15，F-21）．コード連携の範囲は未確認 | 確認（検索要約）・ベンダー発表 |
| rust-analyzer／SCIP | Rustのシンボル・参照の索引 | シンボル・出現 | MIT OR Apache-2.0／Apache-2.0 | パーサ・参照の基盤として再利用候補（F-09．方式はE11-02） | 確認（ソース） |
| rustdoc JSON | 公開APIの項目一覧．関数本体（`match` の腕）を含まない．出力に不安定オプションが必要 | 型・バリアント | Rust本体と同じ | 主入力にはしない | 確認（机上実験） |
| cargo-semver-checks | rustdoc JSONによる公開APIの破壊的変更の検出（`enum_variant_added` 等） | 公開API | Apache-2.0 OR MIT | 変更種の入力として接続（F-12） | 確認（ソース） |
| RustyRTS（研究） | Rust向けregression test selection（モジュール・関数単位） | 関数まで．要求へは伝播しない | 未確認 | テスト選択は不採用（F-14） | 確認（検索要約） |

既存技術で得られるもの: 要求とRustのバリアント・`match` の腕のリンク（StrictDoc），要求の意味変更による既存リンクの無効化（OpenFastTrace，商用ALM），追跡レポートへのコミット・ブランチ情報の付与（LOBSTER），関数単位の変更→影響テスト（RustyRTS），公開APIの変更種の検出（cargo-semver-checks）．

既存技術で得られないと判断したもの（調査範囲で見つからなかった．存在しないことの証明ではない）:

| ID | 内容 | KataDriveの判断 |
|---|---|---|
| GAP-01 | `match` の腕を遷移元・遷移先・イベント・ガードとして解釈し，ワイルドカード腕による暗黙の遷移の増減を報告する | 自作（F-10） |
| GAP-02 | コード差分を起点に，辺の種類ごとの規則で要求・テスト・生成物へ影響を伝播させ，根拠経路を出す | 自作（F-11，F-13） |
| GAP-03 | 解析できなかった範囲を `unknown` として明示し，無影響と区別する | 自作（F-13） |
| GAP-04 | 遷移から状態図・対応表を決定的に再生成し，陳腐化と来歴を一つのデータモデルで扱う | 自作（F-16，F-24） |

各GAPの反証条件は [`landscape/traceability-impact.md`](landscape/traceability-impact.md) §7，自作機能ごとの反証条件は [`build-reuse-integrate.md`](build-reuse-integrate.md) §3にある．

## 4. MBD・同期言語・形式検証・ツールチェーン

詳細: [`landscape/mbd-verification.md`](landscape/mbd-verification.md)．

| 技術 | 内容 | KataDriveとの関係（判断ID） | 根拠 |
|---|---|---|---|
| Simulink／Embedded Coder，TargetLink | 車載制御の主流のモデルベース開発とCコード生成．提供者が適格化キットや認証書を用意していると発表 | 不採用（F-39，NG-03）．比較は環境が得られた場合のみ（E05-06） | ベンダー発表 |
| SCADE Suite／KCG，Lustre，Kind 2，Heptagon | 同期データフロー言語とその検査器・コード生成器 | 不採用（F-40，NG-05）．「1周期ごとの純粋な遷移」の意味論は設計の参考にとどめる | ベンダー発表・確認（検索要約）．Lustre V6のライセンスは未確定 |
| Kani | 有界モデル検査（CBMC）．関数契約・ループ契約で拡張．並行性は対象外．no_stdに対応．特定日付のnightlyに固定．MIT/Apache-2.0 | 接続（F-35）．VFY-03の第一候補（条件付きの予備判断．E24-02） | 確認 |
| Creusot，Verus，Prusti | 演繹的検証．LGPL-2.1，MIT，MPL-2.0．いずれも特定のツールチェーンに固定 | 不採用（F-36，初期） | 確認（制約の一部は二次情報） |
| Ferrocene | 適格性評価済みとされるRustツールチェーン．Qualification Planの要約ではISO 26262でTCL 3／ASIL D，IEC 61508でツールクラスT3．Qualifiedターゲットは7種（開発ブランチの文書）で，適格なホストはx86-64 Linux（glibc）．core・allocの部分集合がIEC 61508 SIL 2，ISO 26262 ASIL B（SEooC）で認証との記述 | 再利用の候補（F-38．将来の移行先．購入はオーナー承認事項）．適格性は版・ターゲット・ホスト・利用条件に依存し，KataDriveや生成コードを認証するものではない | 確認（開発ブランチの未署名草稿の要約を含む）・ベンダー発表 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品の公開情報の要約であり，本OSSの主張ではない --> |
| Safety-Critical Rust Coding Guidelines，MISRA C:2025 Addendum 6，SAE JA1020 | Rustのコーディング指針（策定中）と関連文書 | 再利用（F-37）．確定した業界規約はまだなく，Clippyの既定Lintを暫定方針にする | 確認（指針のREADME）・二次情報 |

## 5. 差別化の結論（E02-05）

1. ドメインコア（型，状態遷移，Port）は通常のRustと既存crateで実現できる見込みである．ここに独自性を求めず，独自API・crateを作らない（F-01，F-03，F-05，F-06）
2. AUTOSAR統合の方式は既知で，商用の解が発表されている．KataDriveはRTE・BSW・OSを作らず，証拠レベルを区別した記録と，例題のC ABI境界・最小のC shimに限定する（F-28，F-30，F-31）
3. 要求追跡（要求形式，リンク記法，レポート）は既存OSSがRustのバリアント・`match` の腕の粒度まで提供しており，再利用する（F-17，F-20）．初期調査の「型・遷移の粒度の意味ノードはKataDriveだけ」という仮説は，リンクの粒度については誤りだった
4. KataDriveの固有価値の候補はGAP-01〜04に絞られる: `match` の腕を遷移として解釈すること，コード差分からの根拠経路つきの影響伝播，解析不能範囲の明示，遷移からの成果物生成と陳腐化・来歴の一体化．これが工数上の価値を持つかは未測定であり，EVAL-01の比較実験で判定する
5. 差分の判断で最も弱い点は，商用ALMのコード連携（GAP-02）が未確認であること，および「ワイルドカード腕を禁止する規約＋Lint」で暗黙の遷移の多くが防げる可能性があることである．後者は，Clippyの `wildcard_enum_match_arm` がタプルを `match` する書き方では警告しなかったため（[`build-reuse-integrate.md`](build-reuse-integrate.md) §8.2），規約の書き方と，タプルパターン内のワイルドカードを検出する小さな自作Lint（Dylint等．同 §4 C10）を含めて比較対象にする

固有価値の1ページの説明，撤退・縮小の条件（R-1〜R-5）は [`build-reuse-integrate.md`](build-reuse-integrate.md) §6にある．

## 6. 初期調査からの訂正

初期調査（本書の旧版，2026-12-07）の記述のうち，詳細調査で訂正・確定したもの．

| 箇所 | 初期調査の記述 | 詳細調査の結果 | 出典 |
|---|---|---|---|
| §1 statig | async機能はstd限定 | 0.4.1では裏付けられない．「std限定」は0.3.0のREADMEの記述で，0.4.1では消えている | [RE§4「既存文書との差分」] |
| §1 embedded-hal，RTIC，Embassy | ライセンス未確認 | いずれもMIT OR Apache-2.0（crates.io） | [RE§3] |
| §1 smlang，typestate系 | 未確認 | smlangはMIT OR Apache-2.0．typestateとsmはarchived | [RE§3] |
| §2 WG-SAF-Rust | Adaptiveから始まりClassicへ拡張との記述（二次情報） | Classicへの拡張はAUTOSARの一次資料で裏付けられなかった（未確認に変更） | [AP§1.1] |
| §2 Classic向けRust文書 | 今回の検索では見つからなかった | CPのR24-11・R25-11のリリース概要に「Rust」の語はない（一次確認．仕様書本文は未確認） | [AP§1.1] |
| §2 Eclipse S-CORE | 0.5を2025年11月に公開，その後0.9 | 0.5（2025-11-06），0.7，0.9（2026-09-07），0.10（2026-11-03）．各リリースはQM水準で安全認証済みではない | [AP§2.1] |
| §3 粒度の仮説 | 型・バリアント・遷移の粒度の意味ノードはKataDriveの独自価値 | リンクの粒度はStrictDocが既に提供．独自価値の候補は遷移の意味の解釈（GAP-01）以降に限られる | [TI§0]，[TI§7] |
| §3 Sphinx-Needs，StrictDoc，OpenFastTrace | ライセンス未確認 | MIT，Apache-2.0，GPL-3.0 | [TI§3.1] |
| §3 LOBSTER | AGPL-3.0との記述．要確認 | AGPL-3.0を確認．lobster-rustはBSD-3-Clauseで状態は「suspended」 | [TI§3.1]，[TI§4.5] |
| §3 rust-analyzer／SCIP，cargo-semver-checks | 未確認 | ライセンスと出力の範囲を確認．rustdoc JSONは関数本体を含まない | [TI§4.7]，[TI付録A] |
| §4 Ferrocene IEC 61508 | SIL 3等で適格 | 2023年の発表とREADMEはSIL 4，Qualification PlanはツールクラスT3．「SIL 3」の出典は見つからなかった | [MV§7] |
| §4 Ferrocene 対象ターゲット | Armv7E-M，Armv8-A（二次情報） | Qualifiedターゲット7種を一次情報で確認．26.02.0の記述との食い違いが残る | [MV§4.2] |
| §4 Creusot，Verus，Prusti，MBD・同期言語 | 未確認 | ライセンス・固定版・位置付けを確認（制約の一部は二次情報） | [MV§2]，[MV§3] |

記号: [RE] `landscape/rust-embedded.md`，[AP] `landscape/automotive-platforms.md`，[TI] `landscape/traceability-impact.md`，[MV] `landscape/mbd-verification.md`．

## 7. 名称について

名称・商標・crate名の重複はIssue E27-03で調査した（[`../legal/name-check.md`](../legal/name-check.md)）．調査したデータベースで完全一致の衝突は見つからず，名称の継続を推奨している．本書の旧版にあった「商標データベースは未調査」は同文書で解消した．

## 出典

詳細調査の各文書の出典一覧を正とする（確認日はすべて2026-12-07）．以下は初期調査で挙げた出典で，`industrial-requirements.md` 等から参照されるため残す（2026-12-07に検索で確認）．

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
