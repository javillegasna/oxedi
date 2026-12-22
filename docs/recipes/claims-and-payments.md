# Match claims with their payments

An 837P says what was billed and an 835 says what was paid. Both carry the claim's own number:
the 837P in `CLM01` and the 835 in `CLP01`. Join on it to see, claim by claim, what came back.

## Read both files

The 837P reads into its automatic tables, so ask for every table. Its claims are the table of
loop `2300`, and `CLM01` is the column `claim_information_clm01`. The 835's `claims` table has
the same number in `claim_id`. Text columns are bytes in the tables; cast them to `String`.

```python
import oxedi
import polars as pl

billed = oxedi.parse_file("claims.837", tables=oxedi.TableSet.ALL)
paid = oxedi.parse_file("payments.835")

claims = billed.tables["2300"].to_polars().select(
    claim_id=pl.col("claim_information_clm01").cast(pl.String),
    billed=pl.col("claim_information_clm02"),
)
payments = paid.tables["claims"].to_polars().select(
    claim_id=pl.col("claim_id").cast(pl.String),
    status=pl.col("claim_status").cast(pl.String),
    paid=pl.col("payment_amount"),
    patient_owes=pl.col("patient_responsibility"),
)
```

## Every claim with what was paid

A left join keeps the claims no payment answers yet.

```python
matched = claims.join(payments, on="claim_id", how="left")
print(matched)
```

```text
┌────────────┬─────────┬────────┬────────┬──────────────┐
│ claim_id   ┆ billed  ┆ status ┆ paid   ┆ patient_owes │
╞════════════╪═════════╪════════╪════════╪══════════════╡
│ CLAIM0904A ┆ 140.00  ┆ 1      ┆ 100.00 ┆ 20.00        │
│ CLAIM0904B ┆ 1220.00 ┆ null   ┆ null   ┆ null         │
└────────────┴─────────┴────────┴────────┴──────────────┘
```

`CLAIM0904B` has no payment in this 835: it is still open.

```python
open_claims = matched.filter(pl.col("paid").is_null())
print(open_claims["claim_id"].to_list())
```

## A payment with no claim

The other direction finds payments for claims you did not send, or sent in another file.

```python
unknown = payments.join(claims, on="claim_id", how="anti")
assert unknown.is_empty()
```

## Several files

The claim number is yours, so it matches across files, but `row` counts from 1 in each file.
When you load a folder of each kind, add the file name to every frame, as in
[Analytics with Polars](polars.md#load-a-folder), and keep joining on `claim_id`.

A payer can answer one claim more than once (a payment, then a reversal and a correction), so
an 835 folder can hold several rows for one `claim_id`. Decide which one you want, the last by
date or the sum, before joining.

## Who the claim is for

The claim's subscriber, patient, payer and providers are in the `parties` table of the 837P,
one row per party with its role, name and id. See
[The parties table](../reference/tables.md#the-parties-table).
