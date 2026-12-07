# ADR-0002: 差別化とbuild/reuse/integrate判断

## ステータス

提案

- 日付: 2026-12-07
- Issue: E02-05（#40）
- 要求ID: RES-01，EVAL-01，ABS-01，NG-01，NG-02，NG-03，NG-04，NG-05

## 文脈

- 事実: 仕様書v0.2§3の構成案は `crates/` 7項目と `tools/` 7項目を挙げ，同じ節で「不要なcrateは作らない」「独自マクロ・ワークフローDSL・汎用Effectは比較実験で価値が確認できるまで導入しない」としている．§20.3は「通常Rustと既存ツールで同等の成果が得られる場合は，独自APIを削減するか，グラフ・証跡・既存環境への統合に集中する」と定める．
- 事実: E02-01〜E02-04の調査（`docs/research/landscape/*.md`，確認日2026-12-07）で次が分かった．
  - 照明例題のドメインコア（排他的な状態，検証済みの値，純粋な遷移関数）は通常のRustで書ける見込みであり，HAL（embedded-hal），MCU上の実行基盤（Embassy，RTIC），状態機械（statig，smlang）は既存crateがある（[`rust-embedded.md`](../research/landscape/rust-embedded.md) §5，§6．記述量は推測）．
  - AUTOSAR ClassicでのRust利用は「RTEのC APIへのFFI＋RustのSW-C」の方式に収束しており，商用ベンダーの発表がある．Classic向けのRustの公開標準文書は，R24-11・R25-11のCPリリース概要の範囲で見当たらなかった（[`automotive-platforms.md`](../research/landscape/automotive-platforms.md) §0，§1，§3）．
  - 要求→Rustコード要素（バリアント，`match` の腕を含む）→テストのリンクはStrictDoc等の既存OSSで得られる．一方，`match` の腕を遷移として解釈すること（GAP-01），コード差分を起点とする根拠経路つきの影響伝播（GAP-02），解析不能範囲の明示（GAP-03），遷移からの成果物生成と陳腐化検査・来歴の一体化（GAP-04）は，調査範囲で見つからなかった（[`traceability-impact.md`](../research/landscape/traceability-impact.md) §7．存在しないことの証明ではない）．
  - MBD・同期言語のコード生成器は提供者が適格化資料を用意しており，同じ層を作れば研究開発の範囲を超える．形式検証はKaniが第一候補（条件付きの予備判断）である（[`mbd-verification.md`](../research/landscape/mbd-verification.md) §2，§5）．
- 事実（机上実験，2026-12-07）: rustc 1.98.0のコンパイラは，タプルを `match` するワイルドカード腕が新しいバリアントを取り込んでも何も知らせない（`traceability-impact.md` 付録A-2）．Clippy 0.1.98の `wildcard_enum_match_arm` は，enumを直接 `match` するワイルドカード腕には警告を出したが，タプルを `match` する場合には出さなかった（[`build-reuse-integrate.md`](../research/build-reuse-integrate.md) §8.2）．
- 推測: 対象とする課題（仕様変更時の影響調査，レビュー成果物の更新）の存在は公開文献で支持されるが，自動車での量は未確認である（[`industry-problems.md`](../research/industry-problems.md) §3）．差分（GAP-01〜04）が工数上の価値を持つかは未測定である．

## 決定

候補機能42件のそれぞれを自作・再利用・接続・不採用のいずれかに分類する．一覧と根拠は [`docs/research/build-reuse-integrate.md`](../research/build-reuse-integrate.md) §2を正とする．要点は次のとおり．

1. **自作は9件に限る**: 遷移ノードの抽出と解釈（F-10），型付き意味的依存グラフIR（F-11），コード差分起点の型付き影響伝播（F-13），遷移からの状態図・対応表の生成と陳腐化検査（F-16），証跡の来歴記録（F-24，薄い），KataDrive自身の機能のCLI（F-25，薄い），シナリオ再生（F-27，最小），例題のC ABI境界（F-28，例題固有），例題用のC shimとmock RTE（F-31，最小・例題固有）．このうち差別化の根拠になるのはF-10，F-11，F-13，F-16（GAP-01〜04）だけであり，残りは例題と評価を成立させるための部品である．
2. **ドメインコアには独自APIを足さない**: `crates/domain-core`・`crates/workflow`・`crates/ports`，Typestate補助，汎用FFIフレームワークは作らない（不採用）．状態機械が必要ならstatig等を再利用する（初期はベースラインDとしてのみ）．
3. **要求追跡は自作しない**: 要求の記述形式・安定ID・コード内リンク記法・追跡レポートはStrictDoc（第一候補）またはSphinx-Needs（第二候補）を再利用する．最終決定はE23-01．商用ALM・ReqIF・LOBSTER形式・JUnit XMLとは接続する．
4. **外部ツールは呼ぶだけにする**: cargo-semver-checks，cargo test/cargo-nextest，Kaniは接続とし，汎用タスクランナー・テスト選択・形式検証器は作らない．
5. **非目標に抵触する機能は作らない**: RTE/BSW/OS（NG-01），RTOS/HAL（NG-02），モデルからのコード生成（NG-03），汎用DIコンテナ（NG-04），独自言語処理系（NG-05）はいずれも不採用．抵触の確認表は `build-reuse-integrate.md` §5．
6. **固有価値の説明と撤退条件を固定する**: 固有価値は「Rustの状態遷移を意味のある単位として抽出し，コード差分から要求・テスト・生成物への影響を根拠経路と解析不能範囲つきで示し，その結果と成果物の陳腐化・来歴を一つのデータモデルで扱うこと」とする（`build-reuse-integrate.md` §6）．撤退・縮小の条件R-1〜R-5を同節に定め，自作の各機能の反証条件を§3に定める．

