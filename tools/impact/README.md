# kd-impact — 変更影響分析エンジン

状態: 初版（2026-12-08）．Issue E12-03（#101）の成果物．要求ID: `IMP-01`，`EVD-01`（関連: `IMP-02`，`GRF-01`，`GRF-02`）．

base・headの2つのグラフ（graph-v0）を入力とし，意味的差分（E12-01，[`semantic-diff.md`](../../docs/architecture/semantic-diff.md)）を計算し，影響伝播規則（E12-02，[`impact-propagation.md`](../../docs/architecture/impact-propagation.md) 0.1.1）を適用して，影響ノード・分類（`seed`／`direct`／`transitive`／`unknown`）・根拠経路・関連要求・テスト/証明・ABI影響・外部契約影響・再生成候補・解析不能箇所・全検証推奨の条件を1つのJSON文書（`impact-v0`，[`docs/schemas/impact-v0.schema.json`](../../docs/schemas/impact-v0.schema.json)）に出力する．配置はADR-0005 §2のC5（`tools/impact/`，`kd-impact`，`layer = "host-tool"`，`target = "host"`）に従い，依存はIR core（`kd-graph`）だけである（[`toolchain-dataflow.md`](../../docs/architecture/toolchain-dataflow.md) C-03）．

範囲外（Issueの Non-goals）: Gitのリビジョンからのグラフの再構築（`katadrive impact` のCLI統合，E14-03），再検証計画の整形（E12-04）．本ツールはグラフ2つとコミットIDを引数で受け取るだけで，Gitを読まない．

影響は「見直し・再検証が必要になり得る」ことを表す．影響集合に入らなかったことは無影響の証明ではない（仕様書 §17.1，出力の `limitations` F6）．

## 1. 構成

| ファイル | 内容 |
|---|---|
| `src/diff.rs` | 意味的差分（semantic-diff.md §2〜§8）．前提条件P1〜P4，同一性と改名，観点・分類・種，辺と解析範囲の差分．出力は `katadrive.semantic-diff` 0.1.0 |
| `src/propagate.rs` | 影響伝播（impact-propagation.md §2〜§9）．base（改名を読み替えたもの）とheadの和のグラフ，展開モード，辺種別×向きの規則，上書き（K-TERM・K-ABI・K-UNK），入口（ノード・辺・解析範囲・構成），分類，主経路の選択 |
| `src/lib.rs` | `analyze(base, head, commits)` と `impact-v0` 文書の組み立て |
| `src/main.rs` | コマンド `kd-impact`（§2） |
| `scripts/make_engine_inputs.py` | `testdata/impact/engine-cases/` の入力グラフと `cases.json` の生成器 |
| `scripts/check_impact.py` | `impact-v0` の検査器（JSON Schemaと，スキーマで表せない規則．§6） |
| `scripts/test_check_impact.py` | 検査器の自己テスト（正例と負例） |
| `check.sh` | fixtureの期待出力との比較・2つの作業ディレクトリと2つの実行順でのバイト比較・スキーマ検査（CI `impact-engine.yml` と同じコマンド） |
| `tests/` | 結合テスト（§5） |

## 2. コマンド

```sh
cargo run -p kd-impact -- analyze --base BASE.json --head HEAD.json \
    --base-commit <40または64桁の16進> --head-commit <同> [-o OUTPUT]
cargo run -p kd-impact -- diff BASE.json HEAD.json [-o OUTPUT]   # 意味的差分だけ
```

- 終了コード: 0 = 文書を作成した（影響・`unknown` の有無によらない）．2 = 入力エラー（`status: input_error` の文書は書く．F1），または引数・入出力の誤り（何も書かない）．
- コミットIDは引数の値をそのまま記録する．グラフがそのコミットから作られたことは本ツールでは確かめない（E14-03がGitから両方のグラフを作る）．
- コマンド名 `kd-impact` は内部用である．利用者向けの `katadrive impact` はE14-03で作る（[`docs/cli/contract.md`](../../docs/cli/contract.md) §3.3）．

