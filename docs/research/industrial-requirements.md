# 産業界の採用要件の初期調査

状態: 初期整理（2026-12-07）．開発者インタビューは未実施であり，以下は仕様書§2・§11の採用ゲートと公開情報に基づく仮説である．業界全体の実態として断定しない．完成版はIssue E01-01〜E01-04，E03-01〜E03-04で作成する．

根拠の区分は `competitive-landscape.md` と同じ（確認／ベンダー発表／未確認）．ただし§3（E03-02で調査）は，一次/二次の区分と確認方法（本文/検索要約）を§3.0の定義で項目ごとに付ける．

## 1. 想定する採用者と判断の流れ（仮説）

| 段階 | 判断する人 | 主な関心 | KataDriveが示すべきもの |
|---|---|---|---|
| 研究用host demo | 研究開発の開発者 | 30分で試せるか，何が新しいか | チュートリアル，縦断MVP（E21-02，E14-05） |
| 既存プロジェクト内のテスト専用導入 | 開発チームのリード | 既存ビルドを壊さないか，やめられるか | 追加・撤去の手順と工数（E16-06，E03-04） |
| 非安全クリティカルなSW-CのPoC | ECU統合担当，アーキテクト | C ABI，RTEとの接続，性能 | ABI契約，証拠レベル，性能測定（E16，E18，E17） |
| パートナーとの評価 | 品質・安全担当，調達 | ライセンス，ツールチェーン，保守，プロセス適合 | ライセンス監査，SBOM，保守方針，証跡の対応付け（E27，E22） |
| 安全関連の適用検討 | 安全管理者 | 適用範囲，前提，ツール信頼性 | 安全スコープ，統合マニュアル，予備分析（E25） |

各段階で既存の方法へ戻せること，導入と撤去の費用を記録することが仕様書§11の要求である．

## 2. 採用ゲート（仕様書§2）と判定方法の案

| ID | ゲート | 判定方法の案（暫定） | 証拠 | 担当Issue |
|---|---|---|---|---|
| AG-01 | 既存ビルドへの追加が小さい | 追加するファイル数・手順数・追加ツール数を実測し，撤去で元に戻ることを確認する | 統合例と計測記録 | E03-01 E16-06 |
| AG-02 | C ABIで境界が明確 | 公開ヘッダ，ABI契約（型・レイアウト・エラーコード・版），異常入力テストが存在する | ABI契約書とテスト結果 | E16-01 E16-03 |
| AG-03 | 依存ライセンスが承認可能 | 許可リストによる自動検査が通り，SBOMが提供される | CIログ，SBOM | E27-01 E27-04 |
| AG-04 | ターゲット性能予算が明確 | 絶対予算と比較対象に対する増分を実装前に登録し，ターゲットで測定する | 性能予算書，測定結果 | E06-06 E17-05 |
| AG-05 | 要求・テスト・成果物を追跡可能 | 追跡率と孤立リンクの検査がCIで動作する | 追跡レポート | E23-02 E23-04 |
| AG-06 | 保守と障害対応の方針が存在 | 保守対象版，応答目標，障害対応手順が文書化されている | 保守方針 | E22-03 E21-01 |

閾値は現時点で根拠がない．E03-01で暫定値を置き，インタビュー（E01-03）と実測の後に更新する．

「AUTOSAR対応」は全ての企業に必須という意味ではなく，対象とするClassic環境へ導入する場合の要件である（仕様書§2）．

## 3. 調達・ツールチェーン・プロセスに関する要件（公開情報，E03-02）

状態: E03-02の調査結果（確認日 2026-12-07）．公開情報だけに基づく．ISO 26262，Automotive SPICEの有償・会員向け原文には当たっていない．規格の原文は転載せず，要約と出典だけを示す．後続のE04-03（ツールチェーン・MCU選定）は§3.2を，E25-01（安全スコープ）とE25-05（ツール信頼性評価の予備分析）は§3.3と§3.4を入力として参照する．

### 3.0 根拠の区分と確認方法

各要件に次の3つを付ける．

- **区分**: 「一次」は発行主体自身の文書（規格団体・Rustプロジェクト・ツールベンダー自身のWebサイト，リポジトリ，公開文書）．ベンダーの一次情報は自己表明であり，第三者が検証した事実ではない．「二次」は報道，第三者の解説，ツールベンダーによる規格の解説．
- **確認方法**: 「本文」はページを取得し，その内容（取得ツールによる要約を含む）を確認したもの．「検索要約」は検索結果の要約しか読めていないもの．後者は未確認として扱い，利用前に本文で再確認する．
- **出典**: §3.9の出典番号［S1］〜．確認日は全て2026-12-07．

