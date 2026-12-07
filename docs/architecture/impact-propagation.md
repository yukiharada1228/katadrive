# 影響伝播規則 v0（辺種別ごと・direct/transitive/unknown）

状態: 0.1.1（2026-12-08．初版 2026-12-07）．Issue E12-02（#94）の成果物．要求ID: `IMP-01`，`IMP-02`（関連: `GRF-01`，`GRF-02`，`EVD-01`）．

本書は，意味的差分（E12-01，[`semantic-diff.md`](semantic-diff.md)）が出した変化を入口として，graph-v0（E11-01，[`graph.md`](graph.md)）の辺を**どの向きに・どこまで**辿って影響先を決めるか，到達したノードを `direct`／`transitive`／`unknown` のどれに分類するか，解析できない部分に当たったときに影響集合をどう広げるかを定める．規則の実装（`tools/impact/`）と `impact-v0` のJSON SchemaはE12-03，再検証計画の生成と出力上のフォールバックはE12-04，精度の評価はE12-06が担当する．

上位の判断: 仕様書 §17.1（「影響の伝播規則は辺の種類ごとに定義する」「検出できなかったことを無影響の証明として扱わない」），§17.2（「解析範囲外や構成変更があれば影響集合を拡大し，全検証を推奨する」），§17.3（`IMP-02` の負例: 不明な依存・壊れたグラフ・FFI変更），[`graph.md`](graph.md) §4（辺の向き），§6（循環と探索），§7（信頼区分・解析状態・解析範囲），[`semantic-diff.md`](semantic-diff.md) §5（種），§6（使う辺），§7（構成差分），§9（グラフに表れない変化），§13（本Issueへの申し送り）．

## 0. 読み方

- 「事実」は本リポジトリの文書・ファイル・実行結果で確かめたこと，「推測」は根拠からの判断，「未確認」は確かめていないことを表す．
- 「MUST」は伝播を実装する側（E12-03）が守る規則である．規則にはIDを付け（`E-…`，`K-…`，`U-…` 等），根拠経路（§9）の各段に適用した規則のIDを書く．
- 本書は規則の定義であり，実装ではない．§11の適用例は規則を手で当てはめた結果である（件数の数え上げの確認方法は§11.1）．
- 影響は「見直し・再検証が必要になり得る」ことを表し，「必ず変更が必要」「要求を満たさなくなった」ことを表さない．影響集合に入らなかったことは無影響の証明ではない（仕様書 §17.1）．本書の規則は確率的・学習ベースの推定を使わない（Non-goal）．

## 1. 範囲

| 本書で決める | 本書で決めない（担当） |
|---|---|
| 辺種別×向きの伝播表（§3），変更種別ごとの入口の扱い（§4） | 差分の分類・種の付け方（E12-01，決定済み） |
| `direct`／`transitive`／`unknown` の分類規則（§5） | `impact-v0` のJSON Schema，フィールド名の確定，コミットの記録（E12-03，E14-03） |
| unknown辺・未解析ノード・解析範囲外・構成変更時の拡大規則と，全検証推奨の条件（§6） | 再検証計画の形式，CIの検証を省略しないことの出力上の明示，終了コード（E12-04，E14-01） |
| FFI/ABIノードと外部契約の報告規則（§7） | C ABIの契約そのもの（E16-01，ADR-0014） |
| 伝播の停止条件（§8），根拠経路の表現（§9） | 根拠の人向け表示（E11-05） |
| 開発用タスクT1・T2と合成例への手での適用（§11） | 評価用タスク（T3・T4・T6・T7）への適用と精度の測定（E12-05，E12-06）．本書では使わない |

Non-goals（Issueより）: 実装（E12-03），確率的・学習ベースの影響推定．

## 2. モデル

### 2.1 入口（種）

伝播の入口は，意味的差分の出力（`katadrive.semantic-diff` 0.1.0，semantic-diff.md §8）の次の要素である．

| 入口 | 差分の要素 | 本書の扱い |
|---|---|---|
| ノードの入口 | `nodes[]` のうち `seeds` が空でないもの（`added`・`removed`・`changed`・`renamed`・`unknown`） | §4.1 |
| 辺の入口 | `edges[]`（`added`・`removed`・`changed`） | §3.4 |
| 解析範囲の入口 | `analysis_gaps.added`／`removed` | §6.2 |
| 構成の入口 | `comparability: configuration_changed`，種 `config`／`toolchain` | §6.3 |
| 位置だけの変化 | `unchanged` で観点 `relocated` だけを持つノード | §4.1（生成物の再生成候補だけを求める） |

差分が入力エラー（`D-*`）のときは伝播を行わず，影響を「なし」にもしない（§6.5 F1）．

### 2.2 伝播に使うグラフ（MUST）

- 伝播は，baseのグラフ（確定した改名を新IDへ読み替えたもの）とheadのグラフの**辺の和集合**の上で行う．各辺に出典（`base`／`head`／`both`）を付け，根拠経路に書く（§9）．
- 入口のノードでは，これは semantic-diff.md §6 の `edge_source` と一致する（削除ノードはbaseの辺だけを持ち，追加ノードはheadの辺だけを持つため）．入口より先でも和集合を使うのは，baseにだけある関係（削除された参照）を落とさないためである（保守的．精度への影響はE12-06で測る）．
- ノードの性質は和集合で決める: `analysis` がどちらかのグラフで `unknown` なら未解析ノードとして扱う．辺の `analysis` も同じ．辺の `origin` は，どちらかで `inferred` なら `inferred` とする．
- 自己ループ（`depends_on` の再帰）は伝播に使わない（同じノードに戻るだけで影響集合を変えないため）．

### 2.3 展開モード

到達したノードを「どの規則でさらに展開するか」をモードで表す．モードは到達の理由で決まり，同じノードに別のモードで届いた場合は規則の和で展開する（§8 ST1）．

| モード | 意味 | 適用する規則（§3.1のID） | 出力上の役割（§10） |
|---|---|---|---|
| `S`（入口相当） | 入口のノード，および中身・辺が信用できないため入口と同じに扱うノード（§3.3，§6） | 全ての逆方向規則，全ての順方向規則，`E-UNK` | `changed`（入口），その他は到達理由の役割 |
| `A`（影響） | 依存先が変わったため，見直しが必要になり得るノード | 全ての逆方向規則，`E-IMP-F`，`E-REF-F`，`E-DTR-F`，`E-BND-F`，`E-UNK` | `affected` |
| `P`（親要求） | 詳細化した子要求が変わったため，意味が変わり得る親要求 | `A` から `E-REF-R` を除いたもの | `related` |
| `R`（関連） | 実現する要素が変わった要求・不変条件，宣言した関数が変わった遷移など．自身は変わっていないが，検証をやり直す対象 | `E-VER-R`，`E-GEN-R`，`E-IMP-F`，`E-REF-F`（結果は `R`），`E-UNK` | `related` |
| `B`（ビルド単位） | 中身が変わったBuildTarget | `E-DEP-R1`〜`R3`，`E-GEN-R`，`E-UNK` | `build` |
| `T`（終端） | テスト・証明（再実行対象），生成物（再生成候補），検証対象の変化を受けた要素 | `E-GEN-R`，`E-UNK` | `revalidate`／`regenerate`／`coverage` |

モードの間には包含関係がある: `T` ⊂ `R` ⊂ `P` ⊂ `A` ⊂ `S`，`B` ⊂ `A`（`R` の `E-REF-F` は結果を `R` に留めるが，到達するノードの集合は `P` の同じ規則と同じである）．この包含関係を§6.4の非縮小性の根拠に使う．

## 3. 伝播表

### 3.1 辺種別×向き（MUST）

graph-v0の辺は「参照する側（`from`）→ 参照される側（`to`）」を向く（graph.md §4）．**逆方向**は「`to` が変わった（または影響を受けた）ので `from` を見直す」，**順方向**は「`from` が変わったので `to` に影響する」を表す．全11種の辺について両方向を定める．