## 3. 出力（impact-v0）

キー昇順・インデント2・末尾改行（graph.md §8と同じ）で書く．主な項目:

| 項目 | 内容 |
|---|---|
| `schema`，`schema_version` | `katadrive.impact`，`0.1.0` |
| `status` | `computed` または `input_error` |
| `generator` | `kd-impact` の版と，実装した規則の版（`semantic_diff` 0.1.0，`propagation` 0.1.1） |
| `base`，`head` | `commit`（引数），`graph_sha256`（入力バイト列のSHA-256．正規形のグラフではgraph.md §8のグラフ内容ハッシュと同じ），`schema`・`schema_version`（グラフスキーマの版），`configuration`（構成ID）と `configuration_attributes`（そのConfigノードの属性: ターゲット・feature・cfg・プロファイル・ツールチェーン），`extractors`（抽出器のID・名前・版）．`EVD-01` の「新旧コミット・設定・ツール版・入力ハッシュ」に当たる |
| `diff` | 意味的差分（semantic-diff.md §8の構造そのまま．入力エラーではエラー文書） |
| `impact.summary` | 分類ごとの件数，`total`（`unknown` を含む総数．§6.4の4），`graph_nodes`（和のグラフのノード数），`not_reached` |
| `impact.nodes[]` | 影響集合の全ノード（ID昇順）．`classification`，`depth`（主経路の辺の数），`modes`（到達したモード），`roles`（`changed`／`affected`／`related`／`build`／`revalidate`／`coverage`／`regenerate`），`unknown_reasons`，`present_in`（base／head／both），`path`（主経路） |
| `impact.nodes[].path` | `seed`（`node`／`edge`／`gap`／`configuration`）と `hops[]`（辺の安定ID，`direction`，`graph`，`origin`，`analysis`，`unknown_reason`，適用した規則ID `rule`，到達先のモード `mode`）．impact-propagation.md §9の形 |
| `impact.related_requirements` | 影響集合のRequirement・Invariant |
| `impact.tests_and_proofs` | `reached`（影響集合のTest・Proof）と `full_revalidation_additions`（全検証推奨のときだけ，headのグラフにある残りのTest・Proof．§6.5で区別して出す） |
| `impact.abi_impacts`，`impact.ffi_edges` | X1・X5（影響集合のABIノード．入口かどうか），X3（辿った `ffi`／`foreign_language` の `unknown` 辺） |
| `impact.contract_impacts` | X4（影響集合のPort・Adapter） |
| `impact.regeneration_candidates` | 影響集合のArtifact |
| `impact.unanalyzed` | `unknown` に分類したノード，辿った `unknown` の辺，両グラフの解析範囲 |
| `full_revalidation` | 全検証推奨の有無と，成り立った条件F1〜F5（§6.5） |
| `limitations` | F6（グラフに表れない変化は検出しない．常に出す） |

## 4. 規則の実装

impact-propagation.md の規則を次のとおり実装した．規則の文が実装の選択を残していた点は「選択」に書く（いずれも規則の文の範囲内での選択であり，規則を変えていない）．

