# 状態遷移図の生成（state-diagram 生成器）

状態: 初版（2026-12-07）．Issue E13-02（#108）の成果物．要求ID: `GEN-01`（関連仮説: `H7`）．実装は [`tools/generate/src/generators/state_diagram.rs`](../../tools/generate/src/generators/state_diagram.rs)（`kd-generate` の生成器 `state-diagram`）．

本書は，意味的依存グラフ（graph-v0）の遷移から状態遷移図（Mermaid・DOT）を生成する規則を定める．入力の読み方・来歴ヘッダ・手書きファイルとの分離・`check` による陳腐化の検出は生成器フレームワーク（[`generation.md`](generation.md)，E13-01）に従い，本書では繰り返さない．

位置付け: 仕様書 `docs/katadrive_agent_spec_v0.2.md` §18.1（状態遷移図は「明示された状態・遷移・ガードメタデータ」から生成し，不明なガードや動的遷移を表示する），§4 の `GEN-01`．グラフの語彙は [`graph.md`](graph.md)（E11-01）．

## 1. 範囲

- 作るもの: 状態機械ごとの詳細図と要約図（Mermaid・DOT），照明例題の生成物 `generated/lighting/`，遷移表との機械的な突合，陳腐化検査のCI．
- 作らないもの（Issueの Non-goals）: 図のレイアウト調整機能（配置は描画系に任せる），GUIビューア．
- 推論しないこと: 生成器はグラフにない状態・遷移・ガードを補わない．コードの呼出し関係から遷移を推測しない（仕様書 §18.1，graph.md §4）．

## 2. 入力

graph-v0 の文書を1つ（`--input`）．フレームワークが `kd_graph::check_bytes` で検査した文書だけが渡る．使う要素は次のとおり．

| 要素 | 使い方 |
|---|---|
| Transition ノード | 属性 `machine`，`state`，`event`，`next_state`（graph-v0で必須），`guard`，`row_id`（任意）．ノードの `analysis` |
| `source_state` 辺（Transition → Variant） | 遷移元が解決しているか．状態名とVariantの対応の検査（§3.2） |
| `target_state` 辺（Transition → Variant） | 遷移先が解決しているか（動的遷移の判定．§3.3） |
| `triggered_by` 辺（Transition → Variant） | イベントが解決しているか．イベント名とVariantの対応の検査 |

使わない要素: 遷移の `decision`・`command`・`updates`・`reason`（図を読みやすく保つため．遷移表の全列は表で読む），要求・テストへの辺（対応表はE13-06），Variant ノードの `analysis`（§9）．

## 3. 規則

### 3.1 状態機械と出力

- 状態機械は Transition の `machine` 属性で分ける．状態機械 `<m>` ごとに次の4ファイルを出力する（出力先からの相対パス）．

| ファイル | 形式 | 粒度 |
|---|---|---|
| `state-diagram/<m>.mmd` | Mermaid `stateDiagram-v2` | 詳細: 全ての遷移（1行＝1遷移のラベル `行ID イベント [ガード]`） |
| `state-diagram/<m>.dot` | Graphviz DOT `digraph` | 詳細: 1遷移＝1本の矢印 |
| `state-diagram/<m>.summary.mmd` | Mermaid | 要約: 遷移元と遷移先の組ごとに1本．ラベルはイベントの一覧と行数 |
| `state-diagram/<m>.summary.dot` | DOT | 要約: 同上 |

- 要約図はIssueのリスク「生成図が大きくなると読めない」への粒度の選択肢である．照明例題では詳細DOT図の矢印が69本，要約図が14本（状態の組の数）になる．
- Mermaid は同じ2状態の間に複数の矢印を書いても，描画では1本のラベルしか表示しなかった（§7.2の確認．69本の矢印を書いた詳細図を描画したSVGに現れた行IDは19種類だけだった）．このためMermaidの詳細図は，同じ組の遷移を1本の矢印にまとめ，ラベルを `<br/>` で区切って全ての行を並べる．DOT は1遷移＝1本のままである（Graphviz は多重辺をそのまま描いた）．
- 初期状態は描かない．graph-v0 に初期状態を表す属性・辺がないためである（§9）．

### 3.2 状態の同一性

- 図の状態は Transition の `state`・`next_state` 属性の値（遷移表の語彙）である．状態名の辞書順に `s0`，`s1`，… の識別子を振り，表示名に状態名を使う．
- 解決済みの `source_state`・`target_state` 辺があるとき，状態名とその辺の先の Variant は状態機械の中で1対1でなければならない．同じ状態名が2つの Variant を指す，または1つの Variant が2つの状態名で呼ばれる場合，生成器は失敗する（終了コード2）．イベント名と `triggered_by` 辺の先も同じ規則である．属性と辺の食い違いを図で隠さないためである．
- 名前の書式（`OFF` と `Mode::Off` のような対応規則）は仮定しない．

