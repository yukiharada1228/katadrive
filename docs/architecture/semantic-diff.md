# 意味的差分 v0（base/head比較・変更種別・改名の扱い）

状態: 初版（2026-12-07）．Issue E12-01（#93）の成果物．要求ID: `IMP-01`（関連: `IMP-02`，`GRF-01`，`GRF-02`，`EVD-01`）．

- 期待差分つきfixture: [`testdata/impact/diff-cases/`](../../testdata/impact/diff-cases/)（仕様と一覧は同ディレクトリの `README.md`）
- 規則の参照実装: [`scripts/impact/semantic_diff.py`](../../scripts/impact/semantic_diff.py)，fixtureの生成器 `scripts/impact/make_diff_cases.py`，自己テスト `scripts/impact/test_semantic_diff.py`，CI `.github/workflows/semantic-diff.yml`

本書は，同じ解析構成で作った2つの `graph-v0` 文書（base・head）を比べて，ノードと辺を**追加・削除・変更・改名・未解析**に分類する規則と，その出力の構造を定める．影響の伝播（どの辺を辿って何が影響を受けるか）はE12-02，`impact` エンジンと `impact-v0` スキーマはE12-03，再検証計画と保守的フォールバックはE12-04が担当する．参照実装は規則が曖昧でないこととfixtureの期待値が規則に従うことを機械的に確かめるためのものであり，E12-03（`tools/impact/`）の代わりではない．

上位の判断: [`graph.md`](graph.md)（graph-v0．特に §5 安定IDとフィンガープリント，§5.3 改名・移動，§5.4 `supersedes`，§7 解析状態，§10 版管理），[ADR-0007](../adr/0007-engineering-toolchain-architecture.md)（決定5.5・5.6: 版の一致の検査，`impact` は抽出器を直接呼ばない），仕様書 §17.1〜§17.2．

## 0. 読み方

- 「事実」は本リポジトリの文書・ファイル・実行結果で確かめたこと，「推測」は根拠からの判断，「未確認」は確かめていないことを表す．
- 「MUST」は差分を作る実装（E12-03）が守る規則である．参照実装と fixture（§10）で検査する．
- 差分は「グラフに表れた変化」の分類である．グラフに表れない変化（§9）は差分に現れない．**差分が空であることは「変更がない」ことの証明ではない**（仕様書 §17.1「検出できなかったことを無影響の証明として扱わない」）．

## 1. 範囲

| 本書で決める | 本書で決めない（担当） |
|---|---|
| 比較の前提条件（同じスキーマ・抽出器の版・構成）と，満たさないときの入力エラー | 前提を満たすようにbase/headのグラフを作り直す手順（E14-03） |
| ノード・辺の同一性（安定ID）と変更の判定（フィンガープリント・属性・解析状態） | フィンガープリントの入力の定義（graph.md §5.2，コード要素はE11-07） |
| 改名・移動の確定規則（`supersedes` による対応付け） | 移行情報の宣言の書き方（コード内の注記・移行表等．E11-06，§11） |
| 変更の種（要求・型・関数本体・遷移・外部ABI・設定・依存ツール等）の付け方 | 種ごと・辺の種類ごとの伝播規則，`direct`／`transitive`／`unknown` の分類（E12-02） |
| 構成差分の扱い | 構成差分が起きたときの再検証範囲の拡大（E12-02，E12-04） |
| 差分出力の論理構造と決定的な順序 | `impact-v0` のJSON Schema，コミットIDの記録（E12-03，E14-03） |

Non-goals（Issueより）: 影響の伝播（E12-02）．本書は差分の各要素に「どちらのグラフの辺を使うか」（§6）までを定め，辺を辿ることはしない．

## 2. 比較の前提条件（MUST）

差分は次の順に前提を確かめ，満たさないときは**差分を出さずに入力エラー**とする．入力エラーを「変更なし」「影響なし」として扱わない（graph.md §10，`IMP-02`）．参照実装の終了コードは2である（CLIの終了コードの割当てはE14-01）．