区分が「二次」または確認方法が「検索要約」の項目は，判断の根拠とする前に一次情報で再確認する（§3.8）．

### 3.1 要件一覧

「調達時に問われ得る」とは，車載の調達・パートナー評価でこの観点の質問を受ける可能性があるという仮説を意味する．実際に問われるかはインタビュー（E01-03）で検証する．

| ID | 観点 | 公開情報から分かること | KataDriveへの影響 | 関連要求 | 区分 | 確認方法 | 出典 |
|---|---|---|---|---|---|---|---|
| PRC-01 | 適格Rustツールチェーン（汎用） | Ferroceneは，TÜV SÜDによりISO 26262（ASIL D），IEC 61508，IEC 62304（Class C）向けに適格とされたとベンダーが表明している．IEC 61508の水準はブログ（26.05.0）がSIL 3，リポジトリのREADMEがSIL 4と記載し，一致しない．ソースはMIT/Apache-2.0で公開，バイナリと顧客向け文書は有償サブスクリプション（1ユーザーあたり€25/月または€240/年との記載） | 適格性は対象版・ターゲット・利用条件（安全マニュアルの制約）に依存する．KataDriveや生成コードを認証するものではない．価格と契約はプロジェクトオーナーの承認事項 | OPS-01，SAF-02 | 一次 | 本文 | S1，S2，S4 |
| PRC-02 | 適格ツールチェーンの対象ターゲット | 公開文書（`main`ブランチ版のユーザーマニュアル）は，qualifiedとして `aarch64-unknown-none`，`armv7r-none-eabihf`，`thumbv7em-none-eabi(hf)`，`thumbv8m.main-none-eabi(hf)`，`x86_64-unknown-linux-gnu` を挙げる．26.02.0のリリースノートは `thumbv7em-m4-none-eabihf`（Cortex-M4）と `aarch64-a53-none`（Cortex-A53）を新たなqualified targetとし，26.05.0の発表は `thumbv7em-none-eabihf` と `aarch64-unknown-none` を特定の `-C target-cpu`（cortex-m4，cortex-a53）に限ってqualifiedとする．TriCore（AURIX）やRH850は一覧にない | ターゲット名とCPU指定の条件が版ごとに変わっている．どの版でどのターゲット・CPUが適格かは，採用する版の安全マニュアルで確認する必要がある（公開の`main`版は開発中で不完全な場合があると明記されている） | OPS-01 | 一次 | 本文 | S3，S4，S5 |
| PRC-03 | 認証済み標準ライブラリ | Ferroceneは `core` の一部をIEC 61508（SIL 2，25.11.0）とISO 26262（ASIL B，26.02.0）で認証したと表明している．認証済み関数数は26.02.0で2,903から5,169へ増えたとの記載．26.05.0では `core::fmt` と `panic!()` を追加し，認証外の機能の利用を警告する `ferrocene::unvalidated` Lintを導入したとの記載 | 認証範囲は `core` の一部でありASIL Bまで．コアが使う `core` のAPIが認証範囲に入るかは，対象版の一覧で個別に確認する．`alloc`・`std` は範囲外と考えられる（未確認） | CORE-01，SAF-02 | 一次 | 本文（S4），検索要約（S2の関数数，S6） | S2，S4，S6 <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない --> |
| PRC-04 | 特定マイコン向け適格Rustコンパイラ | HighTecはInfineon AURIX（TC3x/TC4x）向けにISO 26262 ASIL Dで適格とするRustコンパイラを提供していると表明している．評価版は登録制で30日間．商用価格は非公開．認証機関は製品ページに記載がない | AURIXを選ぶ場合はupstream Rustに対応ターゲットがないため，商用コンパイラが前提になる．評価用の入手は登録と承認が必要 | OPS-01 | 一次（ベンダー表明） | 本文 | S7，S8 |
| PRC-05 | upstream Rustのターゲット保証水準 | Rustの公式文書では，Cortex-M・Cortex-R・AArch64ベアメタル・RISC-Vベアメタルの主要ターゲットはTier 2（ビルドは保証，テストは常には実行されない）．x86_64 LinuxはTier 1（動作を保証）．TriCoreのターゲットは一覧にない | 組込みターゲットのコード生成は，upstreamではテストで保証されない．ターゲット上の回帰テストをKataDrive側のCIまたは実機手順で持つ必要がある | OPS-01，RT-02 | 一次 | 本文 | S9 |
| PRC-06 | LTS・サポート期間（upstream） | Rustは6週間ごとに安定版を出し，サポートするのは最新の安定版だけである．LTSの仕組みはない．Rustプロジェクトのブログは，安全関連の利用者がツールチェーンを固定する一方で，依存crateが最新コンパイラを要求するとダウングレードの負担が大きいと報告し，LTSとMSRVの慣行を提案している | upstreamだけでは車載の製品寿命に見合う保守を得られない．KataDriveはMSRVを明示し，依存crateのMSRVとの整合を検査する必要がある（OPS-01の固定ツールチェーン） | OPS-01，AG-06 | 一次 | 本文（ブログ），検索要約（リリースチャネルの記述） | S10，S11 |
| PRC-07 | LTS・サポート期間（適格ツールチェーン） | Ferroceneのサブスクリプションは「現在と将来のサポート対象の全版」と基本サポートを含むとの記載があるが，各版のサポート期間は公開ページで確認できなかった | 調達側はツールの保守期間を問う可能性が高い（仮説）．Ferroceneの版ごとのサポート期間は未確認であり，顧客向け文書または問い合わせ（承認後）で確認する | AG-06，OPS-01 | 一次 | 本文（期間の記載なし） | S2，S12 |
| PRC-08 | Rust向けコーディング指針 | Safety-Critical Rust Consortiumのコーディング指針はRust Foundationのリポジトリで策定中で，MIT/Apache-2.0（文書はCC BY 4.0）．Rustプロジェクトの2026年目標に，安全向けLintをClippyに置く目標がある．2026年にMISRA C・CERT CをRustへ対応付ける目標があるとの記述は，第三者（Eclipse S-CORE）の文書と検索要約で確認しただけである．確定版の公開は確認できなかった | 確定した業界標準の規約はまだない．KataDriveのLint方針は暫定とし，Consortiumの指針の版を記録して追随する | OPS-01，ABS-01 | 一次（指針・目標），二次（MISRA対応付けの目標） | 本文（リポジトリ），検索要約（目標とS-CORE） | S13，S14，S15 |
| PRC-09 | MISRAとRustの対応 | MISRA C:2025のAddendum 6はMISRA C:2025のRustへの適用可能性を扱う文書とされる．ただし公開時期と内容はMISRAの一次情報で確認できていない．SAEは2026年3月にRustの安全・サイバーセキュリティに関する推奨プラクティスJA1020を発行した（検索要約） | Cの部分（ABI境界，テストハーネス）はMISRA Cが参照基準になり得る．Rust部分の規約との対応表は，Addendum 6とConsortium指針の確認後に作る | OPS-01 | 二次 | 検索要約 | S16，S15，S17 |
| PRC-10 | Automotive SPICEの版と入手 | VDA QMCの公開ページに，Automotive SPICE 4.1（2026年8月），4.0（2023年11月，旧版），Automotive SPICE for Cybersecurity 2.0（2025年3月）のPDFが掲載されている．翻訳は参考で英語版が正とされる．ガイドラインは有償の印刷物．PDFの利用条件はページに記載がなく未確認 | 評価の基準とする版は4.1を候補とする．PDFの再配布・引用の可否はE27-02で確認する | GOV-01 | 一次 | 本文 | S18 |
| PRC-11 | Automotive SPICEの追跡性 | 解説によれば，4.0では追跡性（作業成果物間のリンクがあること）と一貫性（内容が整合していること）を区別し，双方向トレーサビリティの基本プラクティスが一貫性の基本プラクティスに統合された．変更要求は影響を受ける作業成果物まで追跡可能であることが求められ，双方向の追跡は影響分析を支えるとされる．リンクの存在だけでは内容の一貫性を示さないとの指摘がある | KataDriveの追跡・影響分析は作業成果物の作成とレビューを支援できるが，一貫性の判断と組織のプロセス評価を代替しない．追跡リンクは「存在」と「内容の確認済み」を区別して記録する | VFY-02，EVD-01，AG-05 | 二次 | 検索要約 | S19，S20，S21 |
| PRC-12 | ISO 26262のツール信頼性評価 | 解説によれば，ISO 26262-8の第11節は，出力を完全には確認できないソフトウェアツールの誤動作が見逃されるリスクを下げるための要求である．ツールの影響（TI）と誤りの検出可能性（TD）からツール信頼度（TCL1〜3）を決め，TCL2・3では使用実績，開発プロセスの評価，ツールの妥当性確認，安全規格に沿った開発のいずれかの適格化を行う．Ferroceneの評価計画は第11節の計画・分析・適格化の各段階に沿っている | 評価は使用方法ごとに統合者が行う．KataDriveの出力を根拠に検証を省略する使い方では，TCLが上がり評価が必要になり得る（§3.3）．KataDriveがTCLを判定・主張することはしない | SAF-02 | 一次（Ferrocene評価計画），二次（規格の解説） | 本文（評価計画），検索要約（解説） | S22，S23，S24 |
| PRC-13 | SEooC（文脈外で開発される安全要素） | 解説によれば，SEooCは最終的な車両の文脈を知らずに開発される要素であり，想定する使用条件（ASIL，タイミング，安全機構など）を前提として文書化し，統合者が統合時にその前提の妥当性を確認する．前提が成立しなければ影響分析を行う．ISO 26262-10（ガイドライン）が扱うとされる | KataDriveの生成コードやランタイムを安全関連に使う場合，SEooCとして前提を文書化する道があり得るが，現時点では対象外（E25-01で位置付けを検討）．安全専門家の評価なしにSEooCとして開発済みと主張しない | SAF-01，SAF-02 | 二次 | 検索要約 | S25，S26 |
| PRC-14 | 第三者crate・非同期ランタイム | Rustプロジェクトのブログによれば，安全関連の利用者は高い完全性水準（ASIL B以上）で第三者crateを正当化しにくく，書き直す・取り込む・差し替え可能な境界の後ろに置くといった対応をしている．非同期ランタイムの適格化は未解決とされる | コアの依存は最小にし，依存ごとにライセンス・保守状況・置換可能性を記録する（AG-03，OPS-01のSBOM）．コアにasyncランタイムを要求しない | AG-03，OPS-01，CORE-01 | 一次 | 本文 | S11 |