| 規則 | 実装 |
|---|---|
| §2.2 和のグラフ | baseの辺を確定した改名で読み替え，headの辺と (`kind`, `from`, `to`) で合わせる．出典は `base`／`head`／`both`．ノード・辺の `unknown` はどちらかで `unknown` なら `unknown`（理由はheadを優先），辺の `origin` はどちらかで `inferred` なら `inferred`．自己ループは使わない |
| §3.1・§3.2 伝播表 | `reverse_rule`・`forward_rule`（`src/propagate.rs`）．モードごとの適用は§3.2の表のとおり．`unknown` 辺は全モードで両方向に `E-UNK`（U2） |
| §3.3 上書き | 到達のたびに K-UNK（未解析・解析範囲内）＞ K-ABI ＞ K-TERM の順で適用 |
| §3.4 辺の入口 | 辺の変化ごとに，`to` が変わったものとして逆方向の規則を1回，`from` を `S` として順方向の規則を1回適用し，両端を深さ1で到達させる．`unknown`（どちらかのグラフ），または `analysis` の観点を持つ `changed` の辺は両端を `E-UNK`（`S`） |
| §5 分類 | 状態（ノード，モード）の上で幅優先探索を2回行う．(1) 確かな探索: 未解析・解析範囲内でない入口（C0），解決済みの辺の入口，位置だけの変化から，解決済みで `inferred` でない辺だけを辿り，未解析・解析範囲内のノードからは展開しない．(2) 全ての探索: 全ての入口と全ての規則．(1) で届いたノードは深さ1なら `direct`，2以上なら `transitive`，(2) だけで届いたノードは `unknown`．C0の入口は `seed` |
| §6.1〜§6.3 拡大 | U1（未解析・`unknown` の差分の入口），G2（差分に入口があれば解析範囲内の全ノード），G3（解析範囲の増減のスコープ），CF1（構成変更で全ノード）を不確かな入口として加える |
| §6.4 非縮小性 | `unknown` は停止条件にない（展開は訪問集合だけで止まる）．プロパティテストで確かめた（§5） |
| §6.5 全検証推奨 | F1（入力エラー），F2，F3，F4（`unknown` が1件以上），F5（ABIが影響集合にある）．F6は `limitations` |
| §7 ABI・外部契約 | X1・X5は `abi_impacts`，X3は `ffi_edges`，X4は `contract_impacts` |
| §8 停止 | 訪問集合（状態ごとに1回だけ展開）．深さ・件数の上限なし |
| §9 主経路 | 分類が最も確かな経路のうち辺の数が最少のもの．同じ長さなら（入口の順序，各段の辺の安定IDの列）の辞書順で最小（さらに同じなら向き・モード・規則の順）．入口の順序は `diff.nodes` の順，`diff.edges` の順，解析範囲（G3，G2），構成（CF1）の順 |

選択（規則の文が決めていなかった点）:

- **入口の種類**: G2・G3・CF1の入口は根拠経路の `seed` で `gap`（`node` に入口のノード，`scope`・`reason`・`change`）または `configuration`（`node`）とした．これにより全ての主経路が「入口のノードから辺をつないで到達先に至る」形で検査できる．
- **CF1・G2の入口のモード**: §3.3の上書きを適用する（解析範囲内のノードは `S`，Test・Proof・Artifactは `T`）．
- **役割 `changed`**: 差分の分類が `added`・`removed`・`changed`・`renamed` の入口だけに付ける．差分の `unknown`（変わったかどうか分からない）の入口には付けず，`affected` とする．
- **`unknown_reasons`**: そのノードに届く全ての経路のうち不確かな段が持つ理由の和（不動点で計算．循環を経由する経路を含む）．値は `unknown_reason` の値と `configuration_changed`，`analysis_gap`，`inferred_edge` に加え，フィンガープリントが未計算で差分の分類が `unknown` の入口を表す `fingerprint_unavailable` を使う（§9はSHOULDで値の集合を列挙しており，`fingerprint_unavailable` は本実装の追加である）．確かな経路だけで届くノードでは空である．
- **位置だけの変化**（§4.1）: 内部のモード `L` で `E-GEN-R` だけを適用し，そのノード自体は影響集合に入れない．`L` は出力に現れない．
- **辺の入口の自己ループ**: 使わない（§2.2）．差分の `edges` には残る．

## 5. テスト