### 3.3 不明な要素の表示

仕様書 §18.1 の「不明なガードや動的遷移があれば表示する」を次のように具体化した．不明なものを既知として描かない（`?` の付かない矢印は，グラフ上で全て解決している遷移だけである）．

| 状況 | 判定 | 図での表示 |
|---|---|---|
| 不明なガード | Transition に `guard` 属性がない | ガードの位置に `[? guard unknown]`．宣言の欠落を「無条件」とみなさない（無条件の遷移は `ALWAYS` 等を明示する） |
| 動的遷移（遷移先が不明） | 解決済み（`resolved`）の `target_state` 辺がちょうど1本でない（辺がない，`unknown` の辺だけ，2本以上） | 擬似状態 `? unknown target` への矢印．ラベルに `? target unknown <理由>, declared <next_state>`．理由は `no_edge`，辺の `unknown_reason`，`ambiguous` |
| 遷移そのものが不明 | Transition ノードが `analysis: unknown` | ラベルに `? transition unknown <unknown_reason>` |
| 遷移元が未解決 | 解決済みの `source_state` 辺がちょうど1本でない | ラベルに `? source unresolved <理由>`（矢印は宣言された `state` から描く） |
| イベントが未解決 | 解決済みの `triggered_by` 辺がちょうど1本でない | ラベルに `? event unresolved <理由>` |

- DOT では不明な部分を持つ矢印と擬似状態を破線（`style=dashed`）にする．Mermaid では擬似状態だけを破線にする（`classDef`）．Mermaid の矢印に個別の書式を付ける方法は確かめていないため，文字の `?` を正とする．
- 要約図では，組ごとに不明な部分を持つ行の数を `(? n with unknown parts)` と書く．
- 各図の先頭（来歴ヘッダの後）に凡例をコメントで書く（状態機械名，遷移数，不明な部分を持つ遷移の数）．

### 3.4 文字の制限

状態名・イベント・ガード・行IDに使える文字は `A-Z a-z 0-9 _ . -` に限る．それ以外の文字（空白，`"`，`;`，`]`，日本語など）を含む値があれば生成器は失敗する（終了コード2）．Mermaid の状態図のラベルで安全に逃がす方法を確かめていないため，壊れた図を出す代わりに止める（既知の制限．§9）．状態機械名はファイル名に使うため `A-Z a-z 0-9 _ -` に限る．

### 3.5 決定性

遷移は Transition ノードのIDの順，状態は名前の順，要約の組は (遷移元ID, 遷移先ID) の順に並べる．集合・写像は `BTreeMap` だけを使う．出力に時刻・パス・環境の値を入れない（generation.md §6.1）．テスト `output_does_not_depend_on_node_order_in_memory` はノード・辺の順序を逆にしても出力が同じであることを確かめる．

## 4. 生成物と再生成

| 出力先 | 入力 | 生成物 |
|---|---|---|
| `generated/lighting/` | `testdata/graph/lighting-sample.json`（E11-01の手書きサンプルグラフ．Transition 69件．E06-01の遷移表から転記されている） | `state-diagram/lighting.{mmd,dot}`，`state-diagram/lighting.summary.{mmd,dot}` |
| `testdata/generate/state-diagram/expected/`（ゴールデン） | `testdata/generate/state-diagram/input/graph.json`（手書きfixture．[README](../../testdata/generate/state-diagram/input/README.md)） | `door`・`horn` の各4ファイル |

再生成のコマンドは [`generated/README.md`](../../generated/README.md) と上のfixtureのREADMEにある．`.gitattributes` の `linguist-generated` は付けない（generation.md §4.4の申し送りへの判断）．状態遷移図はレビューで読まれる成果物であり，PRの差分を既定で折りたたむと遷移の変化を見落とすためである．

## 5. 陳腐化検査と遷移表との突合

`scripts/generate/check_lighting_diagrams.sh`（CIは `.github/workflows/generated-lighting.yml` が同じスクリプトを実行する）は次の2つを行い，どちらかが失敗すれば終了コード1を返す．

1. 陳腐化: `kd-generate check --out-dir generated/lighting --generator state-diagram --input testdata/graph/lighting-sample.json`．グラフの遷移を変えて図を再生成しなかった場合，来歴ヘッダの入力ハッシュと本文が変わるため `stale` になる．
2. 突合: `scripts/generate/compare_state_diagram.py` が遷移表 `docs/requirements/lighting-transitions.csv` を Python の `csv` で読み，生成された `lighting.mmd` と `lighting.dot` を解析して辺集合（行ID，遷移元，イベント，ガード，遷移先）を作り，両者が一致すること（欠落も余分も重複もない）を確かめる．遷移表だけを変えてグラフと図を更新しなかった場合はここで失敗する．`?` の付いたラベルはガードの値に残すため，不明として描かれた遷移は遷移表の行と一致しない．解析器は生成器が書く書式の部分集合だけを受け付け，知らない行はエラー（終了コード2）にする（読み飛ばしで検査が素通りしないため）．