| # | 条件 | 満たさないとき | 理由 |
|---|---|---|---|
| P1 | base・headの両方が graph-v0 の検査（スキーマと整合性．graph.md §9）に通る | `D-INVALID-GRAPH`（`side` に base/head） | 壊れたグラフの差分は意味を持たない．仕様書 §17.3 の `IMP-02` の負例「壊れたグラフ」 |
| P2 | `schema` が同じで，`schema_version` の `MAJOR.MINOR` が同じ（PATCHの違いは許す） | `D-SCHEMA-MISMATCH` | graph.md §10: PATCHは受理する文書の集合と意味を変えない．MINOR以上はID・フィンガープリントの規則が変わり得る |
| P3 | 抽出器の集合（`extractors[]` の `id` と `version` の組）が同じ | `D-EXTRACTOR-MISMATCH` | ADR-0007 決定5.6，graph.md §5.2: 異なる抽出器の版のフィンガープリントは比較しない．`name` は表示用のため比べない |
| P4 | 文書の `configuration`（構成ID）が同じ | `D-CONFIG-MISMATCH` | 1つの文書は1つの解析構成に対応する（graph.md §7.3）．別の構成どうしの比較はbase/headの差分ではない（§7） |

- P3・P4を満たさないとき，`cli impact` は同じ版の抽出器・同じ構成でbase/headの両方を作り直す（ADR-0007 決定5.6，E14-03）．差分の側で読み替えない．
- 構成IDが同じで構成の中身（Configノードの属性）が違う場合は前提を満たす．これは構成差分として差分の中で報告する（§7）．

## 3. 同一性

### 3.1 ノード

- 同一性は**IDの一致**と，**headのノードの `supersedes`（明示的な移行情報）による対応付け**だけで決める（graph.md §5.3，§5.4）．
- 名前（`name`）の類似，フィンガープリントの一致，ファイル位置の近さ，`inferred` の情報では対応付けない．中身が同じでもIDが違えば別のノードである．
- base・headの両方にあるIDは同じノードの組である．baseだけにあるIDは削除，headだけにあるIDは追加である（ただし次の改名の対応付けを先に適用する）．

### 3.2 改名・移動の確定規則（`supersedes`）

headのノード `N` が `supersedes: [{previous_id: P, evidence}]` を持つとき，次の全てを満たす場合に限り，`P`（base）と `N`（head）を同じ要素の改名として**確定**する．

1. `P` がbaseに存在する．
2. `N` がbaseに存在しない（`N` は新しいID）．
3. `N` が対応付ける `P` が1つだけである（統合ではない）．
4. `P` がheadに残っていないこと，同じ `P` を2つのノードが引き継がないこと，`P` と `N` の種別が同じことは，graph-v0の検査（`E-SUPERSEDES`）がP1で保証する．

満たさない場合は改名を確定せず，警告（`diagnostics`）を出してそれぞれを単独で分類する．

| 状況 | 分類 | 警告 |
|---|---|---|
| `P` がbaseにない（古い移行情報の持ち越し，打ち間違い等） | `N` は追加として扱う | `W-SUPERSEDES-UNMATCHED` |
| `N` がbaseにも存在する（既存の要素が他の要素を吸収した） | `P` は削除，`N` は通常の組として比較 | `W-SUPERSEDES-TARGET-EXISTED` |
| `N` が2つ以上の `P` を対応付ける（統合） | 各 `P` は削除，`N` は追加 | `W-SUPERSEDES-MERGE`（`P` ごと） |

**移行情報のない改名は「削除＋追加」として扱う（MUST）．** 型名・関数名・バリアント名の変更や，モジュールのパスが変わる移動で，`supersedes` がない（または上の条件を満たさない）場合，旧IDのノードは削除，新IDのノードは追加に分類する．中身（フィンガープリント）が同じでも同一視しない（fixture `c08`，`c11`）．

- 確定した改名では，差分の要素に `rename.evidence`（`supersedes` の根拠）と `rename.id_change` を付ける．`id_change` はキーを最後の `::` または `/` で「親のパス」と「末尾の名前」に分け，親が同じなら `name`（改名），末尾が同じなら `path`（移動），両方違えば `name_and_path` とする．`id_change` は表示と集計のためであり，分類は同じ `renamed` である．
- 確定した改名は，削除＋追加と違い，**辺の比較で旧IDを新IDに読み替える**（§3.3）．このため改名だけで辺の追加・削除が大量に出ることはない．

### 3.3 辺

- 辺の同一性は (`kind`, `from`, `to`) の組（graph.md §2）である．比較の前に，baseの辺の `from`・`to` を確定した改名の対応で新IDへ読み替える．
- 根拠（`evidence`）の違いは辺の同一性にも変更の判定にも使わない（§4.3）．

## 4. 変更の判定

### 4.1 ノードの観点（facets）

同じノードの組（IDが同じ，または改名が確定した組）について，次の観点を調べる．