### 3.2 MCU選定に影響する制約（E04-03への入力）

- 適格Rustツールチェーンを将来使う可能性を残すなら，評価用MCUのアーキテクチャは公開情報上Ferroceneの適格対象に含まれるもの（Armv7E-M Cortex-M4，Armv8-A Cortex-A53，Armv7-R，Armv8-M Mainline）から選ぶのが候補になる（PRC-02）．ただし対象の範囲は版ごとに変わっており，採用する版の安全マニュアルで確認するまで「互換性未確認」と記録する．
- Ferroceneの適格範囲は `-C target-cpu` の指定に限定される場合がある（26.05.0ではcortex-m4，cortex-a53）．同じアーキテクチャでも，Cortex-M7やCortex-M33を使う評価ボードは適格対象と一致しない可能性がある（PRC-02）．
- Infineon AURIX（TriCore）はupstream RustとFerroceneの対象一覧にない．Rustで扱うにはHighTec等の商用コンパイラが前提となり，評価版の登録・商用ライセンスの承認が必要になる（PRC-04，PRC-05）．
- Renesas RH850 等，ほかの代表的な車載マイコンについての適格Rustツールチェーンは今回の調査では確認していない（未確認）．
- upstream Rustの組込みターゲットはTier 2で，テストの実行は保証されない．選定MCUのターゲットでCIのビルドと実機（または命令セットシミュレータ）での回帰テストを用意する必要がある（PRC-05）．
- 認証済み `core` の範囲はASIL Bまでで一部の関数に限られる．コアは `no_std`・allocator不要（CORE-01）とし，使用する `core` APIを列挙できるようにしておくと，将来の範囲確認が容易になる（PRC-03）． <!-- claims-allow: CLM-ASIL-04 理由: 第三者製品・文献の公開情報の要約，または否定の文脈であり，本OSSの主張ではない -->
- Ferroceneの版はupstreamより遅れて追随する（26.05.0はRust 1.95.0までの変更を含むとの記載）．KataDriveのMSRVを最新安定版に合わせると，適格版で使えない機能を使う可能性がある．MSRVは「選定時点のFerrocene最新版が含むRust版以下」を候補とする（PRC-01，PRC-06）．
- 適格ツールチェーンと評価ボードの入手には費用と承認が必要である（Ferroceneのサブスクリプション，HighTecの商用ライセンス，ボード購入）．いずれもプロジェクトオーナーの承認事項であり，本Issueでは購入も問い合わせもしない．
- ホスト側の検証は `x86_64-unknown-linux-gnu`（upstream Tier 1，Ferroceneでもqualified）を基準にするのが無理が少ない（PRC-02，PRC-05）．

