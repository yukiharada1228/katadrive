# KataDrive — 車載ソフトウェア近代化OSS 研究開発仕様書

版: 0.2 / 2026-12-07 / Project: KataDrive / Repository: katadrive

状態: 研究開発計画（未実装・未認証）．v0.1を置き換える統合仕様書．

## 0. エージェントへの最上位指示

あなたは車載組み込み・Rust・形式検証・ソフトウェアアーキテクチャの研究開発担当である．目的は古い技術を置き換えること自体ではなく，車載ソフトウェアの変更・統合・検証に要する工数を削減し，安全要求・実行性能・既存資産との互換性を維持するOSSを開発することである．以下をv0.2の統合仕様とし，実装と実証を段階的に進めよ．未確認の事実は仮説として記録し，実験結果を捏造しないこと．量産車への投入，実車の制御，安全認証の主張は本プロジェクトの初期範囲外とする．

作業開始時に既存リポジトリの有無，ライセンス，作業ツリー，ツールチェーンを確認する．既存変更を破壊しない．新規の場合は独立したワークスペースを作成する．不明な要件はADRに仮定として記載し，後戻り可能な設計を選ぶ．指定されたGitHubリポジトリへのIssue・Sub-issue・Milestone・Label・依存関係の登録は今回の明示的な作業範囲とする．リポジトリの新規公開，商用ツール購入，第三者への連絡は別途承認なしに行わない．対象が特定できない場合はローカルの計画マニフェストを作り，登録をBLOCKEDとする．

**最初の作業は第15章に従ったGitHub計画の構築のみとする．プロダクトコードの実装はこの初回ゴールの範囲外である．**

## 1. ミッションと成功の定義

車載開発者が既存のC/C++・AUTOSAR環境を維持したまま，制御判断を型安全な純粋関数として実装し，仕様変更の影響を局所化し，PC上で検証してから組み込み環境へ統合できるようにする．

仮説 H1: ドメイン境界の明示により変更工数が下がる．H2: ADT・検証済み型により対象とした不正操作を早期検出できる．H3: 静的構成により従来実装と比較可能な性能を保てる．H4: 要求と検証証跡の自動連携によりレビュー・統合工数が下がる．H5: 既存コンポーネントを段階的に移行できる．H6: 意味的依存グラフによる変更影響分析は手作業より見落としと調査工数を削減する．H7: 同一モデルから設計成果物を再生成することで文書・実装の不整合を削減する．H8: 統合CLIは個別ツールの操作・設定・証跡収集コストを削減する．各仮説は独立して検証し，反証も公開する．

対象利用者: OEM/Tier 1の制御SW開発者，ECU統合担当者，検証担当者，安全・品質担当者．最初の採用者は研究開発・仮想ECU・非安全クリティカルな機能の担当者を想定する．

非目標: AUTOSAR全体の再実装，RTOS/HALの再発明，Simulinkの全面代替，汎用DIコンテナ，独自言語処理系，ASIL認証の自動取得．

## 2. 調査と採用条件（Phase 0）

公開資料を調べ，事実・推測・未確認を分離した research/landscape.md を作る．対象は AUTOSAR Classic の SW-C / RTE / Runnable / ARXML / BSW，Rust連携，Eclipse S-CORE，embedded-hal，RTIC，Embassy，statig，Kani，Ferrocene，既存MBD・Cコード生成・要求管理ツール，SCADE/Lustre，Heptagon，型付きステートマシン，要求追跡・変更影響分析製品，Rustの解析ツール．競合ごとに対象層，ライセンス，実行時コスト，検証，統合，保守を比較する．現行仕様の版と利用条件を確認する．

実際の開発者から確認すべき仮説: 仕様変更時の手戻り，RTE統合工数，HIL待ち，コード生成の制約，レビュー成果物，調達時のライセンス・LTS・コンパイラ要件．インタビューを実施していない段階で業界全体の実態と断定しない．質問票と想定採用フローを作成する．

採用ゲート: 既存ビルドへの追加が小さい，C ABIで境界が明確，依存ライセンスが承認可能，ターゲット性能予算が明確，要求・テスト・成果物を追跡可能，保守と障害対応の方針が存在する．AUTOSAR対応は全企業に必須という意味ではなく，対象Classic環境への導入要件とする．

## 3. アーキテクチャ

```mermaid
flowchart LR
  R[RTE / RTOS / HAL] --> A[Input adapter]
  A --> U[Application shell]
  U --> D[Typed functional domain]
  D --> U
  U --> O[Output adapter]
  O --> R
  T[Host test / simulator] --> U
  V[Verification tools] -.-> D
```

上図は実行時データフロー．ソース依存は adapter -> application -> domain とし，domain は adapter/platform を参照しない．出力Portはapplication側が契約を所有し，実装側が従う．Composition rootのみ具体実装を接続する．ドメインからOS時刻・乱数・通信・ログを直接参照しない．物理制約（周期・単位・精度）は明示的な入力や仕様にする．

構成案:
```
crates/domain-core       # no_std, 型・純粋関数の最小補助
crates/workflow          # 必要性が実証された場合のみ型付き合成
crates/ports             # 必要最小限の契約，汎用HALを再発明しない
crates/ffi               # C ABI境界，unsafeを局所化
crates/platform-host     # シナリオ実行・ログ・仮想時刻
crates/platform-mcu      # 具体ターゲット1種
crates/platform-autosar  # ライセンス確認後，特定RTE向け統合
 tools/graph             # 意味的依存グラフの構築・差分（ホスト専用）
 tools/impact            # 変更影響分析・再検証計画
 tools/generate          # 決定的な成果物生成
 tools/cli               # 統一CLI（既存ツールへの薄い接続）
 tools/trace             # 要求・検証証跡の生成と検査
 tools/verify            # モデル検査・テスト統合
 tools/bindings          # 必要性確認後に接続コード生成
 examples/cabin-lighting
 benchmarks/{c,rust,katadrive}
 docs/{adr,requirements,safety,architecture,integration}
 evidence/
```

