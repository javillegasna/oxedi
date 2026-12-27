import os
from pathlib import Path

import pytest

# The variable is set when the tests run from a copy outside the repository.
CORE_TESTS = Path(
    os.environ.get(
        "OXEDI_CORE_TESTS",
        Path(__file__).resolve().parents[2] / "oxedi_core" / "tests",
    )
)
GOLDEN = CORE_TESTS / "golden" / "project"
# The goldens of oxedi.pyx12.validate: next to the tests and not under
# CORE_TESTS, so they travel with the suite when it runs from a copy.
PYX12_GOLDEN = Path(__file__).resolve().parent / "golden" / "pyx12"

# How to rewrite the goldens of oxedi.pyx12.validate.
REGENERATE = 'make sandbox CMD="UPDATE_GOLDEN=1 make py-test"'

FIXTURES = [
    "emedny_sample.txt",
    "united_healthcare_legacy_sample.txt",
    "multi_claim_sample.txt",
    "trizetto_sample.rmt",
    "blue_cross_nc_sample.txt",
    "balanced_5010_sample.txt",
    "balanced_4010_sample.txt",
    "edge_cases_5010_sample.txt",
    "edge_cases_4010_sample.txt",
    "masked_findings_5010_sample.txt",
    "masked_findings_4010_sample.txt",
    "payer_technical_contact_4010_sample.txt",
    "syntax_rules_5010.835",
]
# The synthetic 837P files, in a folder of their own so that nothing that
# reads every fixture as an 835 sees them.
FIXTURES_837P = [
    "subscriber_claims.837",
    "patient_claims.837",
    "two_subscribers.837",
    "service_lines.837",
    "several_codes.837",
    "two_transactions.837",
    "two_billing_providers.837",
    "claim_repeats.837",
    "other_payers.837",
    "line_repeats.837",
    "line_adjudication.837",
    "two_groups.837",
]
# The 837P files that break a rule on purpose.
FIXTURES_837P_FAULTS = ["hierarchy_faults.837"]
# The files of the guides read into automatic tables only.
FIXTURES_GUIDES = ["acknowledgment_5010.999", "eligibility_4010.271", "status_4010.277"]
SAMPLES = [
    "edi835_test_davisvision.RMT",
    "edi835_test_eyemed.RMT",
    "edi835_test_file.RMT",
    "edi835_test_not_available_claim_id.RMT",
    "edi835_test_united.rmt",
    "edi835_test_versant.RMT",
]
ALL_FILES = FIXTURES + SAMPLES
SUMMARY_ONLY = {"edi835_test_united.rmt", "edi835_test_versant.RMT"}
NO_ISA = {"blue_cross_nc_sample.txt"}
LARGEST = "edi835_test_united.rmt"
# The files oxedi.pyx12.validate accepts.
VALIDATED = [name for name in ALL_FILES if name not in NO_ISA]


def path_of(name):
    folder = "fixtures" if name in FIXTURES else "samples"
    return CORE_TESTS / folder / name


def path_837p(name):
    return CORE_TESTS / "fixtures" / "837p" / name


def path_guide(name):
    return CORE_TESTS / "fixtures" / "guides" / name


def read(name):
    return path_of(name).read_bytes()


@pytest.fixture(params=ALL_FILES)
def file_name(request):
    return request.param


def delimiters_for(name):
    import oxedi

    return oxedi.Delimiters() if name in NO_ISA else oxedi.DelimitersAuto.FROM_HEADER


def pyx12_golden(name):
    return PYX12_GOLDEN / f"{name}.json"


def parse_named(name):
    import oxedi

    return oxedi.parse(read(name), delimiters=delimiters_for(name))
