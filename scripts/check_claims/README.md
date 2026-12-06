# check_claims — 禁止表現の語句検査

`docs/claims-guideline.md` が定める禁止表現・条件つき表現を，公開文書から正規表現で検出する．文脈は理解しない．否定・禁止の文脈と例外マーカーだけを考慮し，残りはレビューで判断する．

| ファイル | 内容 |
|---|---|
| `check_claims.py` | 検査器（Python 3.9以降，標準ライブラリのみ） |
| `rules.json` | 規則（正規表現，分野，禁止／条件つき），否定・禁止の語（位置を問わない `negation_cues` と，一致箇所より後にあるときだけ効く `negation_cues_after`），否定・禁止の見出し |
| `exceptions.json` | マーカーを書き込めない文書（仕様書の正本，生成文書，Issue本文）に対する例外 |
| `tests/cases.json` | 負例・正例・マーカーの誤りの例 |
| `tests/fixtures/` | 負例と正例のリリースノート（架空） |
| `tests/test_check_claims.py` | 自己テスト |

```sh
python3 scripts/check_claims/check_claims.py                  # 既定の対象を検査
python3 scripts/check_claims/check_claims.py --show-exempt    # 免除した検出も表示
python3 scripts/check_claims/check_claims.py --gh-issues OWNER/REPO
python3 -m unittest discover -s scripts/check_claims/tests -v
```

終了コード: 0 = 違反なし，1 = 違反あり，2 = 規則・例外マーカー・引数の誤り．規則の変更手順と例外の申請方法は `docs/claims-guideline.md` の第5章・第6章を参照．