| 観点 | 条件 | 変更として数えるか |
|---|---|---|
| `fingerprint` | 両方の `fingerprint` が `null` でなく，値が異なる | 数える |
| `attributes` | `attributes` が異なる（JSONとして等しくない）．フィンガープリントの入力外の属性（要求の `verification`・`version`，関数の `signature` 等）を含む | 数える |
| `origin` | 信頼区分が異なる | 数える |
| `analysis` | `analysis` または `unknown_reason` が異なる（例: `resolved` → `unknown`） | 数える |
| `fingerprint_unavailable` | どちらかの `fingerprint` が `null`（未計算） | 数えない．未解析の理由になる |
| `analysis_unknown` | どちらかの `analysis` が `unknown` | 数えない．未解析の理由になる |
| `relocated` | `location` の `path` または `anchor` が異なる（`null` との違いを含む） | 数えない（§4.4） |

比較しないもの: `name`（表示用），`location.line_start`/`line_end`（表示用），`note`，`supersedes` の有無そのもの（§3.2で使う）．フィンガープリントを差分の側で計算し直したり正規化し直したりしない．入力の正規化の範囲はフィンガープリントの定義（graph.md §5.2）が持つ（§12のリスク）．

### 4.2 ノードの分類（MUST）

| 分類 | 条件 | 辺の出典（§6） |
|---|---|---|
| `added`（追加） | headだけにある（改名の新IDを除く） | head |
| `removed`（削除） | baseだけにある（改名の旧IDを除く） | base |
| `renamed`（改名） | §3.2で改名が確定した組．中身の変化は観点で併記する | 両方 |
| `changed`（変更） | 同じIDの組で，§4.1の「数える」観点が1つ以上ある | 両方 |
| `unknown`（未解析） | 同じIDの組で，「数える」観点がなく，`fingerprint_unavailable` または `analysis_unknown` がある | 両方 |
| `unchanged`（変更なし） | 同じIDの組で，上のいずれでもない | 両方 |

- `fingerprint: null` は「変化なし」ではない（graph.md §5.2）．他に変化が見えなくても `unchanged` にせず `unknown` にする（fixture `c13`）．これは仕様書 §17.1 の「追加・削除・変更・未解析を区別する」の「未解析」に当たる．
- `changed` と未解析の理由が重なる場合（例: 属性は変わったがフィンガープリントは未計算）は `changed` とし，観点に `fingerprint_unavailable` 等を残す．伝播（E12-02）は観点を見て保守的に扱える．
- 同じIDを別の要素に再利用した場合（コードの名前の再利用は防げない．graph.md §5.3）は，同じノードの `changed` として現れる（fixture `c25`）．差分の側では検出できない限界である（§12）．

### 4.3 辺の分類（MUST）

| 分類 | 条件 |
|---|---|
| `added` | 読み替え後のheadだけにある |
| `removed` | 読み替え後のbaseだけにある |
| `changed` | 両方にあり，`origin` または `analysis`／`unknown_reason` が異なる |
| （出力しない） | 両方にあり，上の違いがない |

- 根拠（`evidence`）だけの違いは変更にしない．根拠の行番号は表示用であり，根拠の追加は関係の意味を変えないためである．辺の根拠経路の表示（E12-02，E11-05）はheadまたはbaseのグラフから直接引く．
- 辺の変化はノードの分類を変えない．例えば遷移の `implements` 先の要求を変えても，遷移のフィンガープリントは requirements 列を含まない（graph.md §3）ため遷移ノードは `unchanged` のままで，辺の追加・削除として現れる（fixture `c20`）．辺の変化からどのノードを見直すかは伝播（E12-02）が決める．
- `unknown` の辺が両方に同じ形である場合は差分に出さない．解析できなかった関係の扱いは，headのグラフを辿る伝播（E12-02）が `unknown` として扱う．差分は「変わったもの」の一覧であり，未解析の関係の一覧ではない．ノードの `unknown` だけを差分に出すのは，そのノードの中身が変わったかどうか自体が分からないためである．

### 4.4 位置だけの変化（移動でモジュールのパスが変わらない）

ファイルを移動してもIDが変わらない場合（`#[path]` 等でRustのパスが同じ，ゴールデン入力列のファイル名の変更で `scenario_id` が同じ等．graph.md §5.3）は，同じノードである．中身が変わらなければ `unchanged` とし，観点 `relocated` を付けて差分に**列挙する**（fixture `c10`）．種は付けない．ファイルパスを出力に含む生成物（要求対応表等）の再生成要否の判断（E13系）に使えるよう，列挙だけを行う．

## 5. 変更の種

`unchanged` 以外のノードに，ノード種別と観点から種（seed）を付ける．種は伝播（E12-02）の入口の分類であり，1つのノードが複数の種を持ち得る．仕様書 §17.1 が挙げる種（要求・型・関数本体・遷移・外部ABI・設定・依存ツール）を全て含む．