| テスト | 内容 |
|---|---|
| `tests/diff_cases.rs` | E12-01の27件のfixture全てで，差分が `expected.json` とバイト一致する．入力エラー3件が空の差分ではなくエラーになる |
| `tests/engine_cases.rs` | `testdata/impact/engine-cases/` の37件で，出力が期待出力とバイト一致し，2回の実行で一致する．手で書いた期待値（`expectations.json`: 分類ごとの件数，ノードごとの分類，主経路の規則の列，条件F1〜F5，ABI・外部契約・再生成候補・FFI辺）を満たす．全ての影響ノードの主経路がつながっていて到達先で終わる．双方のコミット・構成・版が記録される |
| `tests/properties.rs` | §6.4の非縮小性: 小さいグラフのケース（20ノード以下）で，解決済みの辺を1本ずつ `unknown` にする（628通り），ノードを1つずつ未解析にする（439通り），ノードを1つずつ解析範囲に入れる（426通り）変更を加えても影響集合が縮小しない（差分の要素が消える変更は「同じ差分」でないため除く）．入力グラフを作る順序に出力が依存しない．入力エラーが空の影響にならない |
| `scripts/test_check_impact.py` | 検査器が保存済みの出力を通し，13種類の壊した出力（コミットの欠落，経路の欠落・断絶，グラフにない辺，深さの不一致，`unknown` を数えない総数，F4の欠落等）を拒否する |

## 6. 検査（`check.sh`，CI `impact-engine.yml`）

```sh
python3 -m pip install --require-hashes --no-deps -r scripts/graph/requirements.txt   # jsonschema 等（版とハッシュを固定）
tools/impact/check.sh             # 期待出力との比較・決定性・スキーマ・経路の検査
tools/impact/check.sh --update    # エンジンを変えたときに期待出力を書き直す（差分をレビューする）
python3 tools/impact/scripts/make_engine_inputs.py   # 入力グラフの再生成
```

`check_impact.py` がスキーマの外で検査する規則: 正規シリアライズ，ノードIDの昇順と一意性，件数の整合（`total` は `unknown` を含む），全ての影響ノードに主経路があり，長さが `depth` と等しく，入口のノード（または入口の辺）から始まり，つながった辺を辿って到達先で終わること，各段の辺がその出典のグラフ（baseは改名を読み替えたもの）に存在すること，`seed` は深さ0・`direct` は1・`transitive` は2以上，`unanalyzed.nodes` と `unknown` のノード・`abi_impacts` とABIノードの一致，F1・F4・F5の成否の整合，入力グラフのSHA-256との一致．

## 7. 決定性

同じ入力から同じバイト列を出す（`IMP-01`）．内部の集合・写像は `BTreeMap`・`BTreeSet` と，安定IDで整列した配列だけを使い，ハッシュマップの反復順に依存しない．時刻・環境変数・パスを読まず，出力に書かない．`check.sh` は2つの作業ディレクトリ・2つの実行順で出力がバイト一致し，作業ディレクトリ・リポジトリのパス・`$HOME`・`$USER`・時刻を含まないことを確かめる．

## 8. 未確認事項・リスク

- 期待出力（`expected/`）はエンジンが作り，レビューしたものである．独立性のある確認は (1) E12-02が別の使い捨てスクリプトで数えたT1・T2・S1〜S9の件数と種別ごとの内訳（impact-propagation.md §11）との一致と，(2) 手で書いた `expectations.json` である．どちらも規則の文の同じ解釈を共有し得る（Issueのリスク「fixtureが実装者自身の理解を写すだけになる」）．独立の正解集合との比較はE12-05・E12-06が行う．
- 規則が保守的すぎる（impact-propagation.md §13）: T1・T2の照明例題ではグラフのほぼ全体（201中198，174中171）が影響集合に入り，その大半が `unknown` である．精度はE12-06で測る．
- 大きなグラフでの性能は測っていない．T1（201ノード）は開発機（macOS arm64）のデバッグビルドで約0.3秒だった（`time` で1回測った値．計測の手順を定めた測定ではない）．計算量は状態数（ノード数×モード数7）と辺の数に比例する見込み（§8の議論からの推測）．
- `evidence-v0` の証跡レコードは本ツールでは作らない．`impact-v0` の `base`・`head`・`generator` を `evidence-v0` に写すのはCLI統合（E14-03）である．
- `docs/architecture/toolchain-dataflow.md` §7の表は `impact-v0` のスキーマを「未作成」としている．同文書の更新は担当Issue（E04-06の後続）に委ね，本PRでは変更していない．
