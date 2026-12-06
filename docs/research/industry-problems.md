# 車載SW開発課題の公開証拠の整理

状態: 初版（2026-12-07）．Issue E01-01（#32）の成果物．公開文献をWeb検索で調べた結果であり，網羅的ではない．有償レポートの購入とインタビューは行っていない（インタビューはE01-03）．本書は業界全体の実態を断定しない．

関連する要求ID: `RES-01`（事実・推測・未確認の分離），`H1`，`H4`，`H5`（いずれも仮説）．

## 1. 目的と範囲

仕様書§2と `industrial-requirements.md` §6は，車載SW開発の課題として次の5つを想定している．本書は，それぞれについて公開された証拠を集め，定量データの有無とともに記録する．

| ID | 想定課題（仕様書§2の表現） | 本書で探した証拠 |
|---|---|---|
| P1 | 仕様変更時の手戻り | 変更影響分析（CIA）・トレーサビリティの実態に関する実証研究 |
| P2 | RTE統合工数 | AUTOSAR Classicの統合・構成作業，ECU統合の課題報告 |
| P3 | HIL待ち | HIL・試験環境の可用性が検証を律速するという報告 |
| P4 | コード生成の制約 | MBD（モデルベース開発）・コード生成の課題報告 |
| P5 | レビュー成果物の負担 | 設計成果物・追跡情報・試験仕様の作成と維持の負担，実装とのずれ |

## 2. 読み方

各主張に次の3つを付ける．

**区分**

- **事実**: 出典にその記述があることを2026-12-07に確かめた．ただし多くは要旨・書誌情報・ページの要約で確かめたものであり，論文全文は読んでいない．確認範囲は出典一覧（§8）の「確認範囲」列に示す
- **推測**: 出典の記述から本書が導いた解釈．出典自体はそう述べていない
- **未確認**: 今回の検索範囲で公開証拠を見つけられなかった，または出典の中身を確かめられなかった

**データ種別**

- **定量**: 人数・件数・時間などの数値を伴う（調査対象の人数だけでなく，結果の数値があるものを含む）
- **定性**: 数値を伴わない観察・インタビュー結果・事例報告
- **ベンダー主張**: 出典が製品・サービスを販売する当事者（ツールベンダー，シミュレータベンダー，エンジニアリングサービス企業）の記事・資料であり，第三者による裏付けを確認していない
- **業界団体**: 標準化団体の公開資料．第三者検証ではないが，製品販売の主張とは区別する

**根拠の強さ**（各課題の判定で使う）

- **査読あり**: 査読付き論文誌・国際会議の論文が根拠に含まれる
- **ベンダーのみ**: 根拠がベンダー主張だけである
- **公開証拠なし**: 今回の検索で該当する公開証拠を見つけられなかった

「未確認（公開証拠なし）」の行は，証拠が見つからなかったことの記録であり，出典欄には出典ではなく検索範囲（§7）を示す．それ以外の行は全て出典のURLまたはDOIを持つ．

注意: 査読ありの研究でも，対象が自動車以外の安全関連ドメイン，または組込み全般のものがある．各行に「対象」を明記した．自動車以外の研究を自動車の実態の証拠として扱うことは**推測**である．

## 3. 結論の要約