遷移表とグラフの一致そのものは，E11-01の `scripts/graph/check_graph.py --lighting`（`graph-schema.yml`）も確かめている．突合はそれと独立に，生成物が遷移表の全遷移を含むことを確かめる．

## 6. テスト

| テスト | 内容 |
|---|---|
| `tools/generate/tests/state_diagram.rs` | `ac1_lighting_diagrams_are_up_to_date`，`ac1_every_table_row_is_drawn_once_between_its_states`（遷移表の69行がDOTに1本ずつ，Mermaidに1ラベルずつ，正しい状態の組で現れ，不明の印がない），`ac2_transition_changed_in_graph_without_regeneration_is_stale`（メモリ上でT-068の遷移先を変えると `generated/lighting` の4ファイルが全て `stale`），`ac3_fixture_matches_golden_output`，`ac3_unknown_guard_and_dynamic_transitions_are_shown_as_unknown`，ガードの削除，状態とVariantの対応の矛盾・不正な文字・遷移のないグラフでの失敗，順序非依存 |
| `src/generators/state_diagram.rs` の単体テスト | 文字の制限，ラベルの書式 |
| `tests/golden.rs` | 登録された全生成器にゴールデンのディレクトリがあること（既存） |
| `scripts/generate/check_lighting_diagrams.sh` | §5 |

## 7. 検証の記録

2026-12-07（UTC．ローカルでは2026-12-08），macOS 26.5（arm64），rustc 1.97.1（`rust-toolchain.toml`），Python 3.14.2．ソースのコミットはPR本文に記録する．

### 7.1 受入条件の確認

| 確認 | コマンド | 結果 |
|---|---|---|
| 正例: 陳腐化なし・遷移表と一致 | `scripts/generate/check_lighting_diagrams.sh` | 終了コード0．4ファイル `up_to_date`，`lighting.mmd`・`lighting.dot` とも「69 transitions equal the table」 |
| 負例1: グラフの遷移だけを変更（T-068のガードを `RECOVERY_CONDITION_MET` に書き換え，再生成しない） | 同上 | 終了コード1．4ファイルとも `stale`（content differs from the regenerated file）．グラフは `git checkout` で戻した |
| 負例2: 遷移表だけを変更（T-068の遷移先を `MANUAL` に書き換え） | 同上 | 終了コード1．`check` は `up_to_date` だが，突合が Mermaid・DOT とも「missing (T-068, FAULT, RESET, RECOVERY_CONDITION, MANUAL)」「not in the table (… OFF)」を報告．遷移表は戻した |
| 負例3: 遷移表に行を追加（T-070） | `python3 scripts/generate/compare_state_diagram.py --table … --mermaid … --dot …` | 終了コード1．「missing (T-070, …)」を Mermaid・DOT とも報告．遷移表は戻した |
| 不明なガード・動的遷移の表示 | `cargo test -p kd-generate --test state_diagram` | 10件成功．fixtureの D-03 が `[? guard unknown]`，D-04・D-05 が `? unknown target` への矢印 |
| 書式・静的検査・テスト | `cargo fmt --all --check`，`cargo clippy --workspace --all-targets --locked -- -D warnings`，`cargo test --workspace --locked` | PR本文に結果を記録する |

### 7.2 描画系での確認

来歴ヘッダ（`%% `・`// ` のコメント）を図の宣言より前に置いた生成物を，実際の描画系で描画した（generation.md §12の未確認事項「ファイル先頭のコメントのヘッダを受け付けるか」への回答．下記の版に限る）．

| 描画系 | 版 | 対象 | 結果 |
|---|---|---|---|
| Graphviz `dot -Tsvg` | 14.1.5（Homebrew） | 6つの `.dot`（照明2，fixture4） | 全て終了コード0．照明の詳細図のSVGに行ID（`T&#45;001` 形式）が69種類現れた |
| mermaid-cli `mmdc` | `@mermaid-js/mermaid-cli` 11.4.2（依存の `mermaid` は 11.17.2），Google Chrome 158 をpuppeteerの実行ファイルに指定 | 6つの `.mmd` | 全て終了コード0．`<br/>` でまとめた後の照明の詳細図のSVGに行IDが69種類，fixtureの詳細図に D-01〜D-06 と `? guard unknown`（2か所）が現れた |