| 辺種別 | 逆方向（`to` → `from`） | 順方向（`from` → `to`） | 理由 |
|---|---|---|---|
| `contains` | `E-CON-R1`: 子がVariant・Fieldなら親（DomainType・Variant）を `A`．`E-CON-R2`: 親がBuildTargetなら親を `B`．`E-CON-R0`: それ以外（メソッドのFunction → DomainType）は伝播しない | `E-CON-F1`: BuildTargetが `S` のときだけ，含まれる全ノードを `A`．それ以外は伝播しない | バリアント・フィールドの増減は型の形（網羅的な分岐・構築）を変える．メソッドの呼出し元は自身の `depends_on` で届くため型を経由しない．パッケージ単位の変化（`build` の種・構成）は中身の全てに及ぶ |
| `depends_on` | `E-DEP-R1`: `to` がConfigなら `from` を `S`．`E-DEP-R2`: `from` がBuildTargetなら `B`．`E-DEP-R3`: それ以外は `from` を `A` | 伝播しない | 使う側は使われる側の変化を受ける．使う側が変わっても使われる側は変わらない |
| `refines` | `E-REF-R`: 親要求の変化で子要求を `A` | `E-REF-F`: 子要求の変化で親要求を `P`（起点が `R` のときは `R`） | 親の意味の変化は詳細化を無効にし得る．子の変化（追加・削除・本文の変更）は親の意味と分解の完全性を変え得る |
| `implements` | `E-IMP-R`: 要求・不変条件の変化で実現する要素を `A` | `E-IMP-F`: 実現する要素の変化で要求・不変条件を `R` | 要求が変われば実現を見直す．実現が変われば，その要求の検証をやり直す（要求の文は変わらないため，他の実現要素までは広げない） |
| `verifies` | `E-VER-R`: 検証対象の変化・影響でテスト・証明を `T`（再実行） | `E-VER-F`: テスト・証明が `S` のとき，検証対象を `T`（`coverage`: 検証の対応が変わった） | テストは検証対象の変化で再実行が必要．テストの変更・削除は対象の検証状態（対応表）を変えるが，対象の振る舞いは変えない |
| `declares_transition` | `E-DTR-R`: 遷移の変化で宣言した関数を `A` | `E-DTR-F`: 関数が `S`・`A`（`P` を含む）のとき，宣言した遷移を `R` | 遷移表の行が変われば実装する関数を見直す．関数が変わった，または呼出し先・使う型の変化で影響を受けた場合，その関数が実行する遷移の検証をやり直す |
| `source_state` | `E-STA-R`: 状態（Variant）の変化で遷移を `A` | 伝播しない | 遷移は状態を前提にする．遷移の追加・変更は状態の定義を変えない |
| `target_state` | `E-STA-R`（同上） | 伝播しない | 同上 |
| `triggered_by` | `E-STA-R`（同上．Variantはイベント） | 伝播しない | 同上 |
| `binds` | `E-BND-R`: 契約・関数・型の変化で，それに接続するAdapter・ABIを `A`（ABIは§3.3で `S`） | `E-BND-F`: `from` が `S`・`A`（`P` を含む）のとき，ABIからなら接続先を `A`，Adapterからなら接続先を `R` | 契約が変われば実現を見直す．ABIの変化は境界の内側の関数・型の変更を要し得る．Adapterの変化，または依存先の変化でAdapterが影響を受けたことは，契約への適合の確認を要する |
| `generated_from` | `E-GEN-R`: 入力の変化・影響で生成物を `T`（再生成候補） | 伝播しない | 生成物は入力から決まる．生成物を手で変えても入力は変わらない（陳腐化の検査はE13系） |
| （全種別の `unknown` 辺） | `E-UNK`: どのモードからでも両方向に辿り，到達先を `S`，分類を `unknown` とする（§6.1 U2） | （同左） | 関係の種類・向きを確定できないため，向きの規則で絞らない |

- 表の「伝播しない」は，その向きの関係が変化を運ばないという判断である．ただし，その辺が `unknown` なら `E-UNK` が優先する．
- `inferred` の辺（`depends_on` だけに現れる）は種別の規則どおりに辿るが，到達先以降の分類を `unknown` にする（§5 C4）．

### 3.2 モードごとに適用する規則（MUST）

| 規則 | `S` | `A` | `P` | `R` | `B` | `T` |
|---|---|---|---|---|---|---|
| `E-CON-R1`，`E-CON-R2` | ○ | ○ | ○ | － | － | － |
| `E-CON-F1` | ○（BuildTargetのみ） | － | － | － | － | － |
| `E-DEP-R1`〜`R3` | ○ | ○ | ○ | － | ○ | － |
| `E-REF-R` | ○ | ○ | － | － | － | － |
| `E-REF-F` | ○（→`P`） | ○（→`P`） | ○（→`P`） | ○（→`R`） | － | － |
| `E-IMP-R` | ○ | ○ | ○ | － | － | － |
| `E-IMP-F` | ○ | ○ | ○ | ○ | － | － |
| `E-VER-R` | ○ | ○ | ○ | ○ | － | － |
| `E-VER-F` | ○ | － | － | － | － | － |
| `E-DTR-R` | ○ | ○ | ○ | － | － | － |
| `E-DTR-F` | ○ | ○ | ○ | － | － | － |
| `E-STA-R` | ○ | ○ | ○ | － | － | － |
| `E-BND-R` | ○ | ○ | ○ | － | － | － |
| `E-BND-F` | ○ | ○ | ○ | － | － | － |
| `E-GEN-R` | ○ | ○ | ○ | ○ | ○ | ○ |
| `E-UNK` | ○ | ○ | ○ | ○ | ○ | ○ |

`A` が順方向の `E-IMP-F`・`E-REF-F`・`E-DTR-F`・`E-BND-F` を持つのは，見直しが必要になり得る要素が実現する要求，実行する遷移，適合すべき契約は，検証をやり直す対象になるためである．影響の理由は直接の変化と同じく「要素の振る舞いが変わり得る」ことであり，`E-IMP-F` で要求に広げるなら，同じ理由で遷移（`E-DTR-F`）と契約（`E-BND-F`）にも広げる．

- `E-DTR-F`: 呼出し先の関数や使う型の変化で影響を受けた関数（`A`）は，宣言した遷移の振る舞いを変え得る．`A` がこれを持たないと，呼出し先の変化から遷移とその要求に届かない（§11.2 S9．0.1.0では偽陰性だった）．
- `E-BND-F`: 依存先の変化で影響を受けたAdapter（`A`）から，接続先のPortを `R`（契約への適合の確認）にする．ABIは到達すれば `S` になる（K-ABI）ため，`A` のABIは生じない．到達先は `R` であり，Portの利用者（Portに `depends_on` する要素）へは広げない（`R` は `E-DEP-R*` を持たない．Portの契約自体は変わっていないため）．
- `E-VER-F` だけは `S` に限る．テスト・証明は到達すれば `T` になり（K-TERM），`A` にならないためである（`A` に持たせても到達する集合は変わらない）．

`P` は `A` から `E-REF-R` を除いたものであり，`E-DTR-F`・`E-BND-F` も持つ（`P` は要求にだけ付き，要求から `declares_transition`・`binds` の辺は出ないため，結果は変わらない）．

### 3.3 到達したノードの種別・状態による上書き（MUST）

辺の規則が決めたモードを，到達したノードの種別と状態で次のとおり上書きする．複数当たる場合は下の行を優先する．上書きは到達の経路を問わず適用する．`unknown` の辺（U2）や辺の入口（§3.4）で到達した場合も，規則が決めた `S` をこの表で上書きする（例: `unknown` の辺で到達した，入口でない解決済みのTestは `T` になり，`E-VER-F` を適用しない．未解析のTestはK-UNKで `S` のまま）．

| ID | 条件 | モード | 理由 |
|---|---|---|---|
| `K-TERM` | 入口でないTest・Proof・Artifact | `T` | テスト・証明は再実行，生成物は再生成の対象であり，他の要素はそれらに依存しない（`generated_from` を除く） |
| `K-ABI` | ABI（入口か否かを問わない） | `S` | 境界の向こう側の利用者・実装はグラフの外にある（§7） |
| `K-UNK` | 未解析のノード（`analysis: unknown`），または解析範囲（`analysis_gaps` の `scope` とその `contains` の子孫）にあるノード | `S`．このノードより先の分類は `unknown`（§5 C3） | 欠けている辺があり得るため，種別ごとの絞り込みを信用しない（graph.md §7.2） |

### 3.4 辺の変化を入口とする規則（MUST）

差分の `edges[]` の各要素（辺 `F -K-> T`）は，次のとおり両端を入口にする．追加された辺はheadの辺，削除された辺はbaseの辺として根拠経路に書く（semantic-diff.md §6）．

| 辺の変化 | `from`（`F`） | `to`（`T`） | 分類 |
|---|---|---|---|
| `added`・`removed`（解決済みの辺） | `T` が変わったものとして `K` の逆方向規則を1回適用したモード（`depends_on` なら `A` 等） | `F` が `S` であるものとして `K` の順方向規則を1回適用したモード．順方向が「伝播しない」種別では対象外 | 深さ1（`direct`） |
| `changed`（`origin` だけが変わった） | 同上 | 同上 | 同上 |
| `changed`（`analysis`／`unknown_reason` が変わった），またはどちらかのグラフで `unknown` の辺 | `S` | `S` | `unknown`（§6.1 U2） |