| ノード種別 | 種 | 補足 |
|---|---|---|
| Requirement | `requirement` | 要求文の変更はフィンガープリント，検証方法・版の変更は属性として現れる |
| DomainType・Variant・Field | `type` | |
| Function | `function_signature`，`function_body` | 下の規則 |
| Transition | `transition` | |
| Invariant | `invariant` | |
| Port・Adapter | `contract` | 外部との契約とその実現 |
| ABI | `abi` | 外部ABI |
| Config | `config`，`toolchain` | 下の規則．`toolchain` が仕様書の「依存ツール」に当たる |
| Test | `test` | |
| Proof | `proof` | |
| Artifact | `artifact` | |
| BuildTarget | `build` | |

Functionの規則:

- `added`・`removed` は `function_signature` と `function_body` の両方．
- 属性 `signature` が異なる，または `renamed`（呼び出す側から見た名前・パスが変わる）なら `function_signature`．
- `fingerprint`・`fingerprint_unavailable`・`analysis`・`origin` の観点があれば `function_body`．フィンガープリントはシグネチャを含む関数全体のトークン列（graph.md §5.2）であるため，シグネチャが変わったときに本体が変わったかは区別できず，両方を付ける（fixture `c05`）．
- 上のどれにも当たらない（`signature` 以外の属性だけが変わった）場合は保守的に `function_body`．

Configの規則:

- 属性 `toolchain` が異なれば `toolchain`，それ以外の属性（`target`・`features`・`cfg`・`profile` 等）が異なれば `config`．両方なら両方．
- 属性が同じでフィンガープリント等の観点だけが異なる場合は `config`．

辺には種を付けない．辺の追加・削除・変更はそれ自体が伝播の入口であり，その扱いは辺の種類ごとにE12-02が決める．

## 6. 削除・追加・変更で使うグラフの辺（MUST）

仕様書 §17.1「削除ノードは旧グラフ，追加ノードは新グラフ，変更は双方の関連辺を用いる」を次のとおり定める．差分の各ノード要素は `edge_source` にこれを書く．

| ノードの分類 | `edge_source` | 伝播（E12-02）が使う辺 |
|---|---|---|
| `removed` | `base` | **baseのグラフ**の，そのノードに接する辺（入る辺・出る辺）．headにはそのノードがないため，削除で影響を受ける参照元（例: 削除した関数を呼んでいた関数，削除した要求を実現していた遷移）はbaseの辺でしか辿れない |
| `added` | `head` | **headのグラフ**の，そのノードに接する辺 |
| `changed`・`unknown`・`renamed` | `both` | base・headの両方の辺の和．`renamed` ではbaseの辺は旧ID（`base_id`），headの辺は新ID（`head_id`）で引く |
| `unchanged`（`relocated` のみ） | `both` | 種を持たないため伝播の入口にはならない |

- 削除された辺（`removed`）は，両端のノードがheadに残っていてもbaseのグラフの辺である．伝播の根拠経路でこの辺を示すときは，baseのグラフ内容ハッシュ（`base.graph_sha256`）とともに示す．追加された辺はheadのグラフの辺である．
- fixture `c03`（削除．辺は全てbaseにだけある）と `c02`（追加．辺は全てheadにだけある）で確かめる．

## 7. 構成差分

| 状況 | 扱い | fixture |
|---|---|---|
| 構成ID（`configuration`）が異なる | 前提P4を満たさない．`D-CONFIG-MISMATCH` の入力エラー．別の構成どうしの比較（車種差分・ターゲット差分）はbase/headの差分ではなく，v0では扱わない（graph.md §10 の変更候補） | `c17` |
| 構成IDが同じで，Configノードの属性（ターゲット・feature・cfg・プロファイル・ツールチェーン）が異なる | 差分を作る．Configノードは `changed`（種 `config`／`toolchain`），文書全体の `comparability` を `configuration_changed` にする | `c15`，`c16` |
| 構成も抽出器の版も同じ | `comparability` は `comparable` | `c01` ほか |

- `comparability: configuration_changed` は，伝播と再検証計画（E12-02，E12-04）に「構成が変わったため影響集合を拡大し，全検証を推奨する」（仕様書 §17.2）ことを求める合図である．差分の側では他のノードの分類を変えない（構成の違いでどのノードの抽出結果が変わったかは，ノードごとの差分にすでに現れている）．
- 抽出器の版の違い（P3）は構成差分ではなく入力エラーである．抽出器を更新した場合は，base・headの両方を新しい版で作り直してから比べる（E14-03）．
- 解析範囲（`analysis_gaps`）の違いは，(`scope`, `reason`) の組（`scope` は改名の対応で読み替える）の追加・削除として出力する（fixture `c14`）．解析範囲が広がった・狭まったことは，それ自体を伝播の判断材料にする（E12-02）．