### 3.3 ツール信頼性評価が必要になり得るKataDriveツール（E25-05への入力）

この表は候補の列挙であり，TI・TD・TCLの分類を確定するものではない．評価の要否は，利用者が自らの安全ライフサイクルの中で使用方法に応じて判断する（PRC-12）．KataDriveは「評価済み」「評価不要」を主張しない．コマンド名は仕様書§19.1の候補に従う．

| ツール | 出力 | 誤りが安全関連の成果物に入り得る経路 | 評価が必要になり得る使い方 | 必要性を下げ得る使い方（仮説，E25-05で検討） |
|---|---|---|---|---|
| `katadrive check` | 要求リンク・禁止依存・構成の検査結果 | 誤って「合格」を出すと，依存違反や孤立要求が見逃される | 検査結果を根拠に人手のレビューや依存監査を省略する | 結果を参考情報とし，レビューと独立した依存監査を残す |
| `katadrive graph` | 意味的依存グラフ | 辺の欠落が影響分析と生成物の誤りにつながる | グラフを要求・設計の対応の正本として審査に使う | 未解析範囲を明示し，正本は既存の要求管理に置く |
| `katadrive impact` | 影響先・根拠経路・再検証計画 | 影響の見落としにより再検証が漏れる | 再検証範囲を影響分析の結果だけで絞る | 参考情報とし，フル回帰テストを省略しない（仕様書§17.2の保守的方針） |
| `katadrive generate`（状態図・対応表） | 設計成果物・要求対応表 | 生成物と実装の不一致がレビューで見逃される | 生成物を作業成果物として提出し，実装との照合を省略する | 生成元と生成物の陳腐化検査を行い，レビューで実装と照合する |
| `katadrive generate`（テスト候補・検証ハーネス） | テストコード | 誤ったオラクルにより誤った実装が合格する | 生成テストの合格を検証の証拠とする | 独立したオラクルと手書きの反例を必須とする（GEN-02，仕様書§7） |
| `katadrive export --target c-abi`（および将来の `autosar`） | 製品に入るC ABI・RTE接続コード | 生成コードの誤りが直接製品に入る | 生成コードを製品ソフトウェアに組み込む | 生成コードを通常のコードと同様に検証する．この経路はTCLが高くなり得る最有力の候補 |
| `katadrive test` | テスト実行結果の収集 | 失敗を成功として集計する | 集計結果だけを検証の記録とする | 元のテストランナーの出力を保存し照合する |
| `katadrive verify` | Kani等の検証結果と証跡 | 仮定・探索上限の取り違えにより未検証を検証済みと記録する | 形式検証の結果を検証の根拠とする | 仮定・上限・ツール版を証跡に残し，検証ツール自体の評価は別に扱う |
| `katadrive simulate` | シナリオ再生の結果 | シミュレーションと実機の差を見逃す | SIL結果で実機・HIL試験を省略する | 実機・HILの代替としない（仕様書§19.2） |
| `katadrive bench` | ROM/RAM/stack/実行時間の測定値 | 測定条件の誤りにより性能予算の超過を見逃す | 測定値をWCETや資源予算の根拠とする | 観測最大値として扱い，WCETの上界とは区別する（RT-02） |
| `katadrive init` | 雛形ファイル | 雛形の誤設定が既存ビルドに入る | 雛形をレビューせずに採用する | 生成内容をレビューし，既存ファイルを保護する |
| 外部ツール（rustc/Ferrocene，Cコンパイラ，Kani，Clippy，cargo） | 機械語・検査結果 | コンパイラの誤りは製品に直接入る | 安全関連の製品ビルドに使う | 適格なツールチェーンを利用者が選ぶ．KataDriveは使用版を固定し証跡に記録する（OPS-01，EVD-01） |

