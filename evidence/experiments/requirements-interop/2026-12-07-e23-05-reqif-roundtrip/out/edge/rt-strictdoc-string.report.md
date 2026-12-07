## edge: StrictDoc ReqIF (string) -> StrictDoc import

- entries: {'original': 5, 'recovered': 5, 'missing_ids': [], 'extra_ids': [], 'order_preserved': True}
- statement fingerprint matches original: 4/5
- document fields: schema=lost, schema_version=lost, document.id=lost, document.title=equal, document.source=lost, document.source_version=lost, document.issue=lost

| field | counts | example |
|---|---|---|
| id | equal=5 |  |
| parent | equal=5 |  |
| version | equal=5 |  |
| status | equal=5 |  |
| statement | changed=1, equal=4 | {"id": "ZZZ-01.4", "original": "末尾に空白がある本文 ", "recovered": "末尾に空白がある本文"} |
| statement_sha256 | equal=5 |  |
| verification.text | equal=5 |  |
| verification.methods | equal=5 |  |
| source.path | equal=5 |  |
| source.section | equal=5 |  |
| source.table | absent=4, equal=1 |  |
| deprecated.reason | absent=4, equal=1 |  |
| deprecated.issue | absent=4, equal=1 |  |
| deprecated.superseded_by | absent=4, equal=1 |  |