ホスト向けグラフ・CLI・生成器をターゲットの依存グラフから完全に分離する．初期は domain-core・host・最小グラフ/impact・例題を優先し，不要なcrateは作らない．独自マクロ，ワークフローDSL，汎用Effectシステムは比較実験で価値が確認できるまで導入しない．

## 4. 技術要件（MUST / SHOULD）

| ID | 優先度 | 要件・受入条件 |
|---|---|---|
| CORE-01 | MUST | コアはno_std，allocator不要．ターゲットビルドと依存グラフで確認 |
| CORE-02 | MUST | ADT・非公開フィールド・検証済み値型で仕様上排他的な状態や値範囲を表現 |
| CORE-03 | MUST | 動的イベントは網羅的matchと明示的エラーで処理．静的な操作順序に限りTypestateを適用 |
| CORE-04 | MUST | 時刻・入力・設定を明示し，同一入力で同一判断を返す．コアではI/O禁止を依存検査とレビューで確認 |
| CORE-05 | MUST | オーバーフロー・単位・丸め・境界値の仕様を明示．失敗を暗黙に無視しない |
| CORE-06 | SHOULD | Resultを使った静的関数合成．通常のRustより記述・変更が容易であることを示す |
| ARCH-01 | MUST | ドメインにRTE/HAL/RTOS依存を含めない．CIで禁止依存を検査 |
| ARCH-02 | MUST | 入出力変換と副作用の実行責任をshell/adapterに置く |
| INT-01 | MUST | 既存CホストがRust静的ライブラリを呼べる．公開Cヘッダと往復テストを提供 |
| INT-02 | MUST | ABIの固定幅整数・明示タグ・サイズ・アラインメント・エラーコード・版管理を定義 |
| INT-03 | MUST | 不正タグ・長さ・範囲等を境界で検査．ポインタの有効性は呼出契約として明示 |
| INT-04 | SHOULD | 特定AUTOSAR ClassicツールチェーンとのSW-C/Runnable統合を実証．模擬RTEと区別 |
| RT-01 | MUST | コアに必須のヒープ割当・無制限再帰・無制限リトライを導入しない |
| RT-02 | MUST | ターゲットでROM/RAM/stack/実行時間を記録．WCETの上界と観測最大値を区別 |
| RT-03 | MUST | 割り込み・並行実行・状態所有者・周期・deadline・失敗時動作を統合契約に記載 |
| VFY-01 | MUST | ユニット・境界値・プロパティ・compile-fail・FFIテストを実装 |
| VFY-02 | MUST | 要求IDとテスト・検証結果の紐付けをCIで検査．孤立したリンクを検出 |
| VFY-03 | SHOULD | Kani等で選択した不変条件を検証．仮定・探索上限・未検証事項を記録 |
| OPS-01 | MUST | 固定ツールチェーン・lockfile・CIログ・再現手順・依存SBOMを管理 |
| OPS-02 | MUST | ライセンス検査・セキュリティ窓口・変更管理・リリース方針を整備 |
| DDD-01 | MUST | ユビキタス言語・境界づけられたコンテキスト・不変条件の所有者・外部契約を例題で明示する |
| DDD-02 | SHOULD | 車種差分を明示的な検証済み設定または別ポリシーで表現し，条件分岐の散在を抑える |
| GRF-01 | MUST | 版管理された型付きグラフを決定的に生成し，孤立参照・重複IDを検出する |
| GRF-02 | MUST | 各辺に根拠・抽出方法・構成・信頼区分を保存し，未解析範囲を明示する |
| IMP-01 | MUST | base/head間の追加・削除・変更を検出し，影響先と根拠経路を出力する |
| IMP-02 | MUST | 影響する要求・テスト・証明・外部契約を列挙し，解析不能時は保守的に再検証範囲を拡大する |
| GEN-01 | MUST | グラフから状態図・依存図・要求対応表を決定的に生成し，CIで陳腐化を検出する |
| GEN-02 | SHOULD | 明示された遷移・契約からテスト候補と検証ハーネスを生成する．独立オラクルを必須とする |
| GEN-03 | SHOULD | 許諾済みの対象契約からC ABI/RTE接続コードを生成し，手書き実装との一致を検証する |
| CLI-01 | MUST | check/graph/impact/generate/testを一貫した設定・終了コード・機械可読出力で提供する |
| CLI-02 | SHOULD | verify/simulate/export/bench/initを既存ツールの薄い統合として提供する |
| SIM-01 | MUST | 仮想時刻と固定入力でイベント列を決定的に再生し，判断・指令・応答を区別する |
| SIM-02 | SHOULD | 欠損・遅延・重複・順序違い・通信失敗を注入し，異常系を再現できる |
| EVD-01 | MUST | 変更後の証跡を新旧コミット・設定・ツール版・入力ハッシュに結び付ける |
| EVAL-01 | MUST | 変更影響分析・生成・CLIの追加価値を通常Rustおよび既存ツールとの比較で測定する |