### 3.4 ISO 26262（ツール信頼性評価・SEooC）とAutomotive SPICEの要点

以下は二次情報に基づく要約であり，規格の条文の正確な内容は確認していない（PRC-11〜PRC-13）．

- ツール信頼性評価は，ツールの名称ではなく使い方に対して行う．同じツールでも，出力を独立に確認するならTDが高く，確認しないならTDが低くなる，と解説されている．
- TCL1では追加の適格化が不要とされ，TCL2・3では適格化の方法（使用実績，開発プロセスの評価，妥当性確認，安全規格に沿った開発）を最高ASILに応じて選ぶ．
- ISO 26262にはソフトウェアコンポーネントの適格化（第8部）とSEooC（第10部のガイドライン）という，ライブラリや生成コードの扱いに関係し得る考え方がある．第8部の該当節番号は今回確認していない（未確認）．
- Automotive SPICEは組織のプロセス能力を評価するモデルであり，ツールは作業成果物の作成を支援するだけである．追跡リンクの存在と内容の一貫性は区別される．
- これらを踏まえ，KataDriveは「独立した安全専門家の評価なしに量産利用可・ASIL対応済み・WCET保証等を主張しない」（SAF-02）．

### 3.5 要求IDとの対応

| 要求ID | 本節で分かったこと | 後続 |
|---|---|---|
| AG-03 | 適格ツールチェーンは有償，Ferroceneのソースは MIT/Apache-2.0．安全関連では第三者crateの正当化が難しい | 依存の許可リストとSBOM（E27-01，E27-04） |
| AG-06 | upstreamにLTSはなく，Ferroceneの版ごとのサポート期間は未確認．調達側は保守期間を問う可能性がある（仮説） | 保守方針（E22-03） |
| SAF-02 | ツール信頼性評価は使い方に依存し，KataDriveの出力で検証を省略する使い方では必要になり得る | E25-01，E25-05 |
| OPS-01 | ツールチェーン固定・MSRV・ターゲット上の回帰テスト・使用版の証跡記録が必要 | E04-03 |

