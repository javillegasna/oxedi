# Match claims with their payments

An 837P says what was billed and an 835 says what was paid. Both carry the claim's own number:
the 837P in `CLM01` and the 835 in `CLP01`. Join on it to see, claim by claim, what came back.

## The example

A clinic sent two claims in `billed.837` on March 1. On March 15 the payer answered both in
`payments.835`:

| Claim | In `billed.837` | In `payments.835` |
|---|---|---|
| `CLAIM0901A` | billed 150.00 | paid 110.00, and the patient owes 20.00 |
| `CLAIM0901B` | billed 80.00 | paid 80.00 |

## Read both files

The 837P reads into its automatic tables, so ask for every table. Its claims are the table of
loop `2300`, and `CLM01` is the column `claim_information_clm01`. The 835's `claims` table has
the same number in `claim_id`. Text columns are bytes in the tables; cast them to `String`.

```python
import oxedi
import polars as pl


def billed_claims(path):
    """The claims of an 837P: their number and what was billed."""
    tables = oxedi.parse_file(path, tables=oxedi.TableSet.ALL).tables
    return tables["2300"].to_polars().select(
        claim_id=pl.col("claim_information_clm01").cast(pl.String),
        billed=pl.col("claim_information_clm02"),
    )


def paid_claims(path):
    """The claims of an 835: their number and what the payer answered."""
    return oxedi.parse_file(path).tables["claims"].to_polars().select(
        claim_id=pl.col("claim_id").cast(pl.String),
        status=pl.col("claim_status").cast(pl.String),
        paid=pl.col("payment_amount"),
        patient_owes=pl.col("patient_responsibility"),
    )


claims = billed_claims("billed.837")
payments = paid_claims("payments.835")
```

## Every claim with its payment

```python
matched = claims.join(payments, on="claim_id", how="left")
print(matched)
assert matched["paid"].to_list() == [110, 80]
```

```text
┌────────────┬────────┬────────┬────────┬──────────────┐
│ claim_id   ┆ billed ┆ status ┆ paid   ┆ patient_owes │
╞════════════╪════════╪════════╪════════╪══════════════╡
│ CLAIM0901A ┆ 150.00 ┆ 1      ┆ 110.00 ┆ 20.00        │
│ CLAIM0901B ┆ 80.00  ┆ 1      ┆ 80.00  ┆ 0.00         │
└────────────┴────────┴────────┴────────┴──────────────┘
```

Every claim found its payment. `status` is the payer's answer (`1` is processed as primary),
`paid` is what it paid and `patient_owes` is what it left to the patient.

`CLAIM0901A` was billed 150.00 and 130.00 is accounted for (110.00 paid, 20.00 owed by the
patient). The other 20.00 is an adjustment, in the 835's `adjustments` table.

```python
print(matched.select(billed=pl.sum("billed"), paid=pl.sum("paid")))
```

```text
┌────────┬────────┐
│ billed ┆ paid   │
╞════════╪════════╡
│ 230.00 ┆ 190.00 │
└────────┴────────┘
```

## When the files do not line up

A payer does not always answer a whole file at once. `payments-partial.835` answers
`CLAIM0901A` only, and it also pays `CLAIM0850C`, a claim the clinic sent in an earlier file.

```python
partial = paid_claims("payments-partial.835")
print(claims.join(partial, on="claim_id", how="left"))
```

```text
┌────────────┬────────┬────────┬────────┬──────────────┐
│ claim_id   ┆ billed ┆ status ┆ paid   ┆ patient_owes │
╞════════════╪════════╪════════╪════════╪══════════════╡
│ CLAIM0901A ┆ 150.00 ┆ 1      ┆ 110.00 ┆ 20.00        │
│ CLAIM0901B ┆ 80.00  ┆ null   ┆ null   ┆ null         │
└────────────┴────────┴────────┴────────┴──────────────┘
```

`CLAIM0901B` has no row in this 835, so the join leaves its payment empty (`null`): the payer has
not answered it yet. Empty is not zero. A `paid` of 0.00 is a payer that answered and paid
nothing, a denial, with its `status` and its adjustments.

The claims still open are the ones whose payment is empty:

```python
still_open = claims.join(partial, on="claim_id", how="anti")
print(still_open["claim_id"].to_list())
assert still_open["claim_id"].to_list() == ["CLAIM0901B"]
```

The other direction gives the payments whose claim is not in this 837P:

```python
unknown = partial.join(claims, on="claim_id", how="anti")
print(unknown["claim_id"].to_list())
assert unknown["claim_id"].to_list() == ["CLAIM0850C"]
```

Load the 837P that holds `CLAIM0850C` and it joins like the others.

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
