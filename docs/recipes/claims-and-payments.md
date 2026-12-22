# Match claims with their payments

An 837P says what was billed and an 835 says what was paid. Both carry the claim's own number:
the 837P in `CLM01` and the 835 in `CLP01`. Join on it to see, claim by claim, what came back.

## The example

A clinic sent two claims in `claims.837` on March 1. On March 15 the payer answered with
`payments.835`. It pays one of the two, and it also pays a claim the clinic sent in an earlier
file:

| Claim | In `claims.837` | In `payments.835` |
|---|---|---|
| `CLAIM0904A` | billed 140.00 | paid 100.00, and the patient owes 20.00 |
| `CLAIM0904B` | billed 1220.00 | not there: the payer has not answered it yet |
| `CLAIM0850C` | not there: it was sent in another file | paid 50.00 |

Three questions follow: which claims were paid, which are still open, and which payments are for
a claim this file does not hold.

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

The two rows are the two cases:

- **A claim the payer answered** (`CLAIM0904A`): the payment's columns are filled. `status` is
  the payer's answer (`1` is processed as primary), `paid` is what it paid, and `patient_owes` is
  what it left to the patient. The 20.00 that is neither paid nor owed by the patient is an
  adjustment, in the 835's `adjustments` table.
- **A claim with no answer yet** (`CLAIM0904B`): the 835 has no row for it, so the join leaves
  the payment's columns empty (`null`). Empty is not zero. A `paid` of 0.00 is a payer that
  answered and paid nothing, a denial, with its `status` and its adjustments; an empty `paid` is
  a payer that has not answered.

## Claims that were paid

The claims the payer answered are the ones whose payment is filled:

```python
answered = matched.filter(pl.col("paid").is_not_null())
print(answered["claim_id"].to_list())
assert answered["claim_id"].to_list() == ["CLAIM0904A"]
```

```text
['CLAIM0904A']
```

## Claims still open

The open claims are the ones whose payment is empty:

```python
open_claims = matched.filter(pl.col("paid").is_null())
print(open_claims["claim_id"].to_list())
assert open_claims["claim_id"].to_list() == ["CLAIM0904B"]
```

```text
['CLAIM0904B']
```

## A payment with no claim

The other direction finds the payments whose claim is not in this 837P: here `CLAIM0850C`,
which the clinic sent in an earlier file.

```python
unknown = payments.join(claims, on="claim_id", how="anti")
print(unknown)
assert unknown["claim_id"].to_list() == ["CLAIM0850C"]
```

```text
┌────────────┬────────┬───────┬──────────────┐
│ claim_id   ┆ status ┆ paid  ┆ patient_owes │
╞════════════╪════════╪═══════╪══════════════╡
│ CLAIM0850C ┆ 1      ┆ 50.00 ┆ 0.00         │
└────────────┴────────┴───────┴──────────────┘
```

Load the 837P that holds it and it joins like the first one.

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