検討して却下した選択肢:

| 選択肢 | 却下の理由 |
|---|---|
| 仕様書§3の構成案をそのまま作る | ドメインコア・Port・合成・FFIの各crateは通常のRustと既存crateで代替できる見込みで，ABS-01に反する（`rust-embedded.md` §6） |
| 要求追跡（要求形式・リンク・レポート）を自作する | StrictDoc等がRustのバリアント・`match` 腕の粒度まで既に提供している（`traceability-impact.md` §3，§8） |
| グラフ・影響分析も作らず，既存ツールの組合せの手順書だけを提供する | GAP-01〜04を満たす組合せが調査範囲で見つからなかった．ただしこれは撤退条件R-2の縮小後の姿に近く，比較実験の結果次第で採り得る |
| AUTOSAR統合の層（RTE連携・ARXML生成）で差別化する | 方式は既知で商用の解が発表されており（`automotive-platforms.md` §3，§5），NG-01にも近い |
| 遷移表DSLを最初から採用する | DSLの導入はABS-01の比較対象であり，E05-04・E07-05の比較の前に決めない．採用された場合はF-10・F-16を縮小する（撤退条件R-4） |

## 影響

- 良い影響: 自作の範囲が差分（GAP-01〜04）とその使用に必要な部品に限られ，再発明が減る．各自作機能に反証条件があるため，比較実験の結果から縮小・撤退を判断できる．
- 悪い影響・リスク: 差別化の根拠は調査範囲で「見つからなかった」ことに依存しており，特に商用ALMのコード連携（GAP-02）は未確認である．照明例題の規模では差が出にくい可能性がある（批判的レビューSR-06）．再利用・接続の候補にはMPL-2.0・AGPL-3.0・GPL-3.0のツール・形式が含まれ，法務確認が要る．
- 後続Issueへの影響: E04-02（初期crate構成），E04-06（開発支援ツールの統合アーキテクチャ），E06-03・E12-08・E19-03（比較対象に「enumを直接 `match` する規約＋ワイルドカード禁止Lint」，「タプルパターン内のワイルドカードを検出する小さな自作Lint（Dylint等）」と「既存ツールの組合せ＋手作業」を含める），E11-02・E11-06（パーサの再利用，遷移メタデータを独自言語にしない），E13-01・E23-03（来歴形式の再利用の比較），E13-04（テスト候補生成は初期は不採用），E14-01（CLIの範囲），E23-01・E23-05（要求形式の再利用と商用ALMの確認），E27系（ライセンス確認），`docs/project-mission.md` の5つの統合のうちRequirements Traceabilityの見直し（E00系または仕様書v0.3）．詳細は `build-reuse-integrate.md` §7．
- 見直しの条件: `build-reuse-integrate.md` §3の各反証条件，または§6の撤退・縮小条件R-1〜R-5のいずれかが成立したとき．また，M3・M5・M7の開始時の版・ライセンスの再確認で前提が変わったとき．見直しは新しいADRで行い，本ADRを置換にする．

## 仮定

| 仮定 | 確認方法 | 担当Issue |
|---|---|---|
| 商用ALM（Polarion，DOORS Next，codebeamer）はコードの差分を起点に要求へ影響を伝播させない | 一次文書（製品マニュアル）の確認，可能なら試用（購入はオーナー承認事項） | E23-05 |
| GAP-01〜04が利用者の工数を減らす | 事前登録した比較実験（固定評価集合でのprecision/recall，調査工数，更新工数） | E06-03，E12-06，E12-08，E19-03，E19-04 |
| 遷移メタデータの記述・保守のコストは影響分析の便益を下回る | アブレーション実験での別計上 | E11-06，E19-03 |
| 通常のRustでドメインコアを書くのに追加crateは要らない | ベースラインB・Dの実装と比較 | E05-03，E05-04，E07-05 |
| StrictDocの形式・記法を採用できる（ライセンス・保守・形式の安定性） | 要求レジストリ形式の決定と試用 | E23-01 |
| 再利用・接続するツールのライセンス（MPL-2.0，AGPL-3.0，GPL-3.0を含む）が採用ゲートを通る | 法務の観点での確認 | E27-01，E27-04 |

## 参考

- [`docs/research/build-reuse-integrate.md`](../research/build-reuse-integrate.md)（本ADRの根拠の一覧，反証条件，非目標の確認表，固有価値の説明）
- [`docs/research/competitive-landscape.md`](../research/competitive-landscape.md)（既存技術の調査の統合版）
- [`docs/research/landscape/`](../research/landscape/)（E02-01〜E02-04の詳細調査）
- [`docs/research/industry-problems.md`](../research/industry-problems.md)（E01-01）
- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §1，§2，§3，§4，§8，§16〜§20
- `docs/reviews/spec-v0.2-critical-review.md` SR-02，SR-03，SR-04，SR-05，SR-06，SR-15，SR-16
- `docs/project-mission.md`「KataDriveが作るものと作らないもの」「主張の範囲」