| 課題 | 公開証拠 | 根拠の強さ | 定量データ | ベンダー主張のみの部分 |
|---|---|---|---|---|
| P1 仕様変更時の手戻り | あり（影響分析の工数・支援不足について）．手戻りそのものの量は公開証拠なし | 査読あり．ただし定量データは自動車以外の安全関連ドメイン | あり（CIA工数，調査回答数）．自動車の手戻り工数は公開証拠なし | なし |
| P2 RTE統合工数 | 部分的（自動車のCI・統合の困難さ，AUTOSAR Adaptiveの構成負担，RustとRTEの接続制約）．Classic RTE統合工数の実測は公開証拠なし | 査読あり（統合一般，Adaptive）．Classic RTE固有は業界団体・ベンダーのみ | 公開証拠なし | Classic BSW構成作業の負担と改善の数値（S16） |
| P3 HIL待ち | 部分的（試験環境・試作車の可用性の制約）．HIL待ちが律速という定量証拠は公開証拠なし | ベンダーのみ＋実務者論文1件（査読の有無は未確認） | 公開証拠なし（ベンダーの概算のみ） | ほぼ全部（S17，S18） |
| P4 コード生成の制約 | 部分的（MBEツールの相互運用性・教育負担，生成コードとシミュレーションの不一致の可能性）．制約が設計の自由度を下げるという証拠は公開証拠なし | 査読あり（組込み全般の調査）．製品固有の制約はベンダー文書 | あり（調査回答数）．制約の影響の定量は公開証拠なし | 製品固有の制約（S19） |
| P5 レビュー成果物の負担 | あり（トレーサビリティの未解決課題，アーキテクチャ記述と実装の不整合，試験仕様の品質課題）．状態図・対応表の更新工数の定量は公開証拠なし | 査読あり．自動車の事例研究を含む | あり（課題数・調査回答数）．更新工数は公開証拠なし | なし |

5つの課題のいずれについても，「その課題が既存方法の工数の大きな割合を占める」ことを示す自動車ドメインの公開定量データは見つからなかった．したがって仮説H1・H4・H5の前提となる課題の大きさは，現時点で未確認である．E01-03のインタビューとM6の比較実験で確かめる必要がある．

## 4. 課題別の証拠

### P1 仕様変更時の手戻り（変更影響分析・トレーサビリティ）

| 主張ID | 主張 | 区分 | データ種別 | 対象 | 出典 | 発行年 |
|---|---|---|---|---|---|---|
| P1-01 | 安全関連ソフトウェアの変更影響分析について，スウェーデンとインドの実務者14名へのインタビューに基づく予備的な事例研究がある．技術者がCIAに費やす時間は平均で年間およそ50〜100時間と報告され，プロジェクトの段階によって大きく変わる | 事実 | 定量 | 進化する自動化システム（自動車ではない） | S01 https://doi.org/10.1007/978-3-319-45480-1_28 | 2016 |
| P1-02 | 同研究は，実務者の間でCIAの理解と重要度の認識が異なること，CIAが他の開発活動と絡み合うため改善の効果測定が難しいことを報告している | 事実 | 定性 | 同上 | S01 https://doi.org/10.1007/978-3-319-45480-1_28 | 2016 |
| P1-03 | 安全エビデンスの変更影響分析について，16の適用ドメイン・28か国から97件の有効回答を得た調査がある．自動化の程度は低く，最も多く挙げられた課題はツール支援の不足である．全種類の成果物に使われている商用の影響分析ツールは報告されなかった | 事実 | 定量 | 安全関連ドメイン横断（自動車を含むかの内訳は未確認） | S02 https://doi.org/10.1109/TSE.2016.2553032 | 2016 |
| P1-04 | CIAにおける技術者の情報探索に関するインタビュー研究では，トレーサビリティをCIAで特に有用と考えない技術者がいること，形式的な手法より柔軟な支援を好む傾向が報告されている | 事実 | 定性 | 大規模プロジェクトの産業事例（ドメインは未確認） | S03 https://doi.org/10.1109/ICPC.2017.20 | 2017 |
| P1-05 | 大手自動車会社での技術者・管理者20名へのインタビューによる探索的事例研究は，モデル駆動開発の摩擦点として，モデルの差分（diff）支援の不足と成果物間の点対点のトレーサビリティを挙げている | 事実 | 定性 | 自動車（大手自動車会社） | S04 https://doi.org/10.1007/978-3-642-33666-9_23 | 2012 |
| P1-06 | P1-01〜P1-05は，変更時の影響調査に工数がかかり，ツール支援が不足していることを示唆する．ただし「修正漏れによる手戻り」の発生頻度や工数を直接測った研究ではない | 推測 | — | — | S01 https://doi.org/10.1007/978-3-319-45480-1_28 ，S02 https://doi.org/10.1109/TSE.2016.2553032 | — |
| P1-07 | 自動車ドメインで，仕様変更に起因する手戻りの工数・頻度を示した公開定量データ | 未確認（公開証拠なし） | — | 自動車 | 検索範囲は§7．該当なし | — |