辺種別ごとの例: `implements` の削除（fixture `c20`）は `from` を `A`（`E-IMP-R` を1回），`to` の要求を `R`（`E-IMP-F` を1回）にする．`depends_on` の追加は `from` を `A` にし，`to` には及ばない．`contains` のVariantの追加（fixture `c02`）は親の型を `A` にする（`E-CON-R1`）．`verifies` の追加・削除は `from` のテストを `T`，`to` の検証対象を `T`（`coverage`）にする．`generated_from` の追加・削除は生成物を `T` にする．

## 4. 変更種別ごとの入口の扱い

### 4.1 差分の分類×伝播（MUST）

| 差分の分類 | 使う辺（semantic-diff.md §6） | 入口のモード | 入口の分類 | 補足 |
|---|---|---|---|---|
| `added` | head | `S` | 入口（`seed`）．未解析・解析範囲内のノードなら `unknown` | 追加ノードの逆方向の参照元は，headで新たに参照した要素である |
| `removed` | base | `S` | 同上 | 削除ノードを参照していた要素はbaseの辺でだけ届く（例: 削除した関数の呼出し元） |
| `changed` | 両方 | `S` | 同上 | 観点 `fingerprint_unavailable` 等を伴っても，変わったことは確かなので入口の分類は `seed`（ノード自体が未解析なら `unknown`） |
| `renamed` | 両方（baseは旧IDを新IDに読み替え） | `S` | 同上 | 呼び出す側から見た名前が変わるため，逆方向の参照元は `A` になる |
| `unknown` | 両方 | `S` | `unknown` | 変わったかどうか自体が分からない（§6.1 U1） |
| `unchanged`（観点 `relocated` のみ） | 両方 | `T` 相当（`E-GEN-R` だけ） | 入口にしない | ファイルパスを出力に含む生成物を再生成候補にするためだけに使う |

### 4.2 辺種別×変更種別の伝播表（MUST）

§3.1の規則は，入口の変化の種類（追加・削除・変更・改名・未解析）で変えない．変化の種類が決めるのは，使うグラフと分類である．辺種別ごとに，入口のノードの変化の種類と辺の変化の種類に対する扱いをまとめる．

| 辺種別 | ノードの追加 | ノードの削除 | ノードの変更・改名 | ノードの未解析 | 辺の追加・削除 | 辺の `unknown` 化 |
|---|---|---|---|---|---|---|
| `contains` | head: `E-CON-R1`／`R2`（BuildTargetの追加は `E-CON-F1` も） | base: 同左 | 両方: 同左 | 両方: `E-UNK` を含む `S`，分類 `unknown` | `from` に `E-CON-R1`／`R2` | 両端 `S`，`unknown` |
| `depends_on` | head: `E-DEP-R*` | base: `E-DEP-R*` | 両方: `E-DEP-R*` | 同上 | `from` を `A`（Configへの辺は `S`，BuildTargetは `B`） | 同上 |
| `refines` | head: `E-REF-R`，`E-REF-F` | base: 同左 | 両方: 同左 | 同上 | `from` を `A`，`to` を `P` | 同上 |
| `implements` | head: `E-IMP-R`，`E-IMP-F` | base: 同左 | 両方: 同左 | 同上 | `from` を `A`，`to` を `R` | 同上 |
| `verifies` | head: `E-VER-R`，`E-VER-F` | base: 同左 | 両方: 同左 | 同上 | `from` を `T`，`to` を `T`（`coverage`） | 同上 |
| `declares_transition` | head: `E-DTR-R`，`E-DTR-F` | base: 同左 | 両方: 同左 | 同上 | `from` を `A`，`to` を `R` | 同上 |
| `source_state`・`target_state`・`triggered_by` | head: `E-STA-R` | base: 同左 | 両方: 同左 | 同上 | `from` を `A` | 同上 |
| `binds` | head: `E-BND-R`，`E-BND-F` | base: 同左 | 両方: 同左 | 同上 | `from` を `A`（ABIは `S`），`to` を `A`（ABIから）／`R`（Adapterから） | 同上 |
| `generated_from` | head: `E-GEN-R` | base: 同左 | 両方: 同左 | 同上 | `from` を `T` | 同上 |

### 4.3 種ごとの追加規則（MUST）

| 種（semantic-diff.md §5） | 追加の規則 |
|---|---|
| `requirement` | なし（`S` で §3.1 を適用）．要求の属性（検証方法・版）だけの変化も本文の変化と同じに扱う（保守的．精度はE12-06） |
| `type` | なし |
| `function_signature`，`function_body` | v0では区別しない（本体だけの変化でも呼出し元を `A` にする）．呼出し元を本体の変化で絞るのは精度の改善候補（E12-06の結果を見て検討） |
| `transition` | なし |
| `invariant` | なし |
| `contract`（Port・Adapter） | 外部契約影響として報告する（§7 X4） |
| `abi` | §7のFFI/ABI規則 |
| `config`，`toolchain` | §6.3の構成変更の規則．全検証推奨（§6.5 F2・F3） |
| `test`，`proof` | `E-VER-F` で検証対象を `coverage` として報告する．自身は再実行対象 |
| `artifact` | 生成物の直接の変化（手での編集の疑いを含む）として報告し，再生成候補に入れる．入力へは伝播しない |
| `build` | `E-CON-F1` で含まれる全ノードを `A` にする |

## 5. 分類規則（MUST）

影響集合は，入口のノードと，入口から§3の規則で到達した全てのノードである．各ノードに1つの分類を付ける．

| ID | 分類 | 条件 |
|---|---|---|
| C0 | `seed`（入口） | 入口のノード（§4.1）で，未解析・解析範囲内でないもの |
| C1 | `direct` | 解決済みの入口（C0のノード，または解決済みの辺の入口）から，解決済み・`inferred` でない辺1本で到達する．辺の入口（§3.4）の両端もここに入る |
| C2 | `transitive` | 解決済みの入口から，2本以上の辺で到達し，経路上の全ての辺が解決済み・`inferred` でなく，経路の途中のノード（入口と到達先を除く）が未解析・解析範囲内でない |
| C3 | `unknown` | 上のどれにも当たらない．すなわち，到達する全ての経路に次のどれかを含む: 未解析・解析範囲内の入口（§6.1 U1），`unknown` の辺（U2），途中の未解析・解析範囲内のノード（K-UNK），構成変更による拡大（§6.3），解析範囲の入口（§6.2） |
| C4 | （C1・C2の除外） | `inferred` の辺を含む経路は `direct`・`transitive` にせず `unknown` とし，理由に `inferred_edge` を書く |

- 複数の経路で到達するノードは，`seed` ＞ `direct` ＞ `transitive` ＞ `unknown` の順で最も確かな分類を付ける．確かな経路があるノードは，未解析の経路があっても影響を受けることが確かだからである．未解析の経路があることは `unknown_reasons` に残してよい（§10）．
- 未解析のノード自身が確かな経路で到達された場合は，そのノードを `direct`／`transitive` とし（影響を受けることは確か），**そのノードより先**を `unknown` とする（K-UNK）．
- 深さ（`depth`）は採用した経路の辺の数である．分類は深さの上限で打ち切らない（§8 ST4）．
- 分類は「確かさ」の区別であり，重大度ではない．`unknown` を除いた件数を影響集合の大きさとして報告しない（§6.4）．

## 6. unknown・解析範囲外・構成変更時の拡大規則

### 6.1 unknown（MUST）

| ID | 規則 |
|---|---|
| U1 | 差分の分類が `unknown` のノード，および未解析・解析範囲内のノードの入口は，`S` で展開し，分類を `unknown` とする．`fingerprint: null` を変化なしとして入口から外さない（graph.md §5.2，semantic-diff.md §4.2） |
| U2 | `unknown` の辺（どちらかのグラフで `analysis: unknown`）は，辺種別と向きの規則（§3.1）を使わず，**どのモードから到達した場合も両方向に辿る**．到達先を `S` で展開し，分類を `unknown` とする．**到達先には§3.3の上書きを適用する**（入口でないTest・Proof・Artifactは K-TERM で `T`，ABIは K-ABI で `S`，未解析・解析範囲内のノードは K-UNK で `S`）．`unknown_reason` を根拠経路に書く |
| U3 | `unknown` に分類したノードは展開を止める理由にならない．`unknown` のノードから先も§3の規則（`S`）で展開し，到達先も `unknown` とする |
| U4 | 確かな経路で到達した未解析・解析範囲内のノードは，自身の分類を確かな経路で決め，`S` で展開し，先を `unknown` とする（K-UNK） |
| U5 | `inferred` の辺は種別の規則どおりに辿り，先を `unknown`（理由 `inferred_edge`）とする（C4） |
| U6 | 影響集合から `unknown` のノードを取り除く処理，`unknown` を「影響なし」として数える処理を持たない．`unknown` だけで構成される結果でも，影響集合は空でない |