Rustの型だけで純粋性・実時間制約・物理安全性が保証されるとは主張しない．Resultを破棄できることにも注意し，must_use関連Lintとレビューを使う．

## 5. 最初のユースケース — 車室内アンビエント照明

対象は研究用の室内装飾照明のみ．法定灯火，警告表示，運転視認性に関わる照明は対象外．初期状態Off，Manual(level)，Auto(level)，Fault(reason)を定義する．輝度は0..=100の整数パーセントで，構築関数で検証する．要求イベント，環境光サンプル，通信期限切れ，機器応答，リセットを入力する．実機に接続する場合も卓上LEDに限定する．

| 要求ID | 要求（研究用仮仕様） | 検証 |
|---|---|---|
| LGT-001 | Off/Manual/Auto/Faultを排他的な指令状態として表現 | 型・compile-fail |
| LGT-002 | 0〜100以外の輝度を受け付けない | 境界値・全u8検査 |
| LGT-003 | Fault中の通常点灯要求は拒否し，復帰条件を満たしたリセットのみ許可 | 状態遷移・モデル検査 |
| LGT-004 | 入力の期限切れ時は装飾照明の消灯指令を選ぶ | 仮想時計・fault injection |
| LGT-005 | アクチュエータ応答失敗を観測し，要求状態と確認状態を区別する | FFI・統合テスト |
| LGT-006 | HostとC ABIで同じ入力列に対して同じ判断を返す | differential test |

仕様例（実装前にADRで確定）:
```rust
pub struct Brightness(u8); // private; TryFrom validates range
pub enum Mode { Off, Manual(Brightness), Auto(Brightness), Fault(FaultReason) }
pub enum Event { Request(Request), Sample(Sample), Timeout, Ack(Ack), Reset }
pub enum Command { NoChange, Set(Brightness), Off }
pub fn decide(state: State, event: Event) -> Decision { /* pure transition */ }
```

Stateには要求モードと観測済みの出力，必要なら保留中の指令IDを区別して保持する．型上の状態を物理状態と同一視しない．指令発行と応答の間で通信障害が起き得るため，応答・タイムアウト・重複・順序違いを仕様化する．異常時もshellが必要な出力を処理する．Errorと安全側の判断を混同しない．

## 6. AUTOSAR統合仕様

最初に標準非依存のC ABIを作る．RustのenumやResultをCへ直接公開しない．repr(C)の構造体でもレイアウト・アラインメントを対象コンパイラで検証する．境界でpanic/unwindを跨がせず，状態メモリ・所有権・再入可能性・割り込み禁止区間を契約化する．ヒープなしの固定容量コンテキストを検討し，C側にRustの内部メモリ表現を公開しない．

既存のRTEマクロを呼び出すC shimを基本案とし，Runnableから入力取得→ABI呼び出し→出力反映を行う．RTE読み出し失敗，無効値，書き込み失敗，初期化，再起動，複数インスタンスをテストする．ARXML生成はライセンス・対象版・ツール互換性を確認してから実装する．既存RTE/BSW/OSの再実装はしない．

互換性の証拠レベル: L0 = host C harness，L1 = 自作mock RTE，L2 = 実際のベンダーRTE生成コードとビルド，L3 = 仮想ECUまたは対象ECUで実行，L4 = 利用企業の独立レビュー．L0/L1をAUTOSAR準拠と呼ばない．ライセンスやツールがなければL2以降をBLOCKEDと記載し，入手条件を残す．

## 7. 検証・安全・セキュリティ

要求→設計→実装→テスト/証明→結果の双方向リンクを機械可読なJSONまたはYAMLで保存する．要求IDは安定させ，変更時はレビューを要求する．生成されたテストだけに依存せず独立した期待値・手書きの反例も用意する．

検証階層: unit / compile-fail / property / model checking / mutation / ABI / SIL / MCU / HIL（利用可能時）．Kaniでは初期状態と遷移に対する不変条件の成立，有限イベント範囲，整数演算の安全性を確認する．検証済みの関数・対象モデル・仮定・上限・ツール版・結果・反例を保存する．テストの成功を形式証明と混同しない．

機能安全: ISO 26262を参照して適用範囲・前提・安全関連の故障モード・利用制約・責任分界を整理する．ライブラリや生成器の利用方法に応じたツール信頼性評価が必要になり得る．Ferroceneの適格性は対象版・ターゲット・利用条件に依存し，本OSSや生成コードを自動的に認証するものではない．Automotive SPICEは要求・設計・実装・検証・構成管理の証拠生成を支援するが，組織のプロセス評価を代替しない．ISO/SAE 21434については脅威分析・依存管理・脆弱性対応の入口を整備する．

成果物: safety/scope.md, assumptions.md, failure-analysis.md, integration-manual.md, known-limitations.md, verification-plan.md, traceability.json, security/SECURITY.md, SBOM．規格原文の再配布は行わない．独立した安全専門家による評価なしに量産利用可・ASIL対応済みと宣伝しない．

## 8. 実験計画 — OSS固有の価値を測る

比較対象 A: 良く設計されたC（enum/tagged union・純粋関数・静的解析）．B: 通常のRust（ADT・private型・純粋関数）．C: 提案OSS．可能ならD: 既存状態機械ライブラリ．同じ要求・振る舞い・入力列・ターゲット・最適化・テスト品質を用いる．弱い比較対象を意図的に作らない．

変更タスク: 新しいモード，輝度上限変更，タイムアウト追加，エラー種類追加，別プラットフォームへの移植，Cとの接続．初期実装と変更の工数を分離し，学習時間・ツール設定・レビュー・検証・統合を計測．可能なら複数開発者による順序を入れ替えた実験を行う．AIのみの実験は人間開発者の生産性と区別する．

