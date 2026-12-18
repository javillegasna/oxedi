"""``oxedi.Mask`` over the edi_835_parser tables: every column has a word, and
no patient value survives in a clear cell or a diagnostic."""

import json
import re
from collections import defaultdict

import pyarrow
import pytest

import oxedi
from conftest import delimiters_for, read
from oxedi.edi_835_parser._patch import PACKAGE, TABLES, spec

KEY = b"oxedi-test-key-0"
TOKEN = re.compile(r"[0-9a-f]{16}")
STRUCTURE = "structure"

# Every column of the package and its word; `structure` marks a segment
# index, which the loader classifies by itself.
EXPECTED = {
    "rows_interchanges": "authorization_information_qualifier=clear sender=clear receiver=clear "
    "transmission_date=date transmission_time=clear",
    "rows_payments": "amount_paid=clear bpr_segment=structure payer_segment=structure "
    "payee_segment=structure payment_method=clear routing_number=clear transaction_date=date",
    "rows_organizations": "type=clear name=clear identification_code=id address=id "
    "address_segment=structure city=id state=clear zip_code=clear location_segment=structure",
    "rows_provider_adjustments": "provider_id=id fiscal_period_date=date reason_code=clear "
    "reference_id=id amount=clear",
    "rows_claims": "marker=id status=clear charge_amount=clear paid_amount=clear claim_type=clear "
    "icn=id patient_segment=structure rendering_provider_segment=structure "
    "statement_period_start_segment=structure statement_period_end_segment=structure",
    "rows_claim_entities": "entity=clear type=clear last_name=name first_name=name "
    "identification_code_qualifier=clear identification_code=id",
    "rows_claim_references": "qualifier=clear value=id",
    "rows_claim_dates": "qualifier=clear date=date",
    "rows_claim_amounts": "qualifier=clear amount=clear",
    "rows_claim_adjustments": "group=clear code=clear amount=clear quantity=clear",
    "rows": "qualifier=clear code=clear modifier=clear charge_amount=clear paid_amount=clear "
    "allowed_units=clear billed_units=clear service_date_segment=structure "
    "service_period_start_segment=structure service_period_end_segment=structure",
    "rows_service_dates": "qualifier=clear date=date",
    "rows_service_amounts": "qualifier=clear amount=clear",
    "rows_adjustments": "group=clear code=clear amount=clear",
    "rows_adjustment_groups": "group=clear code=clear amount=clear quantity=clear",
    "rows_references": "qual=clear value=id",
    "rows_remarks": "qual=clear code=clear",
}
WORDS = {
    (table, column): word
    for table, pairs in EXPECTED.items()
    for column, word in (pair.split("=") for pair in pairs.split())
}

# The shortest original searched inside a clear cell or a diagnostic's text,
# as in the core's mask test; a date is compared with its own cell only.
SHORTEST = {"id": 6, "name": 3}

# Clear cells that equal a masked value in the data itself, by file: the
# rendering provider of these fixtures is the payee clinic, so NM103 of the
# NM1*82 repeats N1*PE02. Each entry counts (rows, distinct texts).
SAME_CLINIC = {(("rows_claim_entities", "last_name"), ("rows_organizations", "name")): (1, 1)}
COINCIDENCES = {
    "balanced_4010_sample.txt": SAME_CLINIC,
    "balanced_5010_sample.txt": SAME_CLINIC,
    "masked_findings_4010_sample.txt": SAME_CLINIC,
    "masked_findings_5010_sample.txt": SAME_CLINIC,
    "payer_technical_contact_4010_sample.txt": SAME_CLINIC,
}


def written_words():
    """Every column of the package and the word it writes, `structure` for a
    segment index."""
    tables = json.loads(PACKAGE)["spec"]["tables"]
    return {
        (table, column): STRUCTURE if source.get("segment_index") else source.get("phi")
        for table, definition in tables.items()
        if definition is not None
        for column, source in definition["columns"].items()
    }


def parse(name, mask=None):
    return oxedi.parse(read(name), spec=spec(), delimiters=delimiters_for(name), mask=mask)


def cells(result):
    for table in TABLES:
        for row, values in enumerate(pyarrow.table(result.tables[table]).to_pylist()):
            for column, value in values.items():
                yield table, column, row, value


def as_text(value):
    return value.decode() if isinstance(value, bytes) else "" if value is None else str(value)


def originals(plain):
    """Every non-empty value of a masked column, as text, with its word and
    the first column that read it; a date also as the file writes it."""
    found = {}
    for table, column, _, value in cells(plain):
        word = WORDS.get((table, column))
        if word in ("name", "id") and value:
            found.setdefault(as_text(value), (word, table, column))
        elif word == "date" and value:
            for text in (value.isoformat(), value.strftime("%Y%m%d"), value.strftime("%y%m%d")):
                found.setdefault(text, (word, table, column))
    return found


def contained(text, searched, lengths):
    """The originals of `searched` that `text` holds, window by window."""
    return {
        text[at:at + length]
        for length in lengths
        for at in range(len(text) - length + 1)
        if text[at:at + length] in searched
    }


def test_edi_835_parser_classifies_every_column():
    assert written_words() == WORDS
    assert len(WORDS) == 77
    assert set(EXPECTED) == set(TABLES)
    tables = parse("balanced_5010_sample.txt").tables
    for (table, column), word in WORDS.items():
        assert column in tables[table].columns, (table, column)
        assert word in ("clear", "name", "id", "date", STRUCTURE), (table, column, word)


def test_edi_835_parser_masked_hides_patient_values(file_name):
    plain, masked = parse(file_name), parse(file_name, oxedi.Mask(KEY))
    found = originals(plain)
    assert found, f"{file_name} has values to mask"
    searched = {
        text: origin for text, origin in found.items()
        if origin[0] != "date" and len(text) >= SHORTEST[origin[0]]
    }
    lengths = {len(text) for text in searched}
    leaks = defaultdict(set)
    for (table, column, row, value), (*_, before) in zip(cells(masked), cells(plain), strict=True):
        word, text = WORDS.get((table, column)), as_text(value)
        if word in ("name", "id"):
            assert not text or TOKEN.fullmatch(text), (table, column, row, text)
        elif word == "date":
            assert value == (before and before.replace(month=1, day=1)), (table, column, row)
        else:
            assert value == before, (table, column, row)
            for original in contained(text, searched, lengths):
                leaks[searched[original][1:], (table, column)].add((row, text))
    counted = {place: (len({row for row, _ in hits}), len({text for _, text in hits}))
               for place, hits in leaks.items()}
    assert counted == COINCIDENCES.get(file_name, {})
    for diagnostic in map(str, masked.diagnostics):
        for original in found:
            assert f'"{original}"' not in diagnostic, (original, diagnostic)
            assert len(original) < 6 or original not in diagnostic, (original, diagnostic)


def test_edi_835_parser_masks_the_patient_in_the_claim_entities():
    name = "balanced_5010_sample.txt"
    plain, masked = (
        pyarrow.table(result.tables["rows_claim_entities"]).to_pylist()
        for result in (parse(name), parse(name, oxedi.Mask(KEY)))
    )
    patients = [(before, after) for before, after in zip(plain, masked) if before["entity"] == b"QC"]
    assert patients
    for before, after in patients:
        for column in ("last_name", "first_name", "identification_code"):
            assert before[column], column
            assert TOKEN.fullmatch(after[column].decode()), (column, after[column])