### 6.2 解析範囲外（MUST）

| ID | 規則 |
|---|---|
| G1 | 解析範囲（base・headの `analysis_gaps` の `scope`）と，その `contains` の子孫を「解析範囲内のノード」とし，K-UNK を適用する |
| G2 | 差分に入口が1つでもある（ノード・辺・解析範囲のいずれかの入口がある）とき，解析範囲内のノードを全て `unknown` の入口として加える．範囲内の欠けた辺が入口とつながっている可能性を否定できないためである |
| G3 | 差分の `analysis_gaps.added`／`removed`（解析範囲の増減．semantic-diff.md §7）は，その `scope` のノードを `unknown` の入口にする．範囲が狭まった（解析できるようになった）場合も，前回の結果と比べられないため同じに扱う |
| G4 | 解析範囲を経由した影響は全て `unknown` である（semantic-diff.md §9 の申し送り）．解析範囲が残っている限り，全検証推奨の条件 F4 が成り立つ |

### 6.3 構成変更（MUST）

| ID | 規則 |
|---|---|
| CF1 | `comparability: configuration_changed`，または種 `config`／`toolchain` を持つ入口があるとき，**グラフの全ノード**（base・headの和）を影響集合に入れる．確かな経路で到達しないノードの分類は `unknown`（理由 `configuration_changed`）とする．1つのグラフ文書は1つの解析構成に対応し，全ての辺はその構成で得たものだからである（graph.md §7.3） |
| CF2 | 構成ノードからの `depends_on` の逆方向（`E-DEP-R1`）はBuildTargetを `S` にし，`E-CON-F1` で中身に及ぶ．CF1があるため，この経路は分類（確かな経路の有無）を決めるためにだけ使う．構成ノードへの辺がないグラフ（fixture `c15`）でもCF1で全ノードが入る |
| CF3 | 構成IDが異なる比較（`D-CONFIG-MISMATCH`）は差分の入力エラーであり，伝播を行わない（F1） |

### 6.4 影響集合を縮小しない規則（MUST）

**規則（非縮小性）: 伝播が `unknown` の辺・未解析のノード・解析範囲に到達したとき，影響集合を縮小してはならない．** 具体的には，次の性質を満たすように実装する（E12-03のテストで確かめる）．

1. 同じ差分・同じグラフで，ある解決済みの辺を（端点を変えずに）`unknown` に置き換えた場合，影響集合は元の影響集合を含む．変わってよいのは分類だけ（`direct`／`transitive` → `unknown`）である．
2. あるノードを未解析にした場合，またはあるノードを解析範囲に含めた場合も，影響集合は元の影響集合を含む．
3. 伝播の途中で `unknown` に到達したことを理由に，展開を止めたり，到達済みのノードを影響集合から外したりしない（U3，U6）．
4. 分類の報告で `unknown` を省いた件数を「影響の件数」として出さない．

根拠（規則の構造からの説明）: §2.3のモードは `T` ⊂ `R` ⊂ `P` ⊂ `A` ⊂ `S`（`B` ⊂ `A`）の包含関係にあり，同じノードからは大きいモードほど多くの規則を適用する．`unknown` の辺は全てのモードから両方向に辿られ（U2），到達先は最大の `S` になる（§3.3の上書きを受ける終端の種別は `T` だが，終端は解決済みの辺で到達しても K-TERM で `T` になるため，同じである）．解決済みの辺は一部のモード・一方向でしか辿られず，到達先のモードは `S` 以下である．未解析・解析範囲内のノードも到達すれば `S` になる（K-UNK）．したがって，解決済みの要素を未解析に置き換えると，各ノードから適用される規則の集合は同じか大きくなり，到達するノードの集合は縮小しない．展開は訪問集合で止まるだけで（§8 ST1），`unknown` は停止の条件にない．

この性質の例は§11.2の合成例S5（`c21`）にある．

### 6.5 全検証推奨の条件（MUST）

次のどれかが成り立つとき，影響分析の結果に「全検証推奨」を付け，成り立った条件を全て列挙する．これはCIの必須検証を省略しないこと（仕様書 §17.2．出力上の明示はE12-04）とは別の，**影響集合に頼った再検証範囲の絞り込みをしてはならない**という合図である．全検証推奨のときも影響集合と根拠経路は計算して出力する（打ち切らない）．

| ID | 条件 | 理由 |
|---|---|---|
| F1 | 差分が入力エラー（`D-INVALID-GRAPH`，`D-SCHEMA-MISMATCH`，`D-EXTRACTOR-MISMATCH`，`D-CONFIG-MISMATCH`）．影響集合は「計算していない」であり，空ではない | 仕様書 §17.3 の `IMP-02` の負例（壊れたグラフ）．無影響判定で進めない |
| F2 | `comparability: configuration_changed` | 仕様書 §17.2 |
| F3 | 種 `config` または `toolchain` を持つ入口がある | 同上（依存ツールの変化を含む） |
| F4 | 影響集合に `unknown` のノードが1つ以上ある（U1〜U5，G1〜G3による） | 仕様書 §17.2「解析範囲外…があれば」 |
| F5 | ABIノードが影響集合にある（§7） | 境界の向こう側はグラフの外であり，影響を列挙しきれない |
| F6 | 差分が空でも，グラフに表れない変化（semantic-diff.md §9: 依存crateの版等）の有無を本書の規則では判定できない | 差分が空のときは「検出した影響なし」と表示し，無影響と表示しない．グラフに表れない変化を全検証推奨の条件に加えるかはE12-04が決める |

- F4により，解析範囲が残るグラフ（照明例題の手書きサンプルを含む）では，差分が空でない限り常に全検証推奨になる．これは仕様書 §17.2 に沿った保守的な帰結であり，規則が保守的すぎる（Issueのリスク）ことの一因である．精度の評価（E12-06）は `unknown` を分けて測る．
- 全検証推奨のとき，再検証の対象（テスト・証明）は影響集合で到達したものに限らず，グラフにある全てのテスト・証明とする（`IMP-02` の「保守的に再検証範囲を拡大」）．影響集合で到達したテストと，拡大で加えたテストを区別して出力する（E12-04）．

## 7. FFI/ABI・外部契約（MUST）

| ID | 規則 |
|---|---|
| X1 | ABIノードが入口である（分類 `added`・`removed`・`changed`・`renamed`・`unknown` のいずれでも），または影響集合に入った（どのモード・どの分類・どの経路でも）場合，そのABIノードを**外部契約影響**（`abi_impacts`）として必ず報告する．分類が `unknown` でも，深さに関係なく，停止条件（§8）に関係なく報告する |
| X2 | ABIノードは到達すれば `S` で展開する（K-ABI）．`E-BND-F` で接続先の関数・型を `A` に，`E-IMP-F` で実現する要求・不変条件を `R` に，`E-VER-R` で境界のテスト（言語間の一致テスト等）を再実行対象にする |
| X3 | `unknown_reason` が `ffi` または `foreign_language` の辺を辿った場合（U2），その辺を外部契約影響の根拠として報告し，端点のABIノードをX1で報告する．端点がABIでない場合も，その辺自体を外部契約影響に列挙する |
| X4 | Port・Adapter（種 `contract`）が入口または影響集合にある場合，外部契約影響（`contract_impacts`）として報告する．Portは「ドメイン側が定める外部との契約」，Adapterはその実現である（graph.md §3） |
| X5 | 関数・型の変化が `binds` の逆方向（`E-BND-R`）でABIに届いた場合も X1 で報告する（Rust側だけの変更でも，境界の契約の見直しが必要になり得る）．ABIの変化はRust側に変化がなくても影響集合を空にしない |
| X6 | ABIノードが影響集合にあるときは全検証推奨（F5）．ABIの削除は，baseの辺で境界のテスト・接続先を辿る |

照明例題のサンプルでは，`abi:lighting/c-abi` は `not_yet_defined` の未解析ノードで，`decide` への `binds` は `unknown`（graph.md §11）である．このため，差分が空でない限りX1により常に外部契約影響として報告される（§11.3，§11.4）．