測定項目: 完了までの人時，変更ファイル数，差分行数（補助指標），欠陥検出段階，mutation score，要求追跡率，テスト時間，ビルド時間，ROM/RAM/stack，最大観測実行時間と分布，統合工数，学習コスト．性能測定はターゲット・クロック・コンパイラ・フラグ・入力集合・反復回数を固定し記録．観測最大値をWCET保証と呼ばない．

暫定研究目標（実績ではない）: Bに対する変更・検証工数の中央値20%以上削減を探索目標とし，対象の禁止操作のcompile-failテストは全件成功，対象要求のtrace coverage 100%，機能挙動一致100%（固定テスト集合内）．性能予算は対象機器選定後に事前登録し，初期参考値としてB比のROM/RAM/実行時間増分5%以内を検討する．絶対deadline/メモリ上限を優先する．未達の場合は原因分析し，抽象化を削除する選択肢も含める．

## 9. ロードマップ（暫定，順序とゲートを優先）

| Phase | 目安 | 成果物 | 完了ゲート |
|---|---|---|---|
| -1 GitHub計画 | 初回作業 | Milestones・親Issue・Sub-issues・依存関係・要求対応表 | 第15章の登録・独立レビュー・再取得検証が完了，実装未着手 |
| 0 調査 | 1〜2週 | landscape, 要求, ADR, 実験計画, IP台帳 | 対象範囲・比較対象・仮説・ライセンス障壁が明文化 |
| 1 ベースライン | 2〜3週 | 照明仕様，C/Rust実装，共通テストデータ | 同じ要求・入力で挙動一致，測定環境固定 |
| 2 コアMVP | 2〜4週 | no_stdコア，型・Port・host例 | 禁止操作テスト，依存検査，仕様一致，追加抽象化の根拠 |
| 3 開発支援MVP | 目安2〜6週 | graph/impact/trace/generate/check，状態図，Kaniハーネス，証拠出力 | 変更ベンチで見落とし評価，決定的生成，要求リンク欠落検知，独立期待値テスト |
| 4 実機/ABI | 2〜4週 | C shim，1種MCU，性能測定 | ABI異常入力テスト，実機計測，事前性能予算の評価 |
| 5 AUTOSAR PoC | 4〜8週以上 | mock RTE，許諾済み環境での連携 | L0〜L4の到達度を記録．L2未達なら互換性未実証とする |
| 6 生産性・外部評価 | 4〜8週以上 | 比較実験，評価用リリース，導入手順，ユーザー調査 | 工数・欠陥検出・性能・影響分析を比較し，外部再現または採用課題を記録 |
| 7 産業化 | 未定 | LTS，安全マニュアル，ツール評価資料 | 利用企業・安全専門家との共同検証と責任分界 |

Phase 2〜3で最小の縦断実証を先行する．AUTOSARの実環境待ちを理由にホスト向け価値検証を停止しない．Phase 4とPhase 5の権利・環境調査は並行可能だが，実RTE統合はABIと権利確認のゲート後とする．期間は仮の計画であり完了保証ではない．外部ツール入手・レビュー・法務確認に依存する．最初の公開リリースはPhase 2〜3の研究用MVPを想定する．Phase 5に必要な権利・環境調達はPhase 0から並行して検討する．

## 10. 実装バックログ（初回GitHub計画承認後の候補）

1. P0-001 リポジトリ確認，既存変更保護，AGENTS.md / README / ROADMAP / ADR-0001作成．
2. P0-002 調査表，IP台帳，採用仮説，機能範囲，要求IDを作る．
3. P0-003 照明モデルの仕様・状態遷移表・独立したゴールデン入力列を確定する．
4. P0-004 Cと通常Rustのベースラインを実装し，共通テストを通す．
5. P0-005 最小の提案コアを実装．通常Rustで十分ならラッパーを追加しない．
6. P0-006 compile-fail・境界値・差分テスト，no_stdビルドをCIに追加する．
7. P0-007 仕様変更課題を実行し，ベースラインとの比較を保存する．
8. P1-001 意味的依存グラフ，impact，trace，生成器と検証ハーネスを段階的に実装する（第16〜19章）．
9. P1-002 C ABIとmock RTEを統合し，異常入力・レイアウト・再入条件を検査する．
10. P1-003 MCU計測と独立再現レビューを実施する．
11. P2-001 許諾・ツール利用可否を確認して実RTE統合へ進む．

各タスクは要求ID，前提，変更範囲，テスト，受入条件，証拠パスを持つ．小さなコミット単位で進め，フェーズ完了前に独立したレビュー担当が新規クローンから再現する．CIが緑でも要件不足なら完了としない．レビュー指摘は重大度・再現方法・修正コミット・再検証結果を記録する．

最低限のCI候補: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test; cargo build --target <選定MCU>; C harness build/test; trace check; license/SBOM check．Kani等は対応する固定版を確認して追加．コマンドとターゲットは実際の環境で確定し，未実行を成功扱いしない．

各フェーズ報告テンプレート: Goal / Commit / Requirements covered / Commands executed / Results / Evidence paths / Benchmark raw data / Review findings / Known limitations / Blockers / Next gate．証拠には入力ハッシュ・ツール版・ソースコミット・構成・結果を含める．

## 11. OSS運営・採用戦略