判定: 証拠あり（査読あり）．ただし定量データ（P1-01，P1-03）は自動車以外または内訳未確認のドメインのもの．手戻りそのものの量は公開証拠なし．

### P2 RTE統合工数

| 主張ID | 主張 | 区分 | データ種別 | 対象 | 出典 | 発行年 |
|---|---|---|---|---|---|---|
| P2-01 | 自動車メーカーへの2回のインタビューにより，システムエンジニアリングのツール群が複雑で，他ドメインでCIに有効なツールでも自動車の要求を満たしにくいこと，システムとバリューチェーンの複雑さがCIを難しくしていることが報告されている | 事実 | 定性 | 自動車（自動車メーカー1社） | S05 https://doi.org/10.1145/2961111.2962639 | 2016 |
| P2-02 | AUTOSAR Adaptive Platformの開発者の困りごとを，最小構成の試作を用いた設計科学研究で調べた論文は，困りごとの原因として仕様由来・実装由来・現場の慣行の3つを挙げ，構成ファイル管理のツール支援を推奨している | 事実 | 定性 | 自動車（AUTOSAR Adaptive．Classicではない） | S06 https://arxiv.org/abs/2607.05227 | 2026 |
| P2-03 | AUTOSARのリリースイベントのQ&Aは，Rustのコードは既存のRTE生成コードと組み合わせられるが，CはRustから使えないマクロに依存しており，Cと同等の性能を得るにはRTE生成器のRust対応が必要との見解を示している | 事実 | 業界団体 | AUTOSAR Classic | S07 https://www.autosar.org/news-events/release-event | 2025（R25-11のQ&A．日付はページで未確認） |
| P2-04 | AUTOSAR ClassicへのRust SW-C統合の事例記事は，bindgenでRunnableとRTEの読み書き関数のRustインターフェースをFFI経由で生成し，構成ツール側でRTE APIをアドレスで使う設定を有効にしたと述べている | 事実 | ベンダー主張 | AUTOSAR Classic（エンジニアリングサービス企業の事例） | S08 https://intellias.com/integrating-rust-based-applications-with-autosar-classic-environment/ | 2025 |
| P2-05 | P2-03とP2-04から，C以外の言語でSW-Cを書く場合，RTE APIの提供形態（マクロか関数か）が統合の追加作業になり得る | 推測 | — | AUTOSAR Classic | S07 https://www.autosar.org/news-events/release-event ，S08 https://intellias.com/integrating-rust-based-applications-with-autosar-classic-environment/ | — |
| P2-06 | AUTOSAR Classicの基本ソフトウェア構成の従来の作業は，サイロ化したツール，手作業の手戻り，不明確な要求トレーサビリティにより停滞しがちだと，構成ツールのベンダーが述べている．同記事は自社ツールによる自動化率・効率改善の数値を掲げているが，第三者による検証は確認していない（数値は本書に転記しない） | 事実（ベンダーがそう述べていること） | ベンダー主張 | AUTOSAR Classic | S16 https://blogs.sw.siemens.com/ee-systems/2025/07/31/siemens-capital-embedded-integrator/ | 2025 |
| P2-07 | RTE統合に判断ロジックの実装と同程度以上の工数がかかることを示す公開データ（`industrial-requirements.md` §6の仮説2） | 未確認（公開証拠なし） | — | AUTOSAR Classic | 検索範囲は§7．該当なし | — |

判定: 部分的な証拠あり．統合一般とAdaptiveの構成負担は査読あり（P2-01，P2-02）．Classic RTE固有の負担は業界団体とベンダーの資料のみ（P2-03，P2-04，P2-06）．工数の定量データは公開証拠なし．

### P3 HIL待ち