## 8. 差分出力の構造

差分の論理構造（`katadrive.semantic-diff` 0.1.0）を次に定める．E12-03はこれを `impact-v0` の一部として取り込み，JSON Schemaを定める．フィールド名と意味を変える場合は本書を改訂する．fixtureの `expected.json` はこの構造の具体例である．

```json
{
  "format": "katadrive.semantic-diff",
  "format_version": "0.1.0",
  "base": {"graph_sha256": "<接頭辞なし16進64桁>", "schema": "katadrive.graph", "schema_version": "0.1.0",
           "configuration": "config:…", "extractors": [{"id": "…", "version": "…"}]},
  "head": { "…": "baseと同じ形" },
  "comparability": "comparable | configuration_changed",
  "nodes": [
    {"class": "added | removed | changed | renamed | unknown | unchanged",
     "kind": "<ノード種別>", "base_id": "<ID または null>", "head_id": "<ID または null>",
     "facets": ["<§4.1の観点>"], "seeds": ["<§5の種>"], "edge_source": "base | head | both",
     "rename": {"id_change": "name | path | name_and_path", "evidence": {"…": "supersedes の根拠"}}}
  ],
  "edges": [
    {"class": "added | removed | changed", "facets": ["origin", "analysis"],
     "base": {"kind": "…", "from": "…", "to": "…"}, "head": {"kind": "…", "from": "…", "to": "…"}}
  ],
  "analysis_gaps": {"added": [{"scope": "…", "reason": "…"}], "removed": []},
  "diagnostics": [{"code": "W-…", "base_id": "…", "head_id": "…", "detail": "…"}],
  "summary": {"nodes": {"added": 0, "removed": 0, "changed": 0, "renamed": 0, "unknown": 0, "unchanged": 0},
              "edges": {"added": 0, "removed": 0, "changed": 0}}
}
```

- `nodes` には `unchanged` 以外の全てのノードと，`relocated` の観点を持つ `unchanged` のノードを列挙する．`summary.nodes.unchanged` は列挙しなかったものを含む `unchanged` の総数である．
- `rename` は `renamed` のときだけ持つ．`edges` の `base`／`head` は存在しない側が `null` である．改名で読み替えた辺は `base` に元のID，`head` に新しいIDを書く．
- グラフはソースのコミットを持たない（graph.md §7.3）．双方のコミット・構成・ツール版は，差分を含む `impact-v0` の文書と `evidence-v0` が記録する（`EVD-01`，E12-03，E14-03）．差分はグラフ内容ハッシュでbase・headのグラフに結び付く．
- 入力エラーのときは差分を作らず，`{"format", "format_version", "error": {"code", "side", "detail"}}` だけを出す．`nodes`・`summary` を持たないため，空の差分と取り違えない．

順序（決定的な出力．MUST）:

| 配列 | 順序 |
|---|---|
| `nodes` | (`head_id`（なければ `base_id`），`base_id`（なければ空文字列）) の昇順 |
| `edges` | 存在する側（headを優先）の (`from`, `kind`, `to`) の昇順 |
| `facets`，`seeds` | 昇順 |
| `analysis_gaps.added`／`removed` | (`scope`, `reason`) の昇順 |
| `diagnostics` | (`code`, `head_id`, `base_id`) の昇順 |

シリアライズはgraph-v0と同じ規則（キー昇順，インデント2，非ASCIIをエスケープしない，末尾改行．graph.md §8）とする．同じ入力から同じバイト列になる（自己テスト `test_output_is_deterministic`）．

エラー・警告のコード:

| コード | 種類 | 内容 |
|---|---|---|
| `D-INVALID-GRAPH` | 入力エラー | P1．どちらか（`side`）が graph-v0 の検査に通らない |
| `D-SCHEMA-MISMATCH` | 入力エラー | P2 |
| `D-EXTRACTOR-MISMATCH` | 入力エラー | P3 |
| `D-CONFIG-MISMATCH` | 入力エラー | P4 |
| `W-SUPERSEDES-UNMATCHED` | 警告 | §3.2．`previous_id` がbaseにない |
| `W-SUPERSEDES-TARGET-EXISTED` | 警告 | §3.2．新IDがbaseにもある |
| `W-SUPERSEDES-MERGE` | 警告 | §3.2．統合（1対多）は改名として確定しない |

## 9. グラフに表れない変化（差分の限界）