### 3.6 調達時に問われ得る質問（仮説，E01-02の質問票の候補）

1. 使用するRustツールチェーンの版と適格性（対象規格・水準・ターゲット・安全マニュアル）
2. 依存crateの一覧，ライセンス，SBOM
3. ツールの保守期間と障害対応の窓口
4. コーディング規約とその検査方法
5. ツール出力をどの作業成果物に使うかと，ツール信頼性評価の扱い
6. Automotive SPICEの作業成果物（追跡性・一貫性）への対応付け

### 3.7 既存の記述からの更新点

- 仕様書§13の参照のうち，VDA QMCとFerroceneの評価計画は本調査で本文を確認した（S18，S22）．
- Automotive SPICE 4.1（2026年8月）の掲載を一次情報で確認した．
- Ferroceneの適格ターゲットは，二次情報（Armv7E-M，Armv8-A）から一次情報の一覧に更新した．ただし版による差がある（PRC-02）．

### 3.8 未確認事項

- Ferroceneの採用候補版における適格ターゲット・CPU・利用制約（安全マニュアルは顧客向け文書）．
- Ferroceneの版ごとのサポート期間．
- IEC 61508の適格水準の表記の不一致（SIL 3とSIL 4）．
- HighTec Rustコンパイラの認証機関・対象Rust版・TC4xの対応状況．
- MISRA C:2025 Addendum 6の公開時期と内容，SAE JA1020の内容．
- Safety-Critical Rust ConsortiumによるMISRA C・CERT C対応付けの公開時期．
- ISO 26262-8の該当節の番号と条文の正確な要求（原文未確認）．
- Automotive SPICE PDFの利用条件（引用・再配布の可否．E27-02）．
- Renesas RH850 など他の車載マイコンの適格Rustツールチェーン．

### 3.9 出典（確認日はいずれも2026-12-07）