| 主張ID | 主張 | 区分 | データ種別 | 対象 | 出典 | 発行年 |
|---|---|---|---|---|---|---|
| P3-01 | Bosch Engineeringの著者による論文は，試作車は高価で自動車メーカーから期日どおりに提供されないことがあり，ECUソフトウェアの試験環境はコスト・効率・可用性で選ばれると述べ，低コストの試験装置で装置数と可用性を増やす案を示している | 事実 | 定性 | 自動車（パワートレインECU） | S09 https://saemobilus.sae.org/papers/efficient-testing-cost-awareness-low-cost-versus-hil-system-2012-01-0933 | 2012 |
| P3-02 | 試験ベンチは需要が多く設置場所が限られ，特に開発初期に不足し得ること，ベンチの構成は手作業で誤りが起きやすく，構成更新の依頼漏れで試験をやり直すことがあると，組込みソフトウェアのベンダーが述べている | 事実（ベンダーがそう述べていること） | ベンダー主張 | 自動車 | S17 https://windriver.com/blog/Streamlining-Automotive-Software-Testing | 2024 |
| P3-03 | HILラックは1台が高価なため配備が制限されがちで，機能チームが増えるとベンチ時間の取り合いが増え，空いても手作業の再構成に時間がかかると，シミュレータのベンダーが述べている | 事実（ベンダーがそう述べていること） | ベンダー主張 | 自動運転車の試験 | S18 https://www.opal-rt.com/blog/7-ways-simulation-breaks-down-in-autonomous-vehicle-testing-and-how-to-fix-them/ | 2025（日付の表記形式は未確認） |
| P3-04 | P3-01〜P3-03は，HILや試作車の可用性が制約になり得ることを示す．ただしP3-02，P3-03は仮想ECU・シミュレーション製品を販売する立場からの記述であり，HIL待ちが検証の律速になっている頻度や時間は示していない | 推測 | — | — | S09 https://saemobilus.sae.org/papers/efficient-testing-cost-awareness-low-cost-versus-hil-system-2012-01-0933 ，S17 https://windriver.com/blog/Streamlining-Automotive-Software-Testing ，S18 https://www.opal-rt.com/blog/7-ways-simulation-breaks-down-in-autonomous-vehicle-testing-and-how-to-fix-them/ | — |
| P3-05 | HIL・試験ベンチの待ち時間や利用率を測った査読付きの公開研究 | 未確認（公開証拠なし） | — | 自動車 | 検索範囲は§7．該当なし | — |

判定: 根拠はほぼベンダー主張のみ．P3-01は自動車部品企業の実務者による論文だが，SAE技術論文の査読の有無と本文は未確認．HIL待ちの定量データは公開証拠なし．

### P4 コード生成の制約

| 主張ID | 主張 | 区分 | データ種別 | 対象 | 出典 | 発行年 |
|---|---|---|---|---|---|---|
| P4-01 | 組込みシステム分野のモデルベースエンジニアリングについて，主に実務者113名のオンライン調査がある．回答者の多数がMBEを使い，主な用途はシミュレーション・コード生成・文書化である．主な欠点はMBEツール間の相互運用性，開発者の教育負担の大きさ，使い勝手である | 事実 | 定量 | 組込み全般（業種の内訳は未確認） | S10 https://doi.org/10.1007/s10270-016-0523-3 | 2016（オンライン公開），2018（巻号） |
| P4-02 | P1-05と同じ自動車の事例研究は，モデル駆動開発に影響する要因の一つとしてドメイン固有言語と型の必要性を挙げている | 事実 | 定性 | 自動車（大手自動車会社） | S04 https://doi.org/10.1007/978-3-642-33666-9_23 | 2012 |
| P4-03 | AUTOSAR向けコード生成の製品文書は，Classicのコンパイラ抽象化マクロが一部の要素で生成されないことなど複数の制約を挙げ，特定のコード置換ライブラリを使うと生成コードの振る舞いがシミュレーションと異なり得るとして，SILシミュレーションでの確認を勧めている | 事実（ベンダーが自社製品の制約としてそう述べていること） | ベンダー主張 | AUTOSAR Classic・Adaptive向けコード生成 | S19 https://www.mathworks.com/help/autosar/ug/limitations-and-tips-codegen.html | 確認日時点の版（発行年は未確認） |
| P4-04 | 自動車の組込みソフトウェアにおけるMBDの経済的影響を扱った論文があるが，要旨を取得できず内容は確かめていない | 未確認 | — | 自動車 | S11 https://doi.org/10.1365/s38314-011-0016-7 | 2011 |
| P4-05 | P4-01とP4-03は，コード生成を使う開発でツール連携と生成物の検証に追加の作業が生じ得ることを示唆する．ただし，コード生成の制約が設計の自由度を下げているかは示していない | 推測 | — | — | S10 https://doi.org/10.1007/s10270-016-0523-3 ，S19 https://www.mathworks.com/help/autosar/ug/limitations-and-tips-codegen.html | — |
| P4-06 | コード生成ツールの制約が設計の自由度を下げていることを示す自動車ドメインの公開研究（定量・定性とも） | 未確認（公開証拠なし） | — | 自動車 | 検索範囲は§7．該当なし | — |