次の変化はgraph-v0に表現されないか，表現されても差分で区別できない．差分が空でも「変化なし」ではない（§0）．再検証計画（E12-04）で保守的に扱うよう申し送る．

| 変化 | 差分での見え方 | 申し送り |
|---|---|---|
| 依存crateの版（`Cargo.lock`） | graph-v0に表すノードがない．外部crateへの参照は `external_reference` の `unknown` として現れるだけで，版の変化は現れない | E12-04: `Cargo.lock` の変化を全検証推奨の条件に加えることを検討．E11-07: 依存crateの版をノード・属性で表すかを検討（graph-v0 の0.2候補） |
| フィンガープリントが `null` の要素の中身の変化 | `unknown` として毎回現れる（変化の有無は分からない） | E11-07（コード要素のフィンガープリントの計算） |
| 解析範囲外（`analysis_gaps`）の中身 | 範囲そのものの追加・削除だけが現れる | E12-02（範囲外を経由する影響は `unknown`） |
| 同じIDの再利用 | `changed` として現れ，別の要素への置換とは区別できない（`c25`） | 正本の規則で要求ID・`row_id` は再利用しない．コードの名前はE12-06の評価で偽陰性への影響を確かめる |
| 抽出器が解析しない種類の宣言（定数・静的変数・マクロ定義等．graph-v0のノード種別にない） | それを使う関数のフィンガープリントの変化としてだけ現れる（関数のトークン列に値が直接書かれている場合）．定義が別の場所にあると現れない | §10.2の机上確認の所見．E11-07・graph-v0の0.2候補 |

## 10. 検証

### 10.1 期待差分つきfixture

`testdata/impact/diff-cases/` に，base・headの2つのgraph-v0文書と期待差分（`expected.json`）の組を27件置いた．各ケースの意図と受入条件との対応は同ディレクトリの `README.md` にある．受入条件で求められた各ケースとの対応:

| 受入条件のケース | fixture | 期待される分類 |
|---|---|---|
| 追加 | `c02` | ノード `added`（種 `type`），辺 `added`，辺の出典 `head` |
| 削除 | `c03` | ノード `removed`（種 `test`），辺 `removed`，辺の出典 `base` |
| 変更 | `c04`〜`c07`，`c14`，`c20`，`c21`，`c25` | ノード `changed`（関数本体・シグネチャ・要求・属性だけ・解析状態），辺だけの変化は辺の `removed`／`changed` |
| 改名 | `c08`（移行情報なし），`c09`（あり），`c22`〜`c24`（移行情報が条件を満たさない） | なし: `removed`＋`added`．あり: `renamed`（`id_change: name`）．条件外: 警告＋単独の分類 |
| 移動 | `c10`（モジュールのパスが同じ），`c11`（パスが変わる・移行情報なし），`c12`（あり） | 同じパス: `unchanged`＋`relocated`．なし: `removed`＋`added`．あり: `renamed`（`id_change: path`） |
| 構成差分 | `c15`（feature），`c16`（ツールチェーン），`c17`（構成IDが異なる） | `configuration_changed`（種 `config`／`toolchain`），構成IDの不一致は `D-CONFIG-MISMATCH` |
| 未解析 | `c13`（フィンガープリント未計算），`c14` | `unknown`，解析状態の変化は `changed` |
| 前提条件 | `c18`，`c19`，`c26` | `D-EXTRACTOR-MISMATCH`，`D-INVALID-GRAPH`，PATCHだけの違いは比較できる |

期待差分は生成器 `make_diff_cases.py` の中でケースごとに手で書いた（参照実装を呼ばずに作る）．参照実装の出力と期待差分が一致すること，fixtureのグラフが `c19` のheadを除き graph-v0 の検査に通ること，fixtureが生成器の出力とバイト一致することを自己テストで確かめる．期待差分と参照実装は同じ担当が本書から書いたものであり，独立のレビューはPRのレビューで行う（両者が同じ誤解をしている可能性は残る．§13）．

### 10.2 照明例題のWelcomeモード追加の机上分類（Verification Plan）

Issueの検証計画「照明例題のWelcomeモード追加を机上で差分分類し，定義の漏れがないか確認」を，fixture `c90-t1-welcome-lighting` として行った．baseは照明例題の手書きサンプルグラフ（`testdata/graph/lighting-sample.json`，E11-01）の写し，headはT1の要求差分（`docs/requirements/changes/t1-welcome-mode.md`）を手でグラフに反映したものである．headの作り方: 要求の追加3件と変更2件（文・検証方法はT1文書の表から），遷移の追加22行（T1文書のCSVから．フィンガープリントはgraph.md §3の規則），`Mode::Welcome`・`Event::ReqWelcome` のバリアント（サンプルの既存バリアントと同じく設計時のノード），それらの辺．