ライセンス候補は Apache-2.0 または MIT/Apache-2.0 dual．第三者由来コード・規格資料・生成物の権利は別途審査し，確定前に公開しない．SPDX，NOTICE，依存監査，DCO/CLAの選定，SECURITY.md，CONTRIBUTING.md，CODE_OF_CONDUCT，互換性ポリシー，保守対象版を用意する．LTSは資源と支援体制を確認してから約束する．

採用経路: 研究用host demo → 既存プロジェクト内のテスト専用導入 → 非安全クリティカルなSW-CのPoC → パートナーとの評価 → 安全関連の適用検討．各段階で既存手法へ戻せること，導入と撤去の費用を記録する．開発者インタビュー・外部再現・issueで実需を確認し，Eclipse SDV等への提案は重複する技術と協業可能性を整理してから行う．

## 12. リスク台帳

| リスク | 対応 |
|---|---|
| Rust標準機能の薄いラッパーに終わる | Bとの比較，価値のないAPI削除 |
| 複雑なDSLで学習工数増加 | 通常Rustを優先，マクロは任意 |
| リアルタイム性能悪化 | 実機計測，静的構成，予算超過時に設計変更 |
| AUTOSARの権利・商用ツール不足 | 汎用ABIから開始，実RTEを未検証として扱う |
| 型の状態と物理状態の不一致 | 応答・観測・timeoutを別モデル化 |
| 安全性の過大主張 | 適用範囲と証拠・未検証事項を明示 |
| 工数削減が実証できない | 仮説を反証として報告し方向修正 |
| 長期保守負担 | 小さなコア，依存削減，保守範囲の明示 |
| AI生成コードの欠陥 | 独立レビュー，反例，固定テスト，生成物の監査 |
| 影響分析の偽陰性 | 未解析領域を明示し，再検証を保守的に拡大．選択的実行を安全性保証と混同しない |
| 生成器が仕様誤りを複製 | 独立オラクル，生成器自身のテスト，成果物レビュー，ツール信頼性評価 |
| 意味的グラフの更新漏れ | base/head両方の抽出，構成ハッシュ，陳腐化検査 |
| CLIが既存環境を複雑化 | 薄い統合，既存コマンド併用，導入・撤去工数の評価 |

## 13. 参照資料（v0.1から引き継いだ調査起点，v0.2では再確認していない）

- AUTOSAR Classic Platform: https://www.autosar.org/ja/standards/classic-platform — 標準構造，資料の利用条件．商業的利用には権利確認が必要．
- AUTOSAR Release Event: https://www.autosar.org/news-events/release-event — Rustと既存RTEの統合，Cマクロによる制約．
- Eclipse S-CORE: https://eclipse-score.github.io/score/main/introduction/index.html — 車載OSS基盤，協業・安全プロセスの参考．
- VDA QMC Automotive SPICE publications: https://vda-qmc.de/en/automotive-spice__trashed/automotive-spice-veroeffentlichungen/ — 4.1（2026年8月）を掲載．実際の採用案件の指定版を優先．
- Ferrocene: https://github.com/ferrocene/ferrocene — 適格性評価済みRustツールチェーンの情報．対象版・利用条件を確認．
- Ferrocene ISO 26262 evaluation plan: https://public-docs.ferrocene.dev/main/qualification/evaluation-plan/link-with-iso-26262-requirements.html — ツール評価の参考．
- Kani: https://github.com/model-checking/kani — モデル検査の調査候補．
- embedded-hal: https://github.com/rust-embedded/embedded-hal — ハードウェア抽象化の調査候補．

## 14. 最終判断基準

開発者が既存の方法よりも少ない工数で，少なくとも同等の要求・検証・実行性能を満たすことを示せるか．示せないなら技術選定を見直す．本書は初期開発仕様であり，実際のOEM内部工程，安全要求，ターゲット機器，商用統合環境は未確定である．これらを調査・実証によって更新することがエージェントの責務である．


## 15. 初回ゴール — GitHub Issue / Sub-issue計画の構築

### 15.1 作業範囲

AIエージェントは指定された `katadrive` リポジトリを確認し，本仕様を実行可能なタスクへ分解する．初回は計画文書とGitHub管理情報のみを変更する．製品コード・プロトタイプ・商用環境への統合は行わない．既存IssueやMilestoneは無断削除しない．公開範囲や権限は現状を維持する．調査結果が不十分な項目は実装を確約せず調査Issueとして登録する．

### 15.2 Milestoneと親Issueの初期構成

| Milestone | Epic候補（安定ID） | 主要な受入ゲート |
|---|---|---|
| M0 Research | E00 計画基盤，E01 業界課題，E02 競合・既存技術，E03 採用条件・IP | 調査・仮説・対象範囲・障壁が明文化 |
| M1 Architecture & Baselines | E04 アーキテクチャ，E05 比較実装，E06 評価設計・例題 | 同一仕様・独立オラクル・測定計画が確定 |
| M2 Typed Functional Core | E07 型・DDD，E08 状態遷移，E09 関数合成・Port，E10 no_std・時間制約 | 通常Rustに対する追加価値，compile-fail，依存検査 |
| M3 Engineering Tools | E11 意味的依存グラフ，E12 影響分析，E13 成果物生成，E14 CLI・形式検証，E15 シミュレーション | 小規模な仕様変更を端から端まで再現，影響分析精度と証跡確認 |
| M4 Embedded & FFI | E16 C ABI，E17 MCU・性能 | ABIテスト・ターゲット予算・測定結果 |
| M5 AUTOSAR Integration | E18 許諾・実RTE統合 | 証拠レベルL0〜L4を正しく記録 |
| M6 Productivity Evaluation | E19 工数・欠陥検出・性能比較，E20 外部評価 | 比較結果と反証を公開可能な形で保存 |
| M7 OSS Release | E21 ドキュメント・再現性・運営 | 第三者がクリーン環境から再現可能 |
| M8 Industrial Adoption | E22 安全・品質・LTS・共同評価 | 外部評価・責任分界・保守条件が明確 |