判定: 部分的な証拠あり．MBE全般の課題は査読あり（P4-01）．製品固有の制約はベンダー文書（P4-03）．「設計の自由度を下げる」という想定は公開証拠なし．

### P5 レビュー成果物の負担

| 主張ID | 主張 | 区分 | データ種別 | 対象 | 出典 | 発行年 |
|---|---|---|---|---|---|---|
| P5-01 | 自動車ドメインのトレーサビリティについて，三次文献レビュー・自動車サプライヤーでの事例研究・多声文献レビューを組み合わせた研究がある．レビューで22の課題と16の解決策を，事例研究で17の課題を見出し，うち6つは未解決である．ISO 26262等の安全規格がトレーサビリティを求めることを背景としている | 事実 | 定量 | 自動車（サプライヤー1社の事例を含む） | S12 https://doi.org/10.1016/j.jss.2018.03.060 | 2018 |
| P5-02 | 同研究は，一般的なトレーサビリティの課題と自動車ドメインの課題は大きく重なるが，経験のされ方が異なると結論している | 事実 | 定性 | 自動車 | S12 https://doi.org/10.1016/j.jss.2018.03.060 | 2018 |
| P5-03 | 93名と72名を対象とした2つの調査は，アーキテクチャ記述どうし，およびアーキテクチャ記述とコードの間に不整合が生じ，そのためアーキテクチャ記述が作成者の望むほど信頼・利用されていないことを報告している | 事実 | 定量 | ソフトウェアアーキテクチャ全般（要旨にドメインの記載なし．自動車かは未確認） | S13 https://doi.org/10.1109/ICSA.2019.00024 | 2019 |
| P5-04 | Volvo Car GroupとVolvo Group Truck Technologyの2つの事例研究は，上位の記述的アーキテクチャと，実装チームが日常的に使うより複雑な作業用アーキテクチャの2つが併存し，上位アーキテクチャの担当チームが開発組織から孤立しがちだと報告している | 事実（検索結果の要約による．要旨・本文は未取得） | 定性 | 自動車 | S14 https://doi.org/10.1109/WICSA.2015.18 | 2015 |
| P5-05 | ドイツのOEM1社とサプライヤー3社での17件の半構造化インタビューと，26名の社内・10名の社外の従業員による評価から，試験仕様書の品質を下げる課題を9分類で整理した研究がある．分類には入力成果物の入手性と内容の問題，プロセス，コミュニケーション，品質保証，ツールが含まれる | 事実 | 定量 | 自動車 | S15 https://doi.org/10.1007/s11219-020-09523-0 | 2020 |
| P5-06 | S04の事例研究も，成果物間の点対点のトレーサビリティを摩擦点に挙げている（P1-05） | 事実 | 定性 | 自動車 | S04 https://doi.org/10.1007/978-3-642-33666-9_23 | 2012 |
| P5-07 | P5-01〜P5-06は，追跡情報・設計記述・試験仕様といったレビュー対象の成果物の作成と維持に課題があり，設計記述が実装とずれ得ることを示す | 推測 | — | — | S12 https://doi.org/10.1016/j.jss.2018.03.060 ，S13 https://doi.org/10.1109/ICSA.2019.00024 ，S15 https://doi.org/10.1007/s11219-020-09523-0 | — |
| P5-08 | 状態図や対応表などのレビュー成果物の更新にかかる工数を自動車ドメインで測った公開定量データ | 未確認（公開証拠なし） | — | 自動車 | 検索範囲は§7．該当なし | — |