結果（`python3 scripts/impact/semantic_diff.py` の出力の要約．2026-12-07）:

| 分類 | 件数 | 内訳 |
|---|---|---|
| `added`（ノード） | 27 | 遷移22（`tr:lighting/T-101`〜`T-122`，種 `transition`），要求3（`LGT-001.3`，`LGT-001.4`，`LGT-003.5`，種 `requirement`），バリアント2（種 `type`） |
| `changed`（ノード） | 2 | `req:LGT-001.1`，`req:LGT-001.2`（観点 `attributes`・`fingerprint`） |
| `unknown`（ノード） | 59 | フィンガープリントが未計算または `analysis: unknown` のノード全て（ドメインの型・バリアント・フィールド・関数，Port・Adapter・ABI，不変条件，BuildTarget） |
| `unchanged`（ノード） | 113 | 既存の遷移69，テスト16，フィンガープリントのある要求27，構成1 |
| `added`（辺） | 131 | `implements` 38，`declares_transition`・`source_state`・`target_state`・`triggered_by` 各22，`refines` 3，`contains` 2 |
| `comparability` | `comparable` | 構成は同じ |

机上確認で分かったこと（定義の漏れの確認）:

1. 追加・変更の種は全てどれかの分類に入り，分類できない変化はなかった（事実: 上の表．全ノードが6分類のどれかに入ることは参照実装の構造による）．
2. 設計時のサンプルでは，型・関数・Port等のフィンガープリントが `null` のため，Welcomeで実際に変わる `Mode`・`Event`・`decide`・入力契約・期限監視契約が `changed` ではなく `unknown` になる．`null` を変化なしにしない規則（§4.2）により見落としにはならないが，T1と無関係な型（`Lux` 等）も同じく `unknown` になり，未解析の件数（59）が多い．実装後にE11-07がフィンガープリントを計算すれば `changed` と `unchanged` に分かれる見込み（推測）．
3. 理由コード `WELCOME_NOT_FROM_OFF` とWelcome輝度（30％の定数）は，サンプルにノードとして現れない．理由コードは遷移の属性としてだけ現れ（追加された遷移の中で見える），定数はgraph-v0のノード種別にない．定数の変化は使う関数のフィンガープリントで間接に現れるだけである（§9に記録）．
4. 不変条件 `inv:lighting/single-mode` の文（「要求モードは常に4つのうち一つだけである」，`lighting.md` §3）は，T1でモードが5つになるのにT1の要求差分に含まれていない（事実: T1文書の §2 に §3 の不変条件の変更がない．2026-12-07に確認）．差分はこれを `unknown`（フィンガープリント未計算）として示すが，「変えるべきなのに変わっていない」ことは差分では検出できない．要求差分の不足の可能性として，T1文書の担当（E06-04）に申し送る（推測: 修正が必要）．
5. 親要求 `req:LGT-001`（「Off/Manual/Auto/Faultを排他的な指令状態として表現」，`docs/planning/requirements.json`）も同じく4状態の文のままで，T1では変わらない．差分では `unchanged` になる．計画の要求の改訂はE00系の担当であり，本Issueでは記録だけを行う．
6. T1で追加されるゴールデンシナリオ（E06-08が `testdata/golden/changes/t1-welcome-mode/` に作る）は，まだ存在しないためheadに含めていない（未確認: シナリオIDとテストノードのID）．含めれば `Test` の `added` になる．

## 11. 移行情報の宣言（申し送り）

`supersedes` をグラフに書く元の宣言の書き方は本書では決めない．差分が必要とするのは，headのグラフのノードに `supersedes: [{previous_id, evidence}]` があることだけである．宣言の候補（コード内の注記，`katadrive` の移行表ファイル等）はE11-06（遷移メタデータ）・E11-07（抽出器）で決める．根拠の `method` には `rename-annotation`（graph.md §7.5）を使う．移行情報は，改名を行うコミットのheadにだけ書けばよい．後のコミットに持ち越された移行情報は `W-SUPERSEDES-UNMATCHED` の警告になるだけで，分類は変わらない．

## 12. リスク・仮定・未確認事項

