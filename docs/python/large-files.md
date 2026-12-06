# Reading large files

Read a file one transaction or one claim at a time, so the tables of each step stay small.

## Stream one transaction at a time

```python
import oxedi
from pathlib import Path

for batch in oxedi.stream(Path("big.835").read_bytes()):
    services = batch.tables["services"].to_polars()
    print(batch)
```

```text
Batch(tables=Tables(adjustments: 15 rows, claims: 4 rows, payments: 1 rows, provider_adjustments: 3 rows, services: 4 rows, edges: 14 rows), diagnostics=0)
```

- Each batch holds the tables and diagnostics of one transaction: the rows and diagnostics since
  the previous batch.
- The example file has one transaction, so it gives one batch.
- `stream` accepts `spec=` like `parse`.

## Stream one claim at a time

Pass `by="2100"` (or any other loop id) to get a batch each time a claim closes:

```python
for batch in oxedi.stream(Path("big.835").read_bytes(), by="2100"):
    print(len(batch.tables["claims"]), len(batch.tables["services"]), len(batch.tables["payments"]))
```

```text
1 2 0
1 1 0
1 1 0
1 0 0
0 0 1
```

A row is added to its table when its loop closes. So the payment, which closes after its
claims, comes in the last batch. `row` and the reference columns count from the start of the
file, not of the batch (the second batch above holds claim 2).

A batch's `edges` table holds the edges of the loop instances that opened since the previous
batch. An edge's parent opened in the same batch or an earlier one. The parent's own row can
come later, because a row is added when its loop closes. The payment is that case: the edges
that name it come in the first two batches and its row in the last.

```python
import polars as pl

for batch in oxedi.stream(Path("big.835").read_bytes(), by="2100"):
    edges = batch.tables["edges"].to_polars()
    edges = edges.with_columns(pl.col("child_loop", "parent_loop").cast(pl.String))
    to_payment = edges.filter(pl.col("parent_loop") == "transaction")["child_loop"].to_list()
    print(batch.tables["payments"].to_polars()["row"].to_list(), to_payment)
```

```text
[] ['1000A', '1000B', '2000']
[] ['2000']
[] []
[] []
[1] []
```

The first list holds the payment rows of the batch, the second the loops whose edges name the
transaction, which is the payment. The first batch holds the edges of `1000A`, `1000B` and the
first `2000`, and the second the edge of the second `2000`. The row of payment 1 comes in the last
batch. To join an edge to a row, keep the edges whose parent row has not come yet.

## Parse files in parallel

Parsing releases the GIL, so several files can be parsed in parallel from threads:

```python
from concurrent.futures import ThreadPoolExecutor

paths = sorted(Path("remits").glob("*.835"))
with ThreadPoolExecutor() as pool:
    results = list(pool.map(oxedi.parse_file, paths))

print([result.summary("count_claims") for result in results])
```

```text
[4, 4, 3]
```

!!! warning "One thread per stream"
    A single stream must be advanced from one thread at a time. A `next()` that finds another
    thread inside a step raises `RuntimeError`.