## 8. 停止条件（MUST）

| ID | 規則 |
|---|---|
| ST1 | 訪問集合を使う．各（ノード，規則）の組を高々1回展開する．同じノードに新しいモードで到達したときは，まだ適用していない規則だけを適用する．循環（再帰の自己ループ，相互再帰，型とフィールドの相互参照）でも停止する（graph.md §6） |
| ST2 | 終端の種別（Test・Proof・Artifact．K-TERM）は `E-GEN-R` と `E-UNK` だけを適用する |
| ST3 | モードが適用しない規則（§3.2の「－」）では展開しない．順方向の `depends_on`，`source_state`・`target_state`・`triggered_by`，`generated_from` は辿らない．順方向の `contains` はBuildTargetの `S` からだけ辿る．メソッドから型への `contains` の逆方向は辿らない |
| ST4 | **深さ・件数の上限で打ち切らない．** 深さ `k` で止める規則は，`k+1` 以遠の影響を黙って落とす（偽陰性）ためである．影響集合が大きいことへの対処は，分類（`direct`／`transitive`／`unknown`）と深さの表示で行い，集合を削らない |
| ST5 | `unknown` のノード・辺，ABIノード，解析範囲は停止点にしない（U3，X2，G1） |
| ST6 | 自己ループは辿らない（§2.2） |

- 停止はモードと訪問集合だけで決まり，到達順に依存しない．影響集合と各ノードの分類は，同じ入力に対して一意に決まる（`IMP-01`「同一入力で結果が一致する」）．
- 計算量: ノード数を `V`，辺の数を `E`，規則の数を `r`（§3.1のIDの数）とすると，各（ノード，規則）を1回展開するため `O(r·(V+E))` で停止する（各規則は該当する辺だけを見る）．

## 9. 根拠経路の表現（MUST）

影響集合の各ノードに，入口からの**主経路**を1本付ける．

```json
{
  "target": "tr:lighting/T-002",
  "classification": "direct",
  "depth": 1,
  "role": "affected",
  "path": {
    "seed": {"type": "node", "class": "changed", "base_id": "req:LGT-002.1", "head_id": "req:LGT-002.1", "seeds": ["requirement"]},
    "hops": [
      {"edge": "tr:lighting/T-002 -implements-> req:LGT-002.1", "direction": "reverse", "graph": "both",
       "origin": "declared", "analysis": "resolved", "rule": "E-IMP-R", "mode": "A"}
    ]
  }
}
```

- `seed.type` は `node`（ノードの入口），`edge`（辺の入口．`edge` に辺の文字列，`class`，`graph`），`gap`（解析範囲の入口．`scope`），`configuration`（構成変更．CF1）のいずれかである．
- 各段（`hops[]`）は，辺の安定ID（graph.md §2 の `<from> -<kind>-> <to>`），辿った向き（`reverse`／`forward`），辺の出典（`base`／`head`／`both`．§2.2），信頼区分 `origin`，`analysis` と `unknown_reason`（`unknown` のとき），適用した規則のID（§3），到達先のモード（§2.3）を持つ．辺の根拠（`evidence`）は経路に複製せず，出典のグラフから辺の安定IDで引く（`base` の辺は `base.graph_sha256`，`head` の辺は `head.graph_sha256` のグラフ．semantic-diff.md §6）．
- 主経路の選び方（決定的．MUST）: 分類が最も確かな経路のうち，辺の数が最も少ないものを選ぶ．同じ長さなら，（入口の並び順のキー，各段の辺の安定IDの列）の辞書順で最小のものを選ぶ．入口の並び順のキーは semantic-diff.md §8 の `nodes` の順序（辺の入口は `edges` の順序で，ノードの入口の後）とする．
- 主経路の分類が `direct`／`transitive` でも `unknown` の経路が別にある場合は，`unknown_reasons`（`unknown_reason` の値と `configuration_changed`，`analysis_gap`，`inferred_edge` の集合）を併記してよい（SHOULD）．全ての入口からの経路の列挙は求めない（経路の数は指数的に増え得るため）．到達した入口のIDの一覧は SHOULD とする．
- 根拠経路は「影響を受け得る理由」の説明であり，要求の充足や不充足の証明ではない（graph.md §0）．

## 10. 出力の論理構造（E12-03への申し送り）

仕様書 §17.1 が挙げる出力項目と本書の規則の対応を示す．フィールド名は E12-03 が `impact-v0` で確定する（本書は意味だけを定める）．

| 出力項目（仕様書 §17.1） | 本書の規則 |
|---|---|
| 変更種 | 差分の `seeds`（semantic-diff.md §5）と辺の入口 |
| 影響ノード | 影響集合の全ノード．分類（§5），深さ，役割（`changed`／`affected`／`related`／`build`／`revalidate`／`coverage`／`regenerate`），主経路（§9） |
| 根拠経路 | §9 |
| 関連要求 | 影響集合のRequirement・Invariant（どのモード・分類でも） |
| テスト・証明 | 影響集合のTest・Proof（`revalidate`），および全検証推奨のときに拡大で加えたもの（§6.5．区別して出す） |
| ABI影響 | §7 X1〜X3（`abi_impacts`），X4（`contract_impacts`） |
| 生成物の再生成候補 | 影響集合のArtifact（`regenerate`），位置だけの変化から届いたもの（§4.1） |
| 解析不能箇所 | `unknown` のノード，辿った `unknown` の辺（`unknown_reason` つき），解析範囲（G1〜G3） |
| 再検証計画 | 全検証推奨の有無と成り立った条件（§6.5）．計画の形式はE12-04 |

- 出力の順序はsemantic-diff.md §8と同じ方針（IDの昇順，キー昇順のシリアライズ）とし，同じ入力から同じバイト列にする（`IMP-01`）．
- 影響集合の件数は分類ごとに出す．`unknown` を含む総数を必ず出す（§6.4の4）．

## 11. 適用例（開発用タスクT1・T2と合成例）

### 11.1 方法

- 規則を手で当てはめ，代表的な経路を下の表に書いた．入力は全てリポジトリ内のファイルである（2026-12-07の `develop`，コミット `f531951`）．評価用タスク（T3・T4・T6・T7）とその要求差分は使っていない（`docs/evaluation/change-tasks.md` §2，Issueの受入条件）．
- 照明例題の件数（数十〜数百件）は手で数えると誤りやすいため，本書の規則をそのまま書いた使い捨てのスクリプト（リポジトリに含めない．E12-03の実装の代わりではない）で数え，手で当てた代表経路と食い違いがないことを確かめた．件数は本書の規則の帰結であり，正解影響集合（E12-05）との比較ではない．
- 合成例の入力: `testdata/impact/diff-cases/` の `c02`，`c03`，`c04`，`c15`，`c20`，`c21`（E12-01のfixture．合成の小さなグラフ `kd-mini-domain`，13ノード）．ABIの例（S7・S8）は `c01-identical/base.json`（SHA-256 `e315cdccdfd022370c29d30173db273b2917fb136fd6ba99dc361a5612cbd25e`）に，ABIノード `abi:mini/c-api`（`decide` への `binds`，`req:MIN-001.1` への `implements`）と，それを検証するテスト `test:golden/mini/S02` を手で加えた合成のグラフ（15ノード，21辺．graph-v0の検査に通ることを `scripts/graph/check_graph.py` で確認）を使った．S5'（比較）は `c01-identical/base.json` で `type:kd_mini_domain::Event` のフィンガープリントだけを変えたhead（SHA-256 `86285f69…bb6a`）との差分，S9は `c01-identical/base.json` に関数 `fn:kd_mini_domain::helper`（BuildTargetの `contains` と `decide -depends_on-> helper` の辺）を加えたbase（14ノード，20辺．SHA-256 `9c276697…b5e665`）と，`helper` のフィンガープリントだけを変えたhead（SHA-256 `1b04e336…71e1e9`）の差分である（いずれも `scripts/graph/check_graph.py` の検査に通ることを確認．リポジトリには含めない）．
- 0.1.1の改訂（`A` に `E-DTR-F`・`E-BND-F` を追加）の後，全ての例の件数を同じ方法で数え直した．変わったのはS1，S3，S5'，S7（いずれも `decide` が `A` で到達し，`E-DTR-F` で `tr:mini/T-001` に届くようになった）と，新設のS9である．T1・T2の件数と種別ごとの内訳は変わらなかった（照明例題で `A` で到達する関数・Adapterは解析範囲内であり，K-UNKで既に `S` だったため）．
- T1の入力: fixture `c90-t1-welcome-lighting`（base は `testdata/graph/lighting-sample.json` の写し，SHA-256 `f3c2732c2e1735493b1cd5619151ea993f3f4e0591872d46e1b2400025b74fa5`．head は SHA-256 `64ad66db3601553f01dab97a72245abdb228b18403137c7b1526b24f02b74cb6`）とその期待差分（semantic-diff.md §10.2）．
- T2の入力: baseは同じサンプル．headは，T2の要求差分（`docs/requirements/changes/t2-brightness-limit.md` §2.5）の `LGT-002.1`・`LGT-002.2` の本文・検証方法をサンプルの要求ノードに反映し（フィンガープリントは本文のSHA-256，本文が変わった `LGT-002.1` は版を2にした），他を変えないグラフである（graph-v0の検査に通ることを確認．リポジトリには含めない）．差分は `changed` 2件（`req:LGT-002.1`，`req:LGT-002.2`），`unknown` 59件，`unchanged` 113件，辺の変化なし（`scripts/impact/semantic_diff.py` で確認）．T2の要求差分は遷移表を変えない（同 §2.3）．