| 番号 | 出典 | URL | 区分 | 確認方法 |
|---|---|---|---|---|
| S1 | Ferrocene リポジトリ README | https://github.com/ferrocene/ferrocene | 一次 | 本文 |
| S2 | Ferrous Systems「Ferrocene 26.02.0」 | https://ferrous-systems.com/blog/ferrocene-26-02-0/ | 一次 | 本文 |
| S3 | Ferrocene User Manual「Targets」（`main`版） | https://public-docs.ferrocene.dev/main/user-manual/targets/index.html | 一次 | 本文 |
| S4 | Ferrous Systems「Ferrocene 26.05.0」 | https://ferrous-systems.com/blog/ferrocene-26-05-0/ | 一次 | 本文 |
| S5 | Ferrocene 26.02.0 Release Notes（`main`版） | https://public-docs.ferrocene.dev/main/release-notes/26.02.0.html | 一次 | 本文 |
| S6 | Ferrous Systems「Ferrocene libcore news release」 | https://ferrous-systems.com/blog/ferrocene-libcore-news-release/ | 一次 | 検索要約 |
| S7 | HighTec「Rust」製品ページ | https://hightec-rt.com/rust | 一次 | 本文 |
| S8 | New Electronics「HighTec unveils ISO 26262 ASIL D qualified Rust compiler for Infineon AURIX MCUs」 | https://newelectronics.co.uk/content/news/hightec-unveils-iso-26262-asil-d-qualified-rust-compiler-for-infineon-aurix-mcus | 二次 | 検索要約 |
| S9 | The rustc book「Platform Support」 | https://doc.rust-lang.org/nightly/rustc/platform-support.html | 一次 | 本文 |
| S10 | The Rust Programming Language「How Rust is Made and Nightly Rust」 | https://doc.rust-lang.org/book/appendix-07-nightly-rust.html | 一次 | 検索要約 |
| S11 | Rust Blog「What does it take to ship Rust in safety-critical?」（2026-01-14） | https://blog.rust-lang.org/2026/01/14/what-does-it-take-to-ship-rust-in-safety-critical | 一次 | 本文 |
| S12 | Ferrous Systems「Ferrocene 25.02.0」 | https://ferrous-systems.com/blog/ferrocene-25-02-0 | 一次 | 検索要約 |
| S13 | Safety-Critical Rust Coding Guidelines リポジトリ | https://github.com/rustfoundation/safety-critical-rust-coding-guidelines | 一次 | 本文 |
| S14 | Rust Project Goals 2026「Safety-critical lints in Clippy」 | https://rust-lang.github.io/rust-project-goals/2026/safety-critical-lints-in-clippy.html | 一次 | 検索要約 |
| S15 | Eclipse S-CORE「Writing Rust Code incl. Coding Guidelines」 | https://eclipse-score.github.io/score/main/contribute/development/rust/coding_guidelines.html | 二次 | 検索要約 |
| S16 | Parasoft「MISRA C:2025 and Rust」 | https://parasoft.com/blog/misra-c-2025-rust-challenges/ | 二次 | 検索要約 |
| S17 | SAE JA1020_202603 | https://saemobilus.sae.org/standards/ja1020_202603-safety-cybersecurity-recommendations-use-rust-language-critical-systems | 一次（書誌のみ） | 検索要約 |
| S18 | VDA QMC「Automotive SPICE publications」 | https://vda-qmc.de/en/automotive-spice__trashed/automotive-spice-veroeffentlichungen/ | 一次 | 本文 |
| S19 | UL「Automotive SPICE Pocket Guide」 | https://www.ul.com/sites/default/files/2024-10/Automotive_Spice_Pocket_Guide.pdf | 二次 | 検索要約 |
| S20 | UL「Automotive SPICE Change Request Management SUP.10」 | https://www.ul.com/sis/insights/automotive-spice-change-request-management-sup10 | 二次 | 検索要約 |
| S21 | itemis「ASPICE traceability vs consistency」 | https://www.itemis.com/en/blog/compliance-intelligence/requirements-traceability/aspice-traceability-vs-consistency/ | 二次 | 検索要約 |
| S22 | Ferrocene Evaluation Plan「Link with ISO 26262 requirements」（`main`版） | https://public-docs.ferrocene.dev/main/qualification/evaluation-plan/link-with-iso-26262-requirements.html | 一次 | 本文 |
| S23 | Siemens「Clearing the fog of ISO 26262 tool qualification」 | https://blogs.sw.siemens.com/verificationhorizons/2022/04/13/clearing-the-fog-of-iso-26262-tool-qualification/ | 二次 | 検索要約 |
| S24 | Synopsys「Automotive tool confidence ISO 26262」白書 | https://www.synopsys.com/content/dam/synopsys/solutions/documents/automotive-tool-confidence-iso-26262-wp.pdf | 二次 | 検索要約 |
| S25 | Intertek「Exploring Safety Elements out of Context」 | https://www.intertek.com/blog/2026/01-15-exploring-safety-elements-out-of-context/ | 二次 | 検索要約 |
| S26 | Renesas「Applying ISO 26262 standard: SEooC software」 | https://www.renesas.com/en/blogs/renesas-functional-safety-support-automotive-3-applying-iso-26262-standard-seooc-software | 二次 | 検索要約 |

ISO/SAE 21434（脅威分析・依存管理・脆弱性対応）は本Issueの範囲外とし，仕様書§7に基づく未確認の要件として扱う（SECURITY.md，依存監査，SBOM，脅威モデルの入口を用意する）．

## 4. AUTOSAR環境の入手条件

状態: E03-03の調査結果（確認日 2026-12-07）．公開情報だけに基づく．ベンダー・AUTOSAR事務局への問い合わせと購入はしていない．詳細（レベル別の必要資産・入手経路・BLOCKED条件，代替実証案，問い合わせ先と質問，E18-04の着手条件）と出典は `docs/integration/autosar-access-plan.md` に置く．要求ID: INT-04，AUT-01，AUT-03，AG-03．