Milestoneは第9章のPhaseと対応付ける．M6/M7は独立したゲートであり，研究用の早期リリースを妨げない．E番号は初期案であり，既存Issueとの照合後に変更してよい．ただし要求IDとの対応を保持する．

### 15.3 Issueの粒度・本文・依存関係

親Issueは成果のまとまりを示し，Sub-issueは一つの主要成果物を持ち，原則として独立したPRで検証できる単位とする．GitHubのネイティブSub-issueを使い，チェックリストだけで代用しない．依存関係はネイティブ機能が利用可能なら登録し，利用不能なら本文とマニフェストに記録し，制約を報告する．各Issueは次のテンプレートに従う．

```markdown
## Background
## Objective
## Requirement IDs / Research Hypotheses
## Scope / Non-goals
## Deliverables
## Dependencies / Blockers
## Acceptance Criteria
- [ ] 客観的な条件
## Verification Plan / Evidence Paths
## Risks / Assumptions
## References
```

優先度 `priority:P0`〜`P3`，種別 `type:epic/research/architecture/implementation/verification/benchmark/documentation/integration/review`，領域 `area:domain/graph/impact/generation/cli/verification/traceability/autosar/ffi/runtime/simulation/safety/security/licensing/productivity` を基本候補とし，既存Labelと重複させない．要求IDは本文にも持たせる．

必須の依存例: E01/E02/E03→E04/E06，E06→E05，E04→E07/E08/E09/E10，E07/E08→E11→E12/E13，E11→E14，E08→E15，E09→E16→E18，E03→E18，E10→E17，E05/E12/E13/E14/E17→E19，E19→E20．親Issue全体を不用意にブロッカーとせず，必要な葉Issue間の依存を用いる．依存グラフに循環を作らない．

### 15.4 登録方法と完了条件

1. 対象リポジトリ・権限・既存管理情報を取得する．
2. `docs/planning/issue-manifest.json` に安定キー，親キー，Milestone，要求ID，優先度，依存キー，本文，登録先を記録する．登録前にスキーマ，重複，要求網羅，依存循環を検査する．
3. 既存Issueを安定キーで照合し，必要なものだけ作成する．中断後に再実行しても重複を作らない．
4. 親子関係，依存関係，Milestone，Labelを登録して再取得する．API失敗・権限不足を成功としない．
5. `docs/roadmap.md`，`docs/project-mission.md`，`docs/requirements.md`，`docs/issue-map.md`，`docs/dependency-graph.md`，`docs/evaluation-plan.md`，`docs/research/initial-survey.md` を整備する．未確認の調査結果は明示する．
6. 独立レビューで網羅性，重複，粒度，依存循環，受入条件，安全・IP，MVPの現実性を確認する．修正後に再取得・再検証する．

DoD: 第4章の全MUST/SHOULDがIssueまたは理由付き延期に対応し，H1〜H8が評価Issueへ紐付く．登録された親子関係・依存・Milestoneがマニフェストと一致し，未登録項目はBLOCKEDと理由が記録されている．最終報告には件数，Issue URL，最初に着手可能なIssue，並列実行候補，未解決リスク，レビュー結果を含める．重大な未解決事項があれば完了としない．**初回ゴール終了後に停止し，実装フェーズへの指示を待つこと．**

## 16. Semantic Dependency Graph — 意味的依存グラフ

### 16.1 目的とモデル

単なるCargoのクレート依存グラフではなく，要求から実装・検証・外部契約までの関係を保持するホスト側の中間表現（IR）を提供する．初期実装は明示的なメタデータと限定されたRust解析を利用する．任意のRustコードの完全な意味解析は非目標である．

| ノード種類 | 例 |
|---|---|
| Requirement | LGT-003，要求の版・文書位置 |
| DomainType / Variant / Field | Mode::Fault，Brightness |
| Function / Transition | decide，Fault→Off |
| Invariant / Port / Adapter / ABI | 範囲制約，光センサー契約，Cヘッダ |
| Test / Proof / Artifact | 独立テスト，Kaniハーネス，状態図 |
| Config / BuildTarget | feature，target，構成・ツール版 |

辺は `depends_on`（依存元→依存先），`implements`，`verifies`，`declares_transition`，`binds`，`generated_from` など，方向と意味をスキーマで固定する．種類ごとに許容される始点・終点を定義する．逆向き探索用の索引を持つ．コード内の呼び出しだけで要求の意味的対応を推測しない．

```json
{
  "schema_version": "0.1",
  "nodes": [
    {"id": "req:LGT-003", "kind": "Requirement"},
    {"id": "fn:lighting/decide", "kind": "Function"},
    {"id": "test:fault-reset", "kind": "Test"}
  ],
  "edges": [
    {"from": "fn:lighting/decide", "to": "req:LGT-003", "kind": "implements", "origin": "declared"},
    {"from": "test:fault-reset", "to": "fn:lighting/decide", "kind": "verifies", "origin": "declared"}
  ]
}
```