### 11.2 合成例

| 例 | 入力 | 入口 | 規則の適用（代表） | 影響集合（分類） | 全検証推奨 |
|---|---|---|---|---|---|
| S1 バリアントの追加 | `c02` | `variant:…Mode::Dim`（added，`type`），`type:…Mode`（changed，`type`），辺 `Mode -contains-> Mode::Dim`（added） | `Mode -contains-> Mode::Dim` に `E-CON-R1`（Modeは入口なので変化なし）．Modeから `E-DEP-R3` で `decide`（`A`，direct），`E-CON-R2` で `build:kd-mini-domain/lib`（`B`，direct），`E-IMP-F` で `req:MIN-001.1`（`R`，direct）．`decide` から `E-VER-R` で `test:golden/mini/S01`（transitive），`E-DTR-F` で `tr:mini/T-001`（`R`，transitive）．`MIN-001.1` から `E-REF-F` で `req:MIN-001`（`R`，transitive） | 8件: seed 2，direct 3，transitive 3．遷移 `tr:mini/T-001` は `Mode` を使う `decide` の宣言として入る（Off→Onの遷移はDimを参照しない．`E-CON-F1` はBuildTargetに限るため，型からバリアントを経由しては届かない．§12） | なし |
| S2 関数本体の変更 | `c04` | `fn:…decide`（changed，`function_body`） | `E-DTR-F` で `tr:mini/T-001`（`R`，direct），`E-VER-R` で `S01`（direct），`E-CON-R2` でbuild（direct）．`T-001` から `E-IMP-F` で `MIN-001.1`（transitive），`E-REF-F` で `MIN-001`（transitive）．**Port `port:mini/actuator-contract` は入らない**（`decide -depends_on-> port` の順方向は伝播しない） | 6件: seed 1，direct 3，transitive 2 | なし |
| S3 辺だけの削除 | `c20` | 辺 `type:…Mode -implements-> req:MIN-001.1`（removed，baseの辺） | §3.4: `from` の `Mode` に `E-IMP-R` を1回（`A`，direct），`to` の `MIN-001.1` に `E-IMP-F` を1回（`R`，direct）．以降，Modeから `decide`・build，`decide` から `T-001`（`E-DTR-F`），`MIN-001.1` から `S01`・`MIN-001`（transitive） | 7件: direct 2，transitive 5 | なし |
| S4 テストの削除 | `c03` | `test:golden/mini/S01`（removed，`test`．baseの辺） | `E-VER-F` で検証対象の `decide` と `MIN-001.1` を `T`（`coverage`，direct）．テストの削除は検証対象の振る舞いを変えないため，そこから先へは広げない | 3件: seed 1，direct 2（いずれも `coverage`） | なし |
| S5 unknown辺（非縮小性の例） | `c21` | 辺 `decide -depends_on-> type:…Event`（changed: `resolved` → `unknown`，`path_unresolved`） | §3.4・U2: 両端（`decide`，`Event`）を `S`，`unknown`．`decide` の `S` から `E-DTR-F` で `T-001`，`E-VER-R` で `S01`，`E-CON-R2` でbuild，`T-001` から `MIN-001.1`・`MIN-001`．全て `unknown` | 7件: unknown 7 | F4 |
| S5' 比較: 同じ辺が解決済みでEventが変わった場合 | `c01` のbaseで `Event` のフィンガープリントだけを変えた差分（手で作った比較） | `type:…Event`（changed） | `E-DEP-R3` で `decide`（`A`，direct），`E-CON-R2` でbuild（direct），`decide` から `E-VER-R` で `S01`，`E-DTR-F` で `T-001`（`R`），`T-001` から `MIN-001.1`・`MIN-001`（transitive） | 7件: seed 1，direct 2，transitive 4 | なし |
| S6 構成の変更 | `c15` | `config:mini-host`（changed，`config`），`comparability: configuration_changed` | CF1: グラフの全ノードを影響集合に入れる．`c15` のグラフにはConfigへの `depends_on` がないため，辺の規則だけでは何も届かない（CF2）．CF1がこの欠落を補う | 13件: seed 1，unknown 12（理由 `configuration_changed`） | F2，F3 |
| S7 ABIの変更（FFI変更の負例） | 合成のABIグラフ．headで `abi:mini/c-api` のフィンガープリントだけを変更 | `abi:mini/c-api`（changed，`abi`） | X1: ABIを外部契約影響に必ず報告．X2（`S`）: `E-BND-F` で `decide`（`A`，direct），`E-IMP-F` で `MIN-001.1`（`R`，direct），`E-VER-R` で `S02`（direct）．`decide` から `S01`・build・`T-001`（`E-DTR-F`），`MIN-001.1` から `MIN-001`（transitive） | 8件: seed 1，direct 3，transitive 4．外部契約影響: `abi:mini/c-api` | F5 |
| S8 境界に接続した関数の変更 | 同じグラフで，headで `decide` のフィンガープリントだけを変更 | `fn:…decide`（changed，`function_body`） | `E-BND-R` で `abi:mini/c-api`（direct）．K-ABIで `S` になり X5 により外部契約影響に報告．ABIから `E-IMP-F` で `MIN-001.1`（transitive），`E-VER-R` で `S02`（transitive） | 8件: seed 1，direct 4，transitive 3．外部契約影響: `abi:mini/c-api` | F5 |
| S9 呼出し先の関数の変更（独立レビューの再現） | `c01` のbaseに `fn:…helper` と `decide -depends_on-> helper` を加え，headで `helper` のフィンガープリントだけを変更 | `fn:…helper`（changed，`function_body`） | `E-DEP-R3` で `decide`（`A`，direct），`E-CON-R2` でbuild（direct）．`decide`（`A`）から `E-VER-R` で `S01`，`E-DTR-F` で `T-001`（`R`），`T-001` から `E-IMP-F` で `MIN-001.1`，`E-REF-F` で `MIN-001`（transitive） | 7件: seed 1，direct 2，transitive 4 | なし |

S5とS5'の比較（§6.4の性質1の例）: 辺 `decide -depends_on-> Event` が `unknown` のとき（S5，7件）の影響集合は，解決済みのとき（S5'，7件: `Event`，`decide`，build，`S01`，`T-001`，`MIN-001.1`，`MIN-001`）の影響集合を含む（この例では一致する）．変わるのは分類だけで，全て `unknown` になる．0.1.0では `A` が `E-DTR-F` を持たなかったため，S5'は4件（`T-001`，`MIN-001.1`，`MIN-001` を含まない）であった．S5'とS2（`decide` 本体の直接の変更）の差は，S9で独立レビューが指摘した偽陰性と同じ型である．

S9の所見（事実: 上の適用結果）: 0.1.0の規則では，S9の影響集合は `helper`，`decide`，build，`S01` の4件で，`decide` が宣言する遷移 `T-001` とその要求 `MIN-001.1`・`MIN-001` が入らなかった（`decide` 本体を直接変えたS2では入る）．`IMP-02` の「影響する要求を列挙」に反するため，0.1.1で `A` に `E-DTR-F` を加えた（§3.2）．

### 11.3 T1 Welcomeモードの追加（開発用）

入口（差分．semantic-diff.md §10.2）: ノードの追加27件（遷移22，要求3，バリアント2），変更2件（`req:LGT-001.1`，`req:LGT-001.2`），未解析59件，辺の追加131件，`comparability: comparable`．バリアント `Mode::Welcome`・`Event::ReqWelcome` は解析範囲 `build:kd-lighting-domain/lib` の子孫（設計時のノード）であるため，G1により `unknown` の入口になる．