| 項目 | 内容 | 確認方法 | 担当 |
|---|---|---|---|
| フィンガープリントが敏感すぎる（Issueのリスク） | 差分はフィンガープリントを計算し直さない．正規化の範囲（コメント・空白・書式を除く等）はフィンガープリントの定義が持つ（graph.md §5.2）．差分の側で除外するのは表示用の情報（`name`，行番号，根拠）だけである（§4.1，§4.3）．コード要素のトークン列が無関係な変更（属性マクロの並び替え等）を拾うかは未確認 | 抽出器のテストと，E12-06の評価での誤検出の分析 | E11-07，E12-06 |
| 属性の比較が敏感すぎる | 属性は全てを比べる（§4.1）．抽出器が属性に表示用の値（整形したシグネチャ等）を入れると，書式の変更で `changed` になる．属性は正規化済みの値だけにすることを抽出器に求める（仮定） | 抽出器のテスト | E11-07 |
| 統合（1対多の `supersedes`）を改名にしない | 統合・分割は v0 では削除＋追加として扱う（保守的）．実際の変更でどの程度起きるかは未確認 | E12-06の評価 | E12-06 |
| 根拠だけの違いを変更にしない | 根拠の追加・削除は関係の意味を変えないという仮定．根拠の出所（`declared` の宣言の場所）が変わったことを利用者が知りたい場合は別の出力が要る | 利用者のフィードバック | E12-03 |
| 期待差分の独立性 | 期待差分（生成器）と参照実装は同じ担当が書いた．同じ誤解を共有している可能性がある | PRのレビュー（実装担当と別の担当） | 本PRのレビュー |
| 構成の比較 | 構成IDが違う文書の比較（車種差分）はv0では扱わない | 第2例題の導入時 | graph.md §10の変更候補 |
| GitHub上のCI | `semantic-diff.yml` は2026-12-07時点でランナーが割り当てられず未実行．同じコマンドをローカルで実行した | ランナーが利用可能になった後の実行結果 | E00系 |

## 13. 後続Issueへの申し送り

| Issue | 申し送り |
|---|---|
| E12-02（伝播規則） | 入口はノードの種（§5）と辺の追加・削除・変更（§4.3）．使う辺は `edge_source`（§6）．`unknown` のノードと `comparability: configuration_changed` は保守的に扱う．解析範囲の差分（§7） |
| E12-03（エンジン） | §2〜§8を実装し，`testdata/impact/diff-cases/` の全ケースの期待差分と一致させる（`expected.json` は本書の構造の具体例．`impact-v0` に取り込むときにフィールドを変えるなら本書を改訂する）．入力エラーで差分を出さない |
| E12-04（再検証計画） | `D-*` の入力エラーを無影響として扱わない．§9のグラフに表れない変化（`Cargo.lock` 等）を全検証推奨の条件に含めるか |
| E14-03（CLI統合） | P3・P4を満たすようにbase/headを同じ抽出器の版・同じ構成で作り直す．コミットは `impact-v0`・`evidence-v0` に記録する |
| E11-06，E11-07 | `supersedes` の元になる宣言の書き方（§11）．コード要素のフィンガープリントと属性の正規化（§12）．定数・依存crateの版の表現（§9） |
| E06-04 | T1の要求差分が不変条件「要求モードは常に4つのうち一つだけである」（`lighting.md` §3）を変更していない（§10.2の4） |
| E12-06（評価） | 統合の扱い，IDの再利用，未解析の件数が評価に与える影響 |

## 14. 検査の実行

```sh
python3 -m pip install --require-hashes --no-deps -r scripts/graph/requirements.txt   # graph-v0の検査器の依存（版とハッシュを固定）
python3 scripts/impact/semantic_diff.py --check-cases                                # 全fixtureの期待差分との比較
python3 -m unittest discover -s scripts/impact -p 'test_*.py' -v                     # 自己テスト（正例・負例・受入条件の規則）
python3 scripts/impact/semantic_diff.py BASE.json HEAD.json                          # 任意の2文書の差分（入力エラーは終了コード2）
python3 scripts/impact/make_diff_cases.py                                            # fixtureの再生成
```

## 変更履歴

| 日付 | 版 | 内容 |
|---|---|---|
| 2026-12-07 | 0.1.0 | 初版（E12-01） |

## 参考

- KataDrive仕様書 v0.2 §4（`IMP-01`，`IMP-02`），§17.1〜§17.3（`docs/katadrive_agent_spec_v0.2.md`）
- [`graph.md`](graph.md)（graph-v0，E11-01），[ADR-0007](../adr/0007-engineering-toolchain-architecture.md)，[ADR-0011](../adr/0011-graph-extraction.md)
- [`docs/requirements/changes/t1-welcome-mode.md`](../requirements/changes/t1-welcome-mode.md)（T1の要求差分，E06-04）
- 外部資料: 本Issueでは新たな外部調査を行っていない．