- 事実（上の確認で観察）: まとめる前のMermaid詳細図（14組の状態の間に69本の矢印）では，SVGに現れた行IDは19種類だった（T-003，T-004，T-012，T-015，T-017，T-018，T-021，T-024，T-029，T-032，T-034，T-035，T-037，T-041，T-046，T-049，T-051，T-068，T-069）．例えば OFF→OFF の13行のうち表示されたのは T-017 だけだった．§3.1の対処はこの観察による．Mermaid の内部でどの規則でラベルが落ちるかは調べていない（未確認）．
- 未確認: GitHub のWeb画面での `.mmd`・`.dot` ファイルの表示，Markdownに埋め込んだ場合の表示，mermaid-cli 以外のMermaidの版．Mermaid の構文の誤りで mmdc が失敗するかは確かめていない（意図的に崩した入力でも終了コード0のSVGが出た例があったため，描画の成否は「SVGに全ての行IDが現れること」で判断した）．
- この確認はローカルでの手作業であり，CIでは実行しない（ブラウザが必要なため）．

## 8. 主張の範囲

生成された図は「グラフに書かれた遷移を図にしたもの」である．図が実装の振る舞いと一致することは，グラフが実装から抽出され（E11-04以降），その抽出が正しい範囲でしか言えない．現在の入力は手書きのサンプルグラフであり，コードから抽出したものではない（§9）．仮説 `H7`（同一モデルからの再生成で文書と実装の不整合を減らす）は本Issueでは検証していない．

## 9. 仮定・未確認事項・既知の制限

- 未実施（Scopeの「抽出されたグラフでの確認」）: 抽出器 E11-04（#99）と遷移メタデータ E11-06（#92）がまだなく（2026-12-07時点で両IssueはOPEN），抽出されたグラフが存在しない．このため確認は手書きサンプルグラフ（E11-01）とfixtureだけで行った．抽出器ができたら，`generated/lighting` の入力を抽出したグラフに替え，同じ突合を実行する（E11-04への申し送り）．
- 既知の制限: Variant ノードの `analysis` は図に表示しない．照明のサンプルグラフではコード側の Variant が全て `unknown`（`not_yet_defined`．graph.md §11）だが，図の状態は遷移表の語彙で決まり，遷移元・遷移先の辺は `resolved` であるため，遷移は既知として描かれる．コードの解析状態は影響分析（E12）とグラフの解析範囲で扱う．
- 既知の制限: 初期状態・終了状態・階層状態・並行状態は描かない（graph-v0 にない．graph.md §10の変更候補）．
- 既知の制限: §3.4の文字の制限．遷移表の `updates` 列のような日本語の値は図に載せない．
- 既知の制限: 要約図はイベントだけを示し，ガードを省く．ガードは詳細図で読む．
- 仮定: 遷移表の行IDは状態機械の中で一意である（重複すれば生成器は失敗する）．
- 未確認: §7.2の未確認事項．Linux（CIのランナー）での実行（出力はOSに依存する処理を使わないため同じになる見込み．推測）．

## 10. 後続Issueへの申し送り

| Issue | 申し送り |
|---|---|
| E11-04，E11-06 | 抽出したグラフで `generated/lighting` を再生成し，`scripts/generate/check_lighting_diagrams.sh` で遷移表との一致を確かめる．遷移メタデータに `guard` を書かない遷移は「不明なガード」として表示される（§3.3） |
| E13-05 | 本生成器の故障モード（遷移の欠落・重複，不明を既知として描く，属性と辺の食い違いの見逃し）を評価対象に含める．ゴールデンは回帰を検出するだけで，正しさは §5 の独立した突合で確かめている |
| E13-06 | 依存図も同じ出力先 `generated/lighting/` に置ける（生成器ごとに `generator:` で所有が分かれる．generation.md §3 SEP-4）．陳腐化検査のスクリプトに `--generator` を足す |
| E14-03 | `katadrive generate` の `[generate].artifacts` に `state-diagram` を加える |

## 変更履歴

| 日付 | 版 | 内容 |
|---|---|---|
| 2026-12-07 | 0.1.0 | 初版（E13-02）．生成器 `state-diagram` 0.1.0 |

## 参考

- 仕様書 `docs/katadrive_agent_spec_v0.2.md` §1，§4（`GEN-01`），§18，§18.1
- [`generation.md`](generation.md)（E13-01），[`graph.md`](graph.md)（E11-01），[ADR-0008](../adr/0008-state-model.md)（照明例題の状態モデル），`docs/requirements/lighting-transitions.csv`（E06-01）
- Mermaid, State diagrams — https://mermaid.js.org/syntax/stateDiagram.html （確認日2026-12-07．generation.md §4.3で取得したページの要約．本Issueでは文書を読み直さず，§7.2の描画で挙動を確かめた）
- Graphviz, The DOT Language — https://graphviz.org/doc/info/lang.html （確認日2026-12-07．同上）