手で当てた代表経路:

| 到達先 | 経路（規則） | 分類 | 備考 |
|---|---|---|---|
| `fn:kd_lighting_domain::decide` | 辺の入口 `decide -declares_transition-> tr:lighting/T-101`（added）の `from`（§3.4，`E-DTR-R`） | direct | 追加された22行を実装する関数．解析範囲内のため，ここから先は `unknown`（K-UNK） |
| `type:kd_lighting_domain::Mode` | 辺の入口 `Mode -contains-> Mode::Welcome`（added）の `from`（`E-CON-R1`）．`req:LGT-001.1`（changed）からの `E-IMP-R` でも届く | direct | 列挙子が増える型．先（`State::mode` のフィールド等）は `unknown` |
| `tr:lighting/T-001`，`T-018`，`T-035` | `req:LGT-001.1`（changed）から `E-IMP-R` | direct | 既存の遷移で，変わった要求を実現するもの．`LGT-001.2` からは `T-003`，`T-004`，`T-020`，`T-021`，`T-037`，`T-038`（計9行） |
| `test:golden/lighting/S01`，`S04`，`S08` | `req:LGT-001.1` から `E-VER-R` | direct | `LGT-001.2` からは `S03`，`S11`（直接の再実行対象は計5件） |
| `req:LGT-001` | 辺の入口 `req:LGT-001.3 -refines-> req:LGT-001`（added）の `to`（`E-REF-F`，`P`） | direct | 子要求の追加で親要求の意味（「Off/Manual/Auto/Faultを排他的な指令状態として表現」）が変わり得る |
| `inv:lighting/single-mode` | `req:LGT-001`（`P`）から `E-IMP-R` | transitive（深さ2） | 不変条件「要求モードは常に4つのうち一つだけである」．T1の要求差分が変更していない不変条件（semantic-diff.md §10.2 の4）に，確かな経路で届く |
| `req:LGT-002.1` 等の既存要求18件 | 追加された遷移からの `implements` の辺の入口（`E-IMP-F`，`R`） | direct | 例: `T-102 -implements-> req:LGT-002.1`．Welcome中の範囲外の手動輝度の行が既存の要求を実現する |
| `abi:lighting/c-abi` | 未解析の入口（U1，G1） | unknown | X1により外部契約影響として報告．LGT-006.1（言語間境界の一致）の検証対象 |

件数（§11.1の方法で数えた．グラフの和は201ノード）:

| 分類 | 件数 | 内訳 |
|---|---|---|
| seed | 27 | 追加された遷移22，追加・変更された要求5 |
| direct | 35 | 既存の遷移9，要求18，テスト5，型2（`Mode`，`Event`），関数1（`decide`） |
| transitive | 17 | テスト11，要求3（親要求 `LGT-002`・`LGT-004`・`LGT-005`），不変条件3（`single-mode`，`fault-command-only-req-off`，`fault-exit-only-reset`） |
| unknown | 119 | 既存の遷移60（未解析のバリアントから `E-STA-R`），バリアント27，型9，フィールド7，不変条件4，要求4，Port 3，Adapter 3，ABI 1，BuildTarget 1 |
| 影響集合の外 | 3 | `config:lighting-host`（構成は使う側の変化を受けない．`depends_on` の順方向は辿らない），`req:DDD-01`，`req:DDD-01.1`（照明例題の要求・遷移・型と辺でつながらない） |

- テスト16件は全て影響集合に入る（direct 5，transitive 11）．外部契約影響: `abi:lighting/c-abi`（X1），Port 3件・Adapter 3件（X4，いずれも `unknown`）．
- 全検証推奨: F4（`unknown` 119件），F5（ABI）．
- 所見1（事実: 上の適用結果）: 追加された要求 `LGT-001.3`・`LGT-001.4`・`LGT-003.5` には，headのグラフで `verifies` の辺がない（T1の追加ゴールデンはE06-08が作り，まだheadに含まれていない．semantic-diff.md §10.2 の6）．`E-VER-R` で届くテストがないため，「検証のない要求」として再検証計画で示すことをE12-04に申し送る．
- 所見2（推測）: 照明例題のコード側ノードが全て未解析（設計時のノード）であるため，`unknown` が119件と多い．E07-02・E11-07でコード側のノードが解析されれば，`unknown` の多くは `direct`／`transitive` か影響集合の外に分かれる見込みである．

### 11.4 T2 輝度上限の変更（開発用）

入口: `req:LGT-002.1`（changed，`requirement`．観点 `attributes`・`fingerprint`），`req:LGT-002.2`（changed，`requirement`．観点 `attributes`．本文は変わらず検証方法だけが変わる），未解析59件．辺の変化なし．

手で当てた代表経路:

| 到達先 | 経路（規則） | 分類 | 備考 |
|---|---|---|---|
| `tr:lighting/T-002`，`T-003`，`T-019`，`T-020`，`T-036`，`T-037`，`T-053` | `req:LGT-002.1` から `E-IMP-R`（`LGT-002.2` からは `T-002`，`T-019`，`T-036`，`T-053`） | direct | 要求輝度の範囲検査を含む遷移7行 |
| `test:golden/lighting/S02`，`S04`，`S06`，`S13` | `req:LGT-002.1`／`LGT-002.2` から `E-VER-R` | direct | 境界値の基本ゴールデン |
| `req:LGT-002` | `req:LGT-002.1 -refines-> req:LGT-002` に `E-REF-F`（`P`） | direct | 親要求「0〜100以外の輝度を受け付けない」．T2は親要求を変えない（同 §2.5） |
| `inv:lighting/brightness-range` | `req:LGT-002`（`P`）から `E-IMP-R` | transitive（深さ2） | 不変条件「輝度は0〜100の整数である」 |
| `type:kd_lighting_domain::Brightness` | `inv:lighting/brightness-range` から `E-IMP-R` | transitive（深さ3） | 輝度の値型．解析範囲内のため，ここから先（`Mode::Manual`，`Command::Set` 等）は `unknown` |
| `fn:kd_lighting_domain::decide` | `T-002` から `E-DTR-R` | transitive（深さ2） | |
| `req:LGT-004.4`，`req:LGT-001.2` | `T-002`・`T-003`（`A`）から `E-IMP-F`（`R`） | transitive | 範囲外の入力をERRORにする行が実現する他の要求 |
| `abi:lighting/c-abi` | 未解析の入口（U1）．`decide` からの `unknown` の `binds` でも届く（U2） | unknown | X1．T2の言語間境界（81〜255）の検証の対象 |

件数（グラフは174ノード）: seed 2，direct 12（遷移7，テスト4，要求1），transitive 13（テスト6，要求4，不変条件1，型1，関数1），unknown 144，影響集合の外3（`config:lighting-host`，`req:DDD-01`，`req:DDD-01.1`）．テスト16件は全て影響集合に入る（direct 4，transitive 6，unknown 6）．全検証推奨: F4，F5．

- 所見3（事実: 本書の作成過程）: 初案では `E-REF-F` の到達先を `R`（関連．`E-IMP-R` を適用しない）としていた．T2に当てはめたところ，親要求 `LGT-002` から不変条件 `brightness-range` と値型 `Brightness` へ確かな経路で届かず，`Brightness` は未解析の入口（`unknown`）としてしか影響集合に入らなかった．コード側が解析済みであれば，範囲の値を持つ型を見落とす（偽陰性）ことになる．このため，子要求の変化で親要求を `P`（親要求の実現する要素まで広げる）にした（§2.3，§3.1）．
- 所見4（事実: T2の要求差分 §2 に `lighting.md` §3 の不変条件の変更がないことを2026-12-07に確認．推測: 修正が必要）: 不変条件「輝度は0〜100の整数である」は，T2で上限が80になるのに要求差分に含まれていない．規則はこの不変条件を `transitive` として示す．T1の不変条件 `single-mode` と同じ型の不足であり，T2の要求差分の担当（E06-04）に申し送る．

## 12. 偽陰性の観点での自己点検（独立レビューではない）

Issueの検証計画「独立レビュー担当が偽陰性を生む伝播の抜けを探索」は，実装担当と別の担当がPRのレビューで行う．以下は実装担当が規則を書く過程で行った点検と，PR #236の独立レビュー（第1回）の指摘を受けた修正（0.1.1）の記録であり，独立レビューの代わりではない．