判定: 証拠あり（査読あり，自動車の事例を含む）．課題の存在は複数の研究で報告されているが，更新工数の定量データは公開証拠なし．

## 5. ベンダー発表のみが根拠の項目

次の項目は，根拠がベンダー主張（製品・サービスを販売する当事者の記事・文書）だけであり，第三者の裏付けを確認していない．KataDriveの計画や比較実験の前提にする場合は，インタビュー（E01-03）や独立した文献で裏付けを取ってから使う．

| 主張ID | 内容 | 出典 | 注意点 |
|---|---|---|---|
| P2-04 | Rust SW-CからRTE APIへFFIで接続する手順 | S08 | 1社の事例記事．手順の存在は示すが，工数は示さない |
| P2-06 | Classic BSW構成作業の負担と，ツールによる改善の数値 | S16 | 改善の数値は自社ツールの宣伝であり，比較条件が不明 |
| P3-02 | 試験ベンチの不足，手作業の構成による誤りとやり直し | S17 | クラウド接続のベンチ・SILを販売する立場からの記述 |
| P3-03 | HILラックの費用，ベンチ時間の取り合い，再構成時間 | S18 | シミュレータを販売する立場からの記述．数値の根拠は示されていない |
| P4-03 | AUTOSAR向けコード生成の制約，生成コードとシミュレーションの不一致の可能性 | S19 | 自社製品の制約の自己記載．他社製品や設計への影響は示さない |

課題単位で見ると，P3（HIL待ち）は，ベンダー主張以外の根拠が実務者論文1件（S09，本文未確認）しかなく，実質的にベンダー発表に依存している．

P2-03（S07）はAUTOSARの公開Q&Aであり，製品を販売する当事者ではないため上表に含めない．ただし第三者検証ではない．

## 6. 仮説との関係（推測）

この節は本書の解釈であり，出典の記述ではない．

| 仮説 | 関係する証拠 | 現時点の評価 |
|---|---|---|
| H1 ドメイン境界の明示により変更工数が下がる | P1-01〜P1-05は変更影響分析の工数とツール支援の不足を示す | 課題の存在は支持されるが，自動車での量は未確認．境界の明示が効くかは別途実験が必要（E06，E19） |
| H4 要求と検証証跡の自動連携によりレビュー・統合工数が下がる | P5-01〜P5-06は追跡・設計記述・試験仕様の課題を示す．P1-04はトレーサビリティを有用と考えない技術者がいることを示す | 課題の存在は支持される．ただしP1-04は，形式的な追跡を増やすだけでは使われない可能性を示しており，反証の候補として扱う |
| H5 既存コンポーネントを段階的に移行できる | P2-03〜P2-05はRustとRTEの接続に追加作業があり得ることを示す | 移行の手順は事例があるが，移行の工数は未確認 |

## 7. 調査の方法と限界

- 2026-12-07にWebSearchで英語・日本語の検索語を用いて調べた．主な検索語は「change impact analysis」「traceability automotive」「AUTOSAR Classic integration」「hardware-in-the-loop availability」「model-based development code generation」と，それぞれの調査研究・インタビュー研究を指す語
- DOIはCrossrefのAPIで書誌情報（題名・掲載誌・発行年・著者）を照合した．要旨はCrossref，Semantic Scholar，arXiv，出版社・大学リポジトリのページから取得した．論文の全文は読んでいない
- 自動車以外のドメインの研究（S01，S02，S03，S13）を含む．自動車の実態への適用は推測である
- 英語の文献に偏っている．日本語の公開調査（例: IPAの組込みソフトウェア産業の実態調査）は検索で存在を確認したが，自動車固有の記述を確かめておらず，本書の根拠に使っていない
- 古い研究（2012〜2016年）を含み，SDVやAUTOSARの最近の版における現状を反映していない可能性がある
- 有償レポート，規格本文，非公開の社内資料は対象外とした．規格の原文は転載していない
- 出典の内容は変わり得る．特にベンダーのWebページは更新・削除され得る