上記は説明用の最小例．実際のスキーマには安定ID，内容フィンガープリント，ソース位置，根拠，抽出方法・版，構成ID，解析状態を加える．行番号のみを識別子にしない．絶対パスやユーザー名を証跡に含めない．ノード/辺の順序とシリアライズを固定する．

### 16.2 抽出と限界

初期は手書きの要求リンクと明示遷移メタデータ，Cargo metadata，構文解析による限定的な抽出を組み合わせる．マクロ展開，trait dispatch，cfg/features，FFI，生成コード，別言語の呼び出しなどは解析できる範囲を構成ごとに定義する．未解決の辺は `unknown` として保持する．将来のrust-analyzer等の活用は比較調査を経て決定する．要求・テストリンクが存在することは要求充足の証明ではない．

### 16.3 受入条件

- GRF-01: クリーンな別ディレクトリで同一入力から同じ正規化グラフが生成される．重複ID，欠落参照，不正な辺を負例テストで検出する．
- GRF-02: 各リンクの根拠を表示でき，未解析構成を明示する．型名変更やファイル移動で根拠のない同一視を行わない．
- Graphの依存関係は実装上の再帰等により循環してよい．Issue依存のDAGと混同せず，探索には訪問集合を使用する．
- ターゲットバイナリへグラフのランタイム依存を追加しない．

## 17. Change Impact Analysis — 変更影響分析

### 17.1 入出力とアルゴリズム

`katadrive impact --base <commit> --head <commit> --format json` を候補とする．base/headの双方を同一の対象構成で解析し，追加・削除・変更・未解析を区別する．改名は安定IDまたは明示的な移行情報がある場合にのみ確定する．要求，型，関数本体，遷移，外部ABI，設定，依存ツールの変化を種として扱う．削除ノードは旧グラフ，追加ノードは新グラフ，変更は双方の関連辺を用いる．影響の伝播規則は辺の種類ごとに定義する．

出力は変更種，影響ノード，根拠経路，関連要求，テスト・証明，ABI影響，生成物の再生成候補，解析不能箇所，再検証計画を含む．分類は `direct` / `transitive` / `unknown` 等とし，検出できなかったことを無影響の証明として扱わない．出力には双方のコミット，構成，グラフスキーマ，抽出器バージョンを含める．

```mermaid
flowchart LR
  A[Base graph] --> D[Semantic diff]
  B[Head graph] --> D
  D --> R[Typed impact propagation]
  R --> T[Requirements and tests]
  R --> P[Ports and ABI]
  R --> G[Regeneration candidates]
  R --> U[Unknown / full revalidation]
```

### 17.2 保守的な再検証方針

初期CLIは影響先を報告するが，必須CIのテスト・安全検証を自動で省略しない．解析範囲外や構成変更があれば影響集合を拡大し，全検証を推奨する．選択的なテスト実行は別の研究課題として，偽陰性の評価・利用者承認・常時フル検証との比較後にのみ導入する．

### 17.3 受入条件・比較実験

- IMP-01: 追加・削除・変更・構成差分を含む固定fixtureで，期待影響先と根拠経路を出力する．同一入力で結果が一致する．
- IMP-02: 不明な依存，壊れたグラフ，FFI変更を負例にし，無影響判定で処理を進めない．
- 人間が独立に作成しレビューした影響集合を正解参照として，precision，recall，偽陰性，unknown率，分析時間を測る．有限fixtureでの一致を一般的完全性と呼ばない．
- 初期の研究ゲートは，対象とした重大な影響の見落としゼロ（固定評価集合内），未解析項目の明示，通常Rust＋手作業との調査工数比較とする．結果が悪ければ分析範囲または設計を修正する．

## 18. Engineering Artifact Generation — 成果物生成

### 18.1 出力と生成元

| 成果物 | 生成元 | 初期優先度 |
|---|---|---|
| 状態遷移図（Mermaid/DOT） | 明示された状態・遷移・ガードメタデータ | P0 |
| 依存関係図，要求対応表（JSON/Markdown/CSV） | グラフ | P0 |
| 再検証計画・検証レポート | 影響分析，実測証跡 | P0 |
| コンパイル失敗テスト・境界値テスト候補 | 明示的な禁止操作・値制約 | P1 |
| Kaniハーネス候補 | 明示的不変条件・入力生成契約 | P1 |
| Cヘッダ・ABIマッピング | 明示的なFFI契約 | P1 |
| RTE Adapter・Runnable接続 | 許諾済み契約・対象ツール情報 | P2（権利・環境ゲート） |

生成器は任意の関数から真の仕様や完全なテストオラクルを自動推論すると主張しない．生成された状態図に不明なガードや動的遷移があれば表示する．要求の正本はレビュー済み要求文書であり，実装に合わせて要求を自動変更しない．生成物と手書きファイルを分離し，手書きの上書きを禁止する．テスト/証明の実行結果は実行済み証跡から取り込み，未実行をPASSとしない．

### 18.2 受入条件

- GEN-01: 同一入力・版・構成の生成物はバイト一致する．`generate --check` は未更新の成果物を検出する．作業ディレクトリに依存しない．
- GEN-02: 独立オラクルと手書き反例により生成器を検証する．生成物の適用範囲と仮定を明記する．
- GEN-03: 対象コンパイラで生成されたABIを検証し，不正入力と手書きshimとの差分を確認する．RTEについては第6章の証拠レベルを守る．
- EVD-01: 各成果物の入力ハッシュ・生成器版・ソースコミット・構成・結果を記録する．生成器自身の欠陥が複数成果物へ伝播するリスクを評価する．

## 19. Unified CLI・シミュレーション・開発者体験

