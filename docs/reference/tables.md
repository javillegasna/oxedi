# Tables and columns

oxedi reads every 835 into the same five tables and an `edges` table. This page shows how they
link and lists every column, with its type, the element it comes from and what it holds. Every
spec also has [automatic tables](#automatic-tables) that hold every element of the file.

New to the 835? [The 835 in five minutes](../start/the-835.md) explains payments, claims and
adjustments first.

## How the tables link

```mermaid
erDiagram
    payments ||--o{ claims : "payment"
    payments ||--o{ provider_adjustments : "payment"
    claims ||--o{ services : "claim"
    claims ||--o{ adjustments : "claim"
    services ||--o{ adjustments : "service"
```

- `row` numbers the rows of a table from 1, counted from the start of the file. In a table of
  loops (`payments`, `claims`, `services`) it is the ordinal of the row's loop instance: 1 for the
  first claim of the file, 2 for the second. In a table of segments (`adjustments`,
  `provider_adjustments`) it counts the table's rows, and `edges` lists no row of those tables.
- `payment`, `claim` and `service` hold the `row` of the parent.
- A service joins to its claim on `services.claim = claims.row`.
- An adjustment of a claim has a null `service`. An adjustment of a service line has the
  line's `row` in `service`.
- Children also carry the `row` of every table above them. A service has both `claim` and
  `payment`. A table refers to every table above any of its anchors, and the reference is null for
  a row whose level is not in the file.

!!! note "Several files"
    Row numbers restart in every file. When you combine files, join on the file name as well
    as the row. The [Polars](../recipes/polars.md) and [lakehouse](../recipes/lakehouse.md)
    recipes show how.

??? note "Details: row numbers in one file"
    `row` counts across the whole file, not per transaction. In a file with two payments, the
    claims of the second payment carry on from the last claim of the first. A table anchored on
    loops of several names has a `loop` column after `row`; no built-in table has one.

## Columns every table has

| Column | Type | Holds |
|---|---|---|
| `row` | int64 | From 1. In a table of loops, the ordinal of the row's loop instance. In `adjustments` and `provider_adjustments`, the count of the table's rows. |
| `segment` | int64 | The index of the segment the row starts at: its `CLP` for a claim, its `CAS` for an adjustment. `result.document[segment]` gives that segment. |
| `payment` | int64 | The `row` of the payment the row belongs to. Not in `payments`. |
| `claim` | int64 | The `row` of the claim. In `services` and `adjustments`. |
| `service` | int64 | The `row` of the service line, or null for a claim adjustment. In `adjustments`. |

The tables list these columns first and the others in name order.

## Types

| Type here | Python (Arrow) | Polars | DuckDB |
|---|---|---|---|
| text | `binary` | `Binary` | `VARCHAR` (`BLOB` with `binary := true`) |
| decimal(38, 2) | `decimal128(38, 2)` | `Decimal(38, 2)` | `DECIMAL(38,2)` |
| decimal(38, 4) | `decimal128(38, 4)` | `Decimal(38, 4)` | `DECIMAL(38,4)` |
| date | `date32` | `Date` | `DATE` |
| int64 | `int64` | `Int64` | `BIGINT` |

- Text keeps the bytes of the file. Cast to a string type to read or group by it.
- A text element the segment does not have is null. One it has but leaves empty is `""`.
- In the other types, a value that is missing, empty or does not parse is null. The parse
  reports a value that does not parse as a diagnostic.

## How to read the source column

- `BPR02` is element 2 of the `BPR` segment.
- `SVC01-2` is component 2 of element 1 of `SVC`.
- `of NM1*QC` means the `NM1` segment whose first element is `QC`. A claim has several `NM1`
  segments, and this one is the patient.
- When a segment repeats where the table reads it, the column takes the first one.

The [glossary](glossary.md) explains each segment id. The spec defines all of this, and you can
change it: see [Customizing the spec](../customize/spec.md).

## payments

One row per payment, which is one transaction (`ST` to `SE`). The payer is loop `1000A` and the
payee loop `1000B`.

| Column | Type | Source | Holds |
|---|---|---|---|
| `handling_code` | text | `BPR01` | The transaction handling code. |
| `total_payment_amount` | decimal(38, 2) | `BPR02` | The total actual payment to the provider. |
| `credit_debit_flag` | text | `BPR03` | Whether the amount is a credit (`C`) or a debit (`D`). |
| `payment_method` | text | `BPR04` | The payment method code, such as `CHK` or `ACH`. |
| `payment_format` | text | `BPR05` | The payment format code. |
| `payment_date` | date | `BPR16` | The check issue date or the EFT effective date. |
| `trace_number` | text | `TRN02` | The check or EFT trace number. |
| `payer_identifier` | text | `TRN03` | The payer identifier of the trace. |
| `receiver_id` | text | `REF02` of `REF*EV` | The receiver identification. |
| `production_date` | date | `DTM02` of `DTM*405` | The production date. |
| `payer_name` | text | `N102` of `N1*PR` | The payer's name. |
| `payer_id_qualifier` | text | `N103` of `N1*PR` | The kind of id in `payer_id`. |
| `payer_id` | text | `N104` of `N1*PR` | The payer's identification code. |
| `payer_address` | text | `N301` in loop `1000A` | The payer's address. |
| `payer_city` | text | `N401` in loop `1000A` | The payer's city. |
| `payer_state` | text | `N402` in loop `1000A` | The payer's state or province code. |
| `payer_zip` | text | `N403` in loop `1000A` | The payer's postal code. |
| `payer_technical_contact_name` | text | `PER02` of `PER*BL` | The name of the payer's technical contact. |
| `payer_technical_contact_qualifier` | text | `PER03` of `PER*BL` | The kind of number in `payer_technical_contact_number`. |
| `payer_technical_contact_number` | text | `PER04` of `PER*BL` | The technical contact's communication number. |
| `payee_name` | text | `N102` of `N1*PE` | The payee's name. |
| `payee_id_qualifier` | text | `N103` of `N1*PE` | The kind of id in `payee_id`. |
| `payee_id` | text | `N104` of `N1*PE` | The payee's identification code. |
| `payee_address` | text | `N301` in loop `1000B` | The payee's address. |
| `payee_city` | text | `N401` in loop `1000B` | The payee's city. |
| `payee_state` | text | `N402` in loop `1000B` | The payee's state or province code. |
| `payee_zip` | text | `N403` in loop `1000B` | The payee's postal code. |

!!! note "4010 files"
    The 4010 spec has no payer technical contact (`PER*BL`), so on 4010 files the
    `payer_technical_contact_*` columns are usually null. A 4010 file that carries one is read
    with a diagnostic on PER01, and writing writes it back; `oxedi.write` then refuses with that
    finding unless `allow_findings=True`.

## claims

One row per claim (`CLP`, loop `2100`).

| Column | Type | Source | Holds |
|---|---|---|---|
| `claim_id` | text | `CLP01` | The claim submitter's identifier: the provider's id for the claim. |
| `claim_status` | text | `CLP02` | The claim status code. See [claim status](glossary.md#claim-status). |
| `charge_amount` | decimal(38, 2) | `CLP03` | The total charge of the claim. |
| `payment_amount` | decimal(38, 2) | `CLP04` | The amount paid for the claim. |
| `patient_responsibility` | decimal(38, 2) | `CLP05` | The patient responsibility amount. |
| `filing_indicator` | text | `CLP06` | The claim filing indicator code. |
| `payer_control_number` | text | `CLP07` | The payer's claim control number. |
| `facility_type` | text | `CLP08` | The facility type code. |
| `frequency_code` | text | `CLP09` | The claim frequency type code. |
| `drg_code` | text | `CLP11` | The DRG code. |
| `drg_weight` | decimal(38, 4) | `CLP12` | The DRG weight. |
| `discharge_fraction` | decimal(38, 4) | `CLP13` | The discharge fraction. |
| `header_number` | int64 | `LX01` | The number of the `LX` group (loop `2000`) the claim is in. |
| `patient_last_name` | text | `NM103` of `NM1*QC` | The patient's last name. |
| `patient_first_name` | text | `NM104` of `NM1*QC` | The patient's first name. |
| `patient_id_qualifier` | text | `NM108` of `NM1*QC` | The kind of id in `patient_id`. |
| `patient_id` | text | `NM109` of `NM1*QC` | The patient's identification code. |
| `rendering_provider_entity_type` | text | `NM102` of `NM1*82` | The entity type qualifier of the service provider. |
| `rendering_provider_name` | text | `NM103` of `NM1*82` | The service provider's last or organization name. |
| `rendering_provider_id_qualifier` | text | `NM108` of `NM1*82` | The kind of id in `rendering_provider_id`. |
| `rendering_provider_id` | text | `NM109` of `NM1*82` | The service provider's identification code. |
| `statement_from` | date | `DTM02` of `DTM*232` | The first date of the claim's statement period. |
| `statement_to` | date | `DTM02` of `DTM*233` | The last date of the claim's statement period. |
| `coverage_amount` | decimal(38, 2) | `AMT02` of `AMT*AU` | The coverage amount. |
| `group_number` | text | `REF02` of `REF*1L` | The group number. |

## services

One row per service line (`SVC`, loop `2110`).

| Column | Type | Source | Holds |
|---|---|---|---|
| `procedure_qualifier` | text | `SVC01-1` | The kind of code in `procedure_code`, such as `HC`. |
| `procedure_code` | text | `SVC01-2` | The procedure or service code. |
| `charge_amount` | decimal(38, 2) | `SVC02` | The line item charge. |
| `payment_amount` | decimal(38, 2) | `SVC03` | The amount paid for the line. |
| `units_paid` | decimal(38, 2) | `SVC05` | The units of service paid. |
| `original_units` | decimal(38, 2) | `SVC07` | The original units of service. |
| `service_date` | date | `DTM02` of `DTM*472` | The service date. |
| `line_item_control_number` | text | `REF02` of `REF*6R` | The line item control number. |
| `allowed_amount` | decimal(38, 2) | `AMT02` of `AMT*B6` | The allowed amount. |

## adjustments

One row per adjustment. A `CAS` segment holds up to six adjustments of one group: the reason,
amount and quantity of each sit in three elements in a row. Each becomes its own row.

| Column | Type | Source | Holds |
|---|---|---|---|
| `group_code` | text | `CAS01` | The claim adjustment group code, such as `CO` or `PR`. See [group code](glossary.md#group-code). |
| `reason_code` | text | `CAS02`, `CAS05`, … | The adjustment reason code (a [CARC](glossary.md#carc)). |
| `amount` | decimal(38, 2) | `CAS03`, `CAS06`, … | The adjustment amount. |
| `quantity` | decimal(38, 2) | `CAS04`, `CAS07`, … | The adjustment quantity. |

## provider_adjustments

One row per provider adjustment. A `PLB` segment holds up to six adjustments for one provider
and fiscal period: an identifier and an amount each. Each becomes its own row.

| Column | Type | Source | Holds |
|---|---|---|---|
| `provider_id` | text | `PLB01` | The provider identifier. |
| `fiscal_period_date` | date | `PLB02` | The fiscal period date. |
| `reason_code` | text | `PLB03-1`, `PLB05-1`, … | The provider adjustment reason code. |
| `reference_id` | text | `PLB03-2`, `PLB05-2`, … | The reference identification of the adjustment. |
| `amount` | decimal(38, 2) | `PLB04`, `PLB06`, … | The provider adjustment amount. |

Adjustments that share a `segment` came from the same `PLB`. The writer keeps them together, as
[Writing from your own tables](../python/own-tables.md) explains.

## edges

Every reading has an `edges` table, the sixth table, listed last. It has one row for each loop
instance that has a parent, so it covers the loops that have no table of their own. It lists loop
instances only: `adjustments` and `provider_adjustments` have no row in it.

| Column | Type | Holds |
|---|---|---|
| `child_loop` | text | The loop of the child, as the spec names it: `2100`, `2110`, `transaction`. |
| `child_ordinal` | int64 | The child's ordinal, counted per loop from 1. |
| `parent_loop` | text | The loop of the parent. |
| `parent_ordinal` | int64 | The parent's ordinal. |
| `kind` | text | `nesting`, the only kind today. |

The interchange is the root and has no row. Ordinals and edges are not masked. Some rows of the
`edges` of `remittance.835`:

```text
child_loop  child_ordinal  parent_loop  parent_ordinal  kind
2100        1              2000         1               nesting
2100        2              2000         1               nesting
2110        1              2100         1               nesting
2110        4              2100         3               nesting
```

A claim's parent loop is `2000`, the group of claims, so one edge does not join a claim to its
payment. The `payment` column of `claims` does. The `edges` table is what the writer checks when
you give it one: [Let the edges fill the references](../python/own-tables.md#let-the-edges-fill-the-references).

A batch from `oxedi.stream` counts its ordinals from the start of the file, not of the batch. Its
`edges` table holds the edges of the loop instances that opened since the previous batch. An
edge's parent opened in the same batch or an earlier one. The parent's own row can come later,
because a row is added when its loop closes: the edges that name the payment come in the first
batches and its row in the last. See [Reading large files](../python/large-files.md).

## Automatic tables

The tables above are declared by the spec. Every spec also has automatic tables, which put every
element of the file in a column, so a transaction set whose spec declares no tables, such as the 837P, reads
into tables too. A reading fills them only when you ask: `tables=oxedi.TableSet.ALL` in Python (see
[Read every element](../python/reading.md#read-every-element-automatic-tables)). The default reads the
declared tables. DuckDB and the [viewer](../start/viewer.md) read the declared tables of a spec that declares some (the 835) and the
automatic ones of a spec that declares none (the 837P). In DuckDB you name the set, with
[`transaction := '837'`](../duckdb/reading.md#read-an-837p); the viewer takes it from the file.

Which loops get a table:

- A root loop, one with no parent, gets one.
- A loop that can repeat inside its parent gets one.
- A loop whose copies would flatten into different tables gets one.
- Any other loop is flattened: its columns are in the nearest table above it.
- A segment that can repeat inside a loop, other than the segment that opens the loop, gets a
  table of its own, with one row per segment.

How they are named:

| What | Name | Example |
|---|---|---|
| A loop table, and the column that refers to it | the loop's name | `2300` |
| A segment table | the loop, `_`, the occurrence | `2300_ambulance_certification` |
| A column of a loop table | the occurrence, `_`, the segment and its element number, and a component number for a component | `claim_information_clm01` |
| A column of a segment table | the segment and its element number | `crc01` |

A table has `row` and `segment` first, then a reference column for every table above it, outermost
first, then its columns in the order of the segments in the loop. `row` counts a loop table's instances in the
file from 1, and a segment table's rows from 1; `edges` lists no row of a segment table.
`segment` is the index of the segment the row starts at. Automatic tables come after `edges`, in name
order, then `parties` and `party_ids`.

Ask the spec for the list, without a file:

```python
import oxedi

spec = oxedi.Spec.builtin(oxedi.Version.V5010)
automatic = spec.tables(which=oxedi.TableSet.ALL)[len(spec.tables()):]
print(len(automatic), automatic[:6])
```

```text
27 ['1000A_additional_payer_identification', '1000A_payer_technical_contact_information', '1000B_payee_additional_identification', '2000', '2100', '2100_claim_adjustment']
```

The 835 has 6 loop tables (`interchange`, `group`, `transaction`, `2000`, `2100` and `2110`) and 19
segment tables. The 837P has 14 loop tables and 37 segment tables. Each is followed by `parties` and `party_ids`.

A custom spec can fail to derive them. A declared table with the name of an automatic one, two
automatic tables with one name, or two columns of a table with one name are refused with the
names to change, and a loop named `row`, `loop`, `segment` or `edges` that would get a table is
refused when the spec loads. See [Customizing the spec](../customize/spec.md#tablesname).

Under a mask, every automatic column is hidden, but for a party's codes and the name of a party
whose role the spec fixes to one the block names as not the patient: see
[Sharing data without patient information](../python/without-patient-data.md#what-is-masked).
[`oxedi.write`](../python/writing.md) writes a file from the automatic tables or from the declared
ones, and refuses the two together.

### The `parties` table

A spec that marks its parties (the 835 and the 837P do) has one more table, `parties`, after the
automatic ones, with one row per `NM1` or `N1` segment that holds a party. Its columns are `loop`
and `row` (the loop instance that captured the segment), `function` (the occurrence), `of_loop`
and `of_row`, `entity_code`, `role` (the name the block gives the entity code, or null), `name`,
`first_name`, `id_qualifier`, `id_kind` (the name the block gives the qualifier, or null) and `id`.
`of_loop` and `of_row` are the loop instance the party belongs to: the loop above when the party
opens its own loop, its own loop otherwise, and null at the root.
It is read by name, `oxedi.read_table(data, "parties")`, or with every table. Under a mask, `name`,
`first_name` and `id` are hidden by what the party is: see
[Sharing data without patient information](../python/without-patient-data.md#parties).

### The `party_ids` table

The table `party_ids`, right after `parties`, has one row per id of a party: first the id of its own
segment, then one per ids segment (`REF`) of the loop the party opens whose qualifier is an id kind
of the block and holds a value. Its columns are `loop`, `row` and `function` as in `parties`, then `id_qualifier`,
`id_kind` and `id`. A billing provider with an NPI and a `REF*EI` gives two rows:

| loop | row | function | id_qualifier | id_kind | id |
|---|---|---|---|---|---|
| 2010AA | 1 | billing_provider_name | XX | npi | 1999000015 |
| 2010AA | 1 | billing_provider_name | EI | tax_id | 990000001 |

A party that opens no loop of its own, or whose loop holds no such `REF`, gets only the first row.
In the 835 the claim loop opens on `CLP`, not on a party, so its `REF` segments add none, whatever their qualifier. Under a
mask `id` is hidden by the party's role and the `REF`'s qualifier, by the rule of `parties`.

## diagnostics (DuckDB only)

In DuckDB, `read_x12(..., table_name := 'diagnostics')` returns the diagnostics of the parse as a
table of its own, one row per diagnostic:

| Column | Type | Holds |
|---|---|---|
| `level` | `BIGINT` | The SNIP level of the rule: 1, 2 or 3. |
| `kind` | `VARCHAR` | The name of the rule, such as `CodeNotInList`. |
| `rule` | `VARCHAR` | The rule as a sentence with its values. |
| `segment` | `BIGINT` | The index of the segment at fault. |
| `element`, `component` | `BIGINT` | The 1-based position in the segment, when there is one. |
| `path` | `VARCHAR` | The loops open at that segment. |
| `datum` | `VARCHAR` | The offending value. |
| `origin`, `code` | `VARCHAR` | Who reported it, and that reporter's own code. |

In Python the same fields are on each `oxedi.Diagnostic`. See
[Diagnostics](../python/diagnostics.md).

## Reserved tables

`diagnostics`, `file`, `segments` and `elements` are tables oxedi gives on its own, besides the
spec's. `file` holds facts about the file, `segments` one row per piece of it and `elements` one
row per element, repetition and component of each segment's text; the last two take a segment range to build
the rows of chosen segments only. Read them with `oxedi.read_table` in Python (see
[Read one table alone](../python/reading.md#read-one-table-alone)) or `table_name :=` in SQL (see
[Reading with SQL](../duckdb/reading.md), which describes each). `diagnostics` and `*` are tables
in SQL only. They are all reserved: a spec whose table, written or derived from a loop, has one of
those names is refused when it loads, in every binding, and the error says to rename it.

## See the columns of any table

The spec decides the columns, so a patched spec can add some. To list them:

=== "Python"

    ```python
    import oxedi

    result = oxedi.parse_file("remittance.835")
    print(result.tables["services"].columns)
    ```

    ```text
    ['row', 'segment', 'payment', 'claim', 'allowed_amount', 'charge_amount', 'line_item_control_number', 'original_units', 'payment_amount', 'procedure_code', 'procedure_qualifier', 'service_date', 'units_paid']
    ```

=== "SQL"

    ```sql
    DESCRIBE SELECT * FROM read_x12('remittance.835', table_name := 'services');
    ```

Without a file, ask the spec: `Spec.schema()` in Python and `oxedi_schema()` in SQL give each
table's columns, types and references. See
[See the columns a table needs](../python/own-tables.md#see-the-columns-a-table-needs).