| 項目 | 現状 | 根拠 |
|---|---|---|
| AUTOSAR公開資料の商用利用 | 商用利用（commercial exploitation）にはパートナーシップの申請を求めている．FAQは企業単位で記述しており，個人運営のOSSが申請できるかは未確認 | 確認（公式ページ要約） |
| パートナーシップの種別と費用 | 年間管理費は Premium Partner Plus 90,000ユーロ，Premium 31,000ユーロ，Development 10,000ユーロ，Associate 21,000ユーロ，Subscriber 3,000ユーロ，Associate Partner [Light] と Attendee は無料．人的貢献は区分により0〜5 FTE＋1 | 確認（公式ページ要約） |
| Associate Partner [Light] の範囲 | 利用できるのはバス・プロトコル関連の文書10件と1つの用途に限られ，RTE・BSW・OSの仕様は含まれない．KataDriveのRTE統合には使えない（推測） | 確認（Cross Reference 1.1.1のPDF） |
| 実装のオープン化 | AUTOSARのスコープ文書に，Adaptiveの実装をオープンなライセンスで利用可能にする目標の記述がある．Classicについては未確認 | 二次情報 |
| RTE生成ツールの評価版 | Elektrobit EB tresos は「無償・非商用」の評価パッケージを承認制で提供．Vector は MICROSAR Classic の評価バンドルをフォームで申請させる．ETAS・dSPACEの評価版は公開情報で確認できず．RTE生成の有無，申請資格，結果の公開可否は全て未確認．アカデミックライセンスは dSPACE の大学向けキット等に限られ，大学に属さないKataDriveは対象外と推測 | 確認（公式ページ要約），一部検索要約のみ |
| 仮想ECU | Synopsys Silver（無償トライアルの記載あり），Vector vVIRTUALtarget，dSPACE VEOS．EBの評価パッケージに Silver・VEOS 向け版がある | ベンダー発表，公式ページ要約 |
| AUTOSARを含まないOSSスタック | Eclipse OpenBSWはAUTOSARのBSW/RTEをライセンス上の理由で対象外としている | 確認 |

到達見込み（2026-12-07）:

| レベル | 到達見込み | 主な理由 |
|---|---|---|
| L2 | 不明 | 評価版の経路はあるが，申請資格・RTE生成の有無・結果の公開可否が未確認 |
| L3 | 不明 | 仮想ECU・評価ボードの候補はあるが，L2が前提 |
| L4 | 不明 | 独立レビューに協力する企業の候補がない |

含意: E18-04（L2）は，`autosar-access-plan.md` §7 の着手条件（問い合わせの承認と回答，RTE生成を含む許諾，結果の公開範囲など）が満たされるまでBLOCKEDとする．その間は未実証と明記し，L0（Cハーネス）とL1（自作mock RTE）の成果と，代替実証（OSEK風OSSのTrampoline上での実行等．AUTOSAR互換の証拠ではない）だけを公開する．L0/L1をAUTOSAR準拠と呼ばない．

## 5. 現時点で採用の障害と考えられるもの

| 障害 | 内容 | 対応 |
|---|---|---|
| ライセンス方針の記録が未了 | Apache-2.0単独と決定し，LICENSEは公開リポジトリに反映済み（2026-12-07）．決定の記録，貢献の受け入れ方式，IP台帳が未整備 | E27-01 |
| 保守の継続性 | 個人リポジトリの単独メンテナ体制．車載の製品寿命に見合う保守を約束できない | 約束できる範囲とLTSの成立条件を分けて示す（E22-03） |
| AUTOSAR実環境での未実証 | L2以降の到達見込みが低い | 証拠レベルを明示し，段階移行の手順をL1で示す（E18） |
| 効果の未実証 | 工数削減は仮説である | 事前登録した比較実験で測る（E06，E19） |
| 既存の要求管理ツールとの関係 | 企業は既にALMを運用しており，要求の正本を移せない | 既存ツールを正本としたまま使える経路を用意する（E23-05） |
| Rust人材と学習コスト | 車載の開発者の多くはC/MBDの経験者である | 学習コストを測定し，Rust未経験者を含む外部評価を行う（E19-05，E20-01） |

## 6. 開発者に確認すべき仮説（インタビューで検証）

仕様書§2に基づく．質問票はE01-02で作成する．

1. 仕様変更のたびに，影響範囲の調査と修正漏れによる手戻りが発生している
2. RTEとの統合に，判断ロジックの実装と同程度以上の工数がかかっている
3. HILや実機の待ち時間が検証の律速になっている
4. コード生成ツールの制約が設計の自由度を下げている
5. レビュー用の設計成果物（状態図，対応表）の更新が負担で，実装とずれている
6. 調達時にライセンス，LTS，コンパイラの適格性が問われる

これらは現時点でいずれも未検証である．

## 出典

`competitive-landscape.md` の出典一覧を参照．§3の出典は§3.9に区分・確認方法つきで列挙する．本書で追加したその他の出典:

- AUTOSAR Opening Strategy: https://www.autosar.org/news-events/detail/autosar-opening-strategy-software-defined-vehicle-ecosystem
- VDA QMC Automotive SPICE publications（E03-02で本文を確認，2026-12-07．§3.9のS18）: https://vda-qmc.de/en/automotive-spice__trashed/automotive-spice-veroeffentlichungen/
- Ferrocene ISO 26262 evaluation plan（E03-02で本文を確認，2026-12-07．§3.9のS22）: https://public-docs.ferrocene.dev/main/qualification/evaluation-plan/link-with-iso-26262-requirements.html
- Parasoft「MISRA C:2025 and Rust」: https://parasoft.com/blog/misra-c-2025-rust-challenges/