### 19.1 コマンド契約（候補）

| コマンド | 動作 | 優先度 |
|---|---|---|
| `katadrive check` | 要求リンク・禁止依存・構成・グラフ検査 | P0 |
| `katadrive graph` | グラフと可視化出力 | P0 |
| `katadrive impact --base ... --head ...` | 変更影響と根拠・再検証計画 | P0 |
| `katadrive generate --check` | 成果物の陳腐化検査（通常generateは明示ディレクトリへ出力） | P0 |
| `katadrive test` | 既存テストコマンドを呼び，結果収集 | P0 |
| `katadrive verify` | 固定版の検証ツールを呼び証跡を保存 | P1 |
| `katadrive simulate --scenario ...` | 仮想時刻・イベント・障害再生 | P1 |
| `katadrive export --target c-abi` | 対象契約のC ABI成果物 | P1 |
| `katadrive bench` | 再現可能な性能・資源測定の実行と記録 | P1 |
| `katadrive init` | 最小テンプレート生成（既存ファイルを保護） | P2 |
| `katadrive export --target autosar` | 対象RTE連携（権利・環境確認後） | P2 |

共通設定は版付き `katadrive.toml` 等を候補とし，対象クレート，構成，要求ファイル，出力先，ツール版を明示する．終了コードは0=成功，1=検査失敗，2=入力・構成エラー，3=依存ツール不足等の案をADRで確定する．JSON出力のスキーマを版管理し，ログは機械可読出力と分離する．`--check` は書き込みをしない．ネットワークアクセスや商用ツール呼び出しは暗黙に行わない．未対応機能は明示的に失敗させる．既存Cargoコマンドの利用を妨げない．

### 19.2 シミュレーション

ホストの仮想時計とイベント列を入力にし，純粋なコアを実機と同一のロジックで実行する．要求状態，出力指令，観測状態，応答，エラー，時刻を別フィールドで記録する．シナリオ形式を版管理し，固定seedまたは完全な入力列で再現可能にする．障害注入は通信欠損・遅延・重複・不正値・応答失敗・再起動を候補とする．PCシミュレーションの成功を実機安全性・実時間性の証明としない．

CLI-01/SIM-01の受入: クリーンクローンで単一の文書化された手順によりグラフ作成→影響分析→成果物生成→テスト→シナリオ再生を行える．壊れた設定や未導入ツールを明示し，証跡の再現性をfixtureで確認する．開発者が既存ツールを直接操作する場合と比較して追加学習・設定工数も測定する．

## 20. 最小の縦断MVPと差別化の検証

### 20.1 最初に成立させる一本の開発フロー

装飾照明に新しい `Welcome` モードを追加する変更を初期の代表課題とする（安全要件・遷移条件は研究用仮仕様として先に確定する）．同じ要求変更を良く設計されたC，通常Rust，KataDriveで実施する．

1. 要求IDを追加し，Modeの直和型と状態遷移関数を変更する．
2. 通常Rustでも可能な網羅的matchによる検査を記録する．
3. KataDriveのグラフを新旧比較し，影響する遷移・要求・テスト・外部契約と理由を列挙する．
4. 状態図・要求対応表を再生成し，独立したテストと選択した不変条件の検証を行う．
5. HostとC ABIの同一入力列の一致を検証し，可能ならMCUで計測する．

初期MVPはP0の縦断フローに限定し，汎用DSL，高度なEffect System，全自動ARXML生成，任意Rustの完全解析，大規模GUIを必須としない．静的な型保証とグラフ・生成機能の効果をアブレーション（通常Rust，Rust＋グラフ，Rust＋グラフ・生成・CLI等）で切り分ける．

### 20.2 評価設計の追加要件

第8章の比較に加え，影響分析のprecision/recall，未解析率，生成物の不整合検出率，手動修正回数，ドキュメント更新工数，証跡収集工数，CLI導入・撤去工数を測る．変更タスクはモード追加，範囲変更，タイムアウト，外部契約変更，削除，設定差分を含み，数と条件を事前登録する．学習効果を考慮し，可能なら実施順序を分散する．小規模なケーススタディの結果を業界全体へ一般化しない．第8章の20%工数削減は探索目標であり，50%等の未実測値を宣伝しない．

### 20.3 最終的な採用判断

通常Rustと既存ツールで同等の成果が得られる場合は，独自APIを削減するか，グラフ・証跡・既存環境への統合に集中する．実RTEアクセスがない場合はホスト/模擬環境の成果だけを公開し，産業用互換性は未実証とする．量産採用，ASIL，安全認証，WCET保証はそれぞれ別の証拠・審査が必要である．

## 21. v0.2変更履歴と未決事項

- 名称をKataDrive（katadrive）に確定．クレート名・商標・名称重複は未調査．
- GRF/IMP/GEN/CLI/SIM/EVD/EVAL/DDDの要求IDを追加し，受入条件を明文化した．
- 初回ゴールをGitHub Issue/Sub-issue計画の登録・レビューに変更した．
- 開発支援ツールの縦断MVPを優先し，従来のコア・FFI・AUTOSAR・安全・性能要件を保持した．
- 未決事項: 対象リポジトリURL，対応Rust/MCU/コンパイラの版，RTE環境と利用権，グラフ抽出方式の最終選定，CLI実装方式，現場の実需，評価者の確保．Phase 0で調査し，ADRとIssueで管理する．
- 本版ではGitHub登録・外部資料の再検証・実装・実験を行っていない．仕様案と実績を混同しない．