### 未読の候補（次の作業）

次の文献は検索で見つけたが，要旨を取得できなかった，または本書の範囲で内容を確かめていない．本書の主張の根拠には使っていない．

- M. Broy, "Challenges in automotive software engineering," ICSE 2006. https://doi.org/10.1145/1134285.1134292
- R. Wohlrab ほか，自動車サプライヤーにおけるトレーサビリティの変化に関する研究（Chalmers）. https://research.chalmers.se/en/publication/?id=517202
- G. Liebel ほか，自動車の要求工学におけるモデル利用に関する研究（Software and Systems Modeling，2019．DOIは未確認）
- D. Flemström ほか，車両メーカーでの統合試験の自動化順序に関する事例研究．https://doi.org/10.1007/s11219-017-9401-7 （要旨は統合試験の手作業工数を扱い，HILの可用性には触れていないため，P3の根拠に使っていない）

## 8. 出典一覧

確認日はすべて2026-12-07．「確認範囲」は本書の記述をどこまで確かめたかを示す．

| ID | 書誌 | URL / DOI | 種別 | 確認範囲 |
|---|---|---|---|---|
| S01 | M. Borg, J. L. de la Vara, K. Wnuk, "Practitioners' Perspectives on Change Impact Analysis for Safety-Critical Software – A Preliminary Analysis," SAFECOMP 2016, LNCS 9923 | https://doi.org/10.1007/978-3-319-45480-1_28 （プレプリント https://arxiv.org/abs/1605.07105 ） | 査読付き国際会議 | DOIの書誌（Crossref），arXivの要旨 |
| S02 | J. L. de la Vara, M. Borg, K. Wnuk, L. Moonen, "An Industrial Survey of Safety Evidence Change Impact Analysis Practice," IEEE TSE 42(12), 2016 | https://doi.org/10.1109/TSE.2016.2553032 | 査読付き論文誌 | DOIの書誌（Crossref），Lund大学リポジトリの要旨 |
| S03 | M. Borg, E. Alégroth, P. Runeson, "Software Engineers' Information Seeking Behavior in Change Impact Analysis – An Interview Study," ICPC 2017 | https://doi.org/10.1109/ICPC.2017.20 （プレプリント https://arxiv.org/abs/1703.01897 ） | 査読付き国際会議 | DOIの書誌（Crossref），arXivの要旨 |
| S04 | A. Kuhn, G. C. Murphy, C. A. Thompson, "An Exploratory Study of Forces and Frictions Affecting Large-Scale Model-Driven Development," MODELS 2012, LNCS 7590 | https://doi.org/10.1007/978-3-642-33666-9_23 （プレプリント https://arxiv.org/abs/1207.0855 ） | 査読付き国際会議 | DOIの書誌（Crossref），arXivの要旨 |
| S05 | E. Knauss, P. Pelliccione, R. Heldal ほか, "Continuous Integration Beyond the Team: A Tooling Perspective on Challenges in the Automotive Industry," ESEM 2016 | https://doi.org/10.1145/2961111.2962639 | 査読付き国際会議 | DOIの書誌（Crossref），Chalmersリポジトリの要旨 |
| S06 | B. Haraldsson, S. Basu, M. Staron, E. Mayer, "An Investigation of the AUTOSAR Adaptive Platform from an Industry Perspective," arXiv:2607.05227（ICSA 2026で発表との記載） | https://arxiv.org/abs/2607.05227 | プレプリント（会議発表の記載あり．査読版は未確認） | arXivの要旨 |
| S07 | AUTOSAR, Release Event（R25-11のQ&Aを含むページ） | https://www.autosar.org/news-events/release-event | 業界団体の公開資料 | ページの該当箇所 |
| S08 | Intellias, "Integrating Rust-Based Applications with AUTOSAR Classic Environment" | https://intellias.com/integrating-rust-based-applications-with-autosar-classic-environment/ | ベンダー（エンジニアリングサービス企業）の記事 | ページの該当箇所 |
| S09 | S. Mueller, P. Langjahr (Bosch Engineering GmbH), "Efficient Testing and Cost Awareness: Low-Cost versus HIL-System," SAE Technical Paper 2012-01-0933 | https://saemobilus.sae.org/papers/efficient-testing-cost-awareness-low-cost-versus-hil-system-2012-01-0933 | 業界実務者の技術論文（査読の有無は未確認） | SAE Mobilusの要旨 |
| S10 | G. Liebel, N. Marko, M. Tichy, A. Leitner, J. Hansson, "Model-based engineering in the embedded systems domain: an industrial survey on the state-of-practice," Software and Systems Modeling 17(1), 2018 | https://doi.org/10.1007/s10270-016-0523-3 | 査読付き論文誌 | DOIの書誌（Crossref），Chalmersリポジトリの要旨 |
| S11 | M. Broy, H. Krcmar, J. Zimmermann, S. Kirstan, "Economical impact of model-based development of embedded software systems in cars," ATZelektronik worldwide, 2011 | https://doi.org/10.1365/s38314-011-0016-7 | 業界誌 | DOIの書誌（Crossref）のみ．要旨は未取得 |
| S12 | S. Maro, J.-P. Steghöfer, M. Staron, "Software traceability in the automotive domain: Challenges and solutions," Journal of Systems and Software 141, 2018 | https://doi.org/10.1016/j.jss.2018.03.060 | 査読付き論文誌 | DOIの書誌（Crossref），Semantic Scholarの要旨 |
| S13 | R. Wohlrab, U. Eliasson, P. Pelliccione, R. Heldal, "Improving the Consistency and Usefulness of Architecture Descriptions: Guidelines for Architects," ICSA 2019 | https://doi.org/10.1109/ICSA.2019.00024 | 査読付き国際会議 | DOIの書誌（Crossref），Semantic Scholarの要旨 |
| S14 | U. Eliasson, R. Heldal, P. Pelliccione, J. Lantz, "Architecting in the Automotive Domain: Descriptive vs Prescriptive Architecture," WICSA 2015 | https://doi.org/10.1109/WICSA.2015.18 | 査読付き国際会議 | DOIの書誌（Crossref）．内容は検索結果の要約のみ（要旨は未取得） |
| S15 | K. Juhnke, M. Tichy, F. Houdek, "Challenges concerning test case specifications in automotive software testing: assessment of frequency and criticality," Software Quality Journal, 2020 | https://doi.org/10.1007/s11219-020-09523-0 | 査読付き論文誌 | DOIの書誌と要旨（Crossref） |
| S16 | Siemens（B. Morris）, "Siemens Capital Embedded Integrator"（ブログ記事，2025-07-31） | https://blogs.sw.siemens.com/ee-systems/2025/07/31/siemens-capital-embedded-integrator/ | ベンダー（ツールベンダー）の記事 | ページの該当箇所 |
| S17 | Wind River, "Streamlining Automotive Software Testing"（ブログ記事，2024-08-07） | https://windriver.com/blog/Streamlining-Automotive-Software-Testing | ベンダー（組込みソフトウェア企業）の記事 | ページの該当箇所 |
| S18 | OPAL-RT, "7 ways simulation breaks down in autonomous vehicle testing and how to fix them"（ブログ記事，2025） | https://www.opal-rt.com/blog/7-ways-simulation-breaks-down-in-autonomous-vehicle-testing-and-how-to-fix-them/ | ベンダー（シミュレータ企業）の記事 | ページの該当箇所 |
| S19 | MathWorks, AUTOSAR Blockset ドキュメント "Limitations and Tips" | https://www.mathworks.com/help/autosar/ug/limitations-and-tips-codegen.html | ベンダー（ツールベンダー）の製品文書 | ページの該当箇所 |