| 観点 | 偽陰性になり得る場面 | 本書の扱い | 残る懸念 |
|---|---|---|---|
| 子要求の変化と親要求の実現 | 子要求の範囲が狭まり，親要求を実現する不変条件・型が見直し対象になる（T2） | `E-REF-F` を `P` にした（§11.4 所見3） | 親要求から兄弟の子要求へは広げない（`P` は `E-REF-R` を持たない）．兄弟の要求が同じ型を共有する場合は型の逆方向で届く想定（推測） |
| 型の変化とバリアントを参照する遷移 | 型の属性（`#[repr]` 等）の変化が，バリアントを前提にした遷移の意味を変える | 型からバリアントへは広げない（ST3）．型の変化は型を使う関数・Port・ABIへ届き，使う関数が宣言する遷移には `E-DTR-F` で届く（0.1.1） | **既知の偽陰性候補**: 型を使う関数の `declares_transition` がない場合，型の変化はバリアントを経由して遷移（`source_state`・`target_state`・`triggered_by` で参照するもの）に届かない．例: S5'で `decide -declares_transition-> T-001` の辺がなければ，`Event` の変化は `T-001`・`MIN-001.1` に届かない（その辺を除いたグラフで§11.1の方法で数えると4件: `Event`，`decide`，build，`S01`）．§13のリスクとE12-06の偽陰性分析の観点にする |
| メソッドの変化と型 | トレイト実装のメソッドの変化が，トレイト経由の利用者に及ぶ | 型を経由しない（`E-CON-R0`）．トレイト経由の呼出しは `trait_dispatch` の `unknown` の辺としてU2で両方向に辿る（graph.md §7.2） | 抽出器が `unknown` の辺を出さずに辺を落とすと届かない（抽出器の責任．E11-07） |
| 影響を受けた関数が宣言する遷移 | 呼出し先の関数・使う型の変化で関数が影響を受けたとき，宣言した遷移とその要求・テスト | 0.1.0では `A` が `E-DTR-F` を持たず，遷移・要求に届かなかった（独立レビューの指摘．§11.2 S9）．0.1.1で `A` に `E-DTR-F` を加えた（§3.2） | なし（S9で `T-001`・`MIN-001.1`・`MIN-001` に届くことを確認）．遷移だけを検証するテストも `T-001` からの `E-VER-R` で届く |
| 影響を受けたAdapterと接続先のPort | 依存先の変化でAdapterが影響を受けたとき，接続先のPortの契約への適合（X4の `contract_impacts`） | 0.1.1で `A` に `E-BND-F` を加え，Portを `R` にする（§3.2）．Portの利用者へは広げない | Portの契約自体が変わる場合はPortが入口になる（差分で検出される） |
| 依存crateの版・定数・マクロ定義 | graph-v0に表れない変化（semantic-diff.md §9） | 伝播では検出できない．F6としてE12-04に申し送り | 未解決（グラフの表現の拡張はgraph-v0の0.2候補） |
| 構成ノードへの辺がないグラフ | Configの変化が辺で届かない（`c15`） | CF1で全ノードを入れる | なし（全検証推奨） |
| 和集合で辿ることの副作用 | baseにだけある辺を辿ると偽陽性が増える | 偽陰性を避けるため和集合を採用（§2.2） | 精度への影響はE12-06 |
| 主経路だけの出力 | 別の入口からの経路が見えない | 影響集合と分類は全経路で決め，出力の経路だけを1本にする（§9） | 説明として不足する場合は到達した入口の一覧（SHOULD）で補う |

## 13. リスク・仮定・未確認事項

| 項目 | 内容 | 確認方法 | 担当 |
|---|---|---|---|
| 規則が保守的すぎる（Issueのリスク） | 解析範囲が残る間はF4で常に全検証推奨になる．T1・T2では影響集合がグラフの98％以上（201中198，174中171）になった（`unknown` が大半）．コード側が解析されれば減る見込み（推測） | E12-06でprecision・unknown率を測る（`unknown` を分けて報告） | E12-06 |
| 和集合で辿る | 偽陽性が増える可能性（§2.2） | E12-06 | E12-06 |
| 関数本体とシグネチャを区別しない | 本体だけの変化でも呼出し元を `A` にする（§4.3） | E12-06の誤検出の分析 | E12-06 |
| `A` の順方向の制限 | 0.1.1で `A` に `E-DTR-F`・`E-BND-F` を加えた（独立レビューの指摘．§11.2 S9）．`A` が持たないのは `E-VER-F` だけで，テスト・証明は到達すれば `T` になるため影響しない（推測: 規則の構造から）．偽陽性の増加（S1・S3・S7で `T-001` が加わった）の程度は未確認 | E12-06の偽陰性・偽陽性の分析 | E12-06 |
| 型の変化がバリアントを経由して遷移に届かない | 型からバリアントへは広げず（ST3），遷移へは型を使う関数の `declares_transition` 経由でだけ届く．その辺がない構成では，型の変化を前提にした遷移とその要求を見落とす（§12．偽陰性候補） | E12-06の偽陰性の分析で，型の変化を入口とする例を観点に含める．偽陰性が確認されれば，型から `contains` の子のバリアントを経由する規則（`E-STA-R` の起点に型の変化を含める等）を追加する | E12-06 |
| 手での適用と件数の確認 | 件数は本書の規則を書いた使い捨てスクリプトで数えた．規則の文とスクリプトが同じ誤解を共有している可能性がある | E12-03の実装とfixtureで独立に確かめる | E12-03 |
| 照明例題のサンプルのコード側ノード | 設計時のノード（未解析）であり，T1・T2の適用結果の `unknown` の多くはこれによる | 実装後の抽出結果での再適用 | E07-02，E11-07 |
| 独立レビュー | 偽陰性の探索（Issueの検証計画）は未実施 | PRのレビューで実施し記録する | 本PRのレビュー |

## 14. 後続Issueへの申し送り

| Issue | 申し送り |
|---|---|
| E12-03（エンジン） | §2〜§9を実装する．規則IDを根拠経路に書く．§6.4の非縮小性（辺を `unknown` に置き換えても影響集合が縮小しない）と§8の決定性をテストで確かめる．§11.2の合成例（`c02`，`c03`，`c04`，`c15`，`c20`，`c21` と，ABIの合成グラフ，S5'・S9の比較用グラフ）を期待影響集合つきのfixtureにできる．S9（呼出し先の変化で遷移・要求に届くこと）は偽陰性の回帰テストにする |
| E12-04（再検証計画） | §6.5の全検証推奨の条件F1〜F6．全検証推奨のときは全てのテスト・証明を対象にし，影響集合で届いたものと区別する．F6（グラフに表れない変化）の扱い．検証のない要求（§11.3 所見1）の表示 |
| E12-05，E12-06 | 分類（`direct`／`transitive`／`unknown`）ごとの精度．§12・§13の懸念（型の変化がバリアントを経由して遷移に届かないこと，`A` の順方向の規則による偽陽性，和集合，関数本体とシグネチャ）を偽陰性・偽陽性の原因分析の観点にする |
| E16-01（C ABI契約） | ABIノードが解析済みになれば，§7のX1〜X6で境界の影響を `direct`／`transitive` として示せる |
| E06-04 | T2の要求差分が不変条件「輝度は0〜100の整数である」（`lighting.md` §3）を変更していない（§11.4 所見4） |
| E11-07 | `unknown` の辺を落とさずに出すこと（§12のトレイト経由の呼出し） |

## 変更履歴

| 日付 | 版 | 内容 |
|---|---|---|
| 2026-12-07 | 0.1.0 | 初版（E12-02） |
| 2026-12-08 | 0.1.1 | PR #236の独立レビュー（第1回）を反映．`A` に `E-DTR-F`・`E-BND-F` を追加（§2.3，§3.1，§3.2），§3.3の上書きを `unknown` の辺の到達先にも適用することをU2・§3.3に明記，合成例S9を追加しS1・S3・S5'・S7の件数を更新（§11.2），型の変化の偽陰性候補を§12〜§14に記録 |

## 参考

- KataDrive仕様書 v0.2 §4（`IMP-01`，`IMP-02`），§17.1〜§17.3（`docs/katadrive_agent_spec_v0.2.md`）
- [`graph.md`](graph.md)（graph-v0，E11-01），[`semantic-diff.md`](semantic-diff.md)（E12-01），[ADR-0007](../adr/0007-engineering-toolchain-architecture.md)
- [`docs/evaluation/change-tasks.md`](../evaluation/change-tasks.md)（タスクの区分），[`docs/requirements/changes/t1-welcome-mode.md`](../requirements/changes/t1-welcome-mode.md)，[`docs/requirements/changes/t2-brightness-limit.md`](../requirements/changes/t2-brightness-limit.md)（開発用タスクの要求差分，E06-04）
- 外部資料: 本Issueでは新たな外部調査を行っていない．
