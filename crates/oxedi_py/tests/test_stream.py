import json
import subprocess
import sys
import threading
import time
from pathlib import Path

import pyarrow as pa
import pytest

import oxedi
from conftest import LARGEST, delimiters_for, parse_named, path_837p, read
from test_auto import PROFESSIONAL, refused


def repeated(name: str, copies: int) -> bytes:
    """The file with its transaction written `copies` times."""
    data = read(name)
    start = data.index(b"ST*")
    end = data.index(b"~", data.index(b"SE*")) + 1
    return b"".join([data[:start]] + [data[start:end]] * copies + [data[end:]])


def row_counts(tables) -> dict:
    return {name: len(tables[name]) for name in tables}


@pytest.mark.parametrize("by", ["transaction", "2100"])
def test_batches_add_up_to_one_parse(file_name, by):
    whole = parse_named(file_name)
    totals = {name: 0 for name in whole.tables}
    diagnostics = []
    for batch in oxedi.stream(read(file_name), by=by, delimiters=delimiters_for(file_name)):
        for name, rows in row_counts(batch.tables).items():
            totals[name] += rows
        diagnostics.extend(str(d) for d in batch.diagnostics)
    assert totals == row_counts(whole.tables)
    assert diagnostics == [str(d) for d in whole.diagnostics]


def test_one_batch_per_transaction():
    batches = list(oxedi.stream(repeated(LARGEST, 3)))
    assert [len(b.tables["payments"]) for b in batches] == [1, 1, 1, 0]
    assert [len(b.tables["claims"]) for b in batches] == [1332, 1332, 1332, 0]
    # The group still says it holds one transaction; that is found at GE, after the last one.
    assert [[d.kind for d in b.diagnostics] for b in batches] == [[], [], [], ["ControlCountMismatch"]]


def test_a_batch_holds_the_edges_of_the_instances_that_opened_in_it():
    batches = list(oxedi.stream(read("balanced_5010_sample.txt"), by="2100"))
    edges = [pa.table(batch.tables["edges"]).to_pylist() for batch in batches]
    claim_edges = [
        [(e["child_ordinal"], e["parent_ordinal"]) for e in rows if e["child_loop"] == b"2100"]
        for rows in edges
    ]
    # Each claim edge arrives with its claim, naming the claim group (loop 2000) it sits in.
    assert claim_edges == [[(1, 1), (2, 1)], [], [(3, 2), (4, 2)], [], []]
    # The payment's row comes in the last batch; the edges that name it come before.
    to_payment = [
        [e["child_loop"] for e in rows if e["parent_loop"] == b"transaction"] for rows in edges
    ]
    assert to_payment == [[b"1000A", b"1000B", b"2000"], [b"2000"], [], [], []]
    assert [len(batch.tables["payments"]) for batch in batches] == [0, 0, 0, 0, 1]


def test_batches_render_as_the_whole_file_does():
    data = read("emedny_sample.txt")
    (batch,) = list(oxedi.stream(data))
    assert batch.tables.render() == oxedi.parse(data).tables.render()


def test_an_unknown_loop_names_the_loops_of_the_spec():
    with pytest.raises(ValueError) as raised:
        oxedi.stream(read(LARGEST), by="claim")
    assert str(raised.value) == (
        'stream by "claim": the spec has no such loop; its loops are 1000A, 1000B, 2000, 2100, 2110, group, interchange, transaction'
    )


# Runs in a fresh interpreter and reads the peak resident set (VmHWM) of
# that process alone: ru_maxrss would also count the parent's at fork time.
MEASURE = """
import json, sys
sys.path.insert(0, {tests!r})
import oxedi
from test_stream import repeated

def peak():
    with open("/proc/self/status") as status:
        line = next(line for line in status if line.startswith("VmHWM:"))
    return int(line.split()[1]) * 1024

data = repeated("edi835_test_united.rmt", {copies})
before = peak()
if {mode!r} == "parse":
    result = oxedi.parse(data)
else:
    for batch in oxedi.stream(data):
        pass
print(json.dumps({{"input": len(data), "extra": peak() - before}}))
"""


def peak_over_baseline(mode: str, copies: int) -> dict:
    code = MEASURE.format(tests=str(Path(__file__).parent), copies=copies, mode=mode)
    out = subprocess.run([sys.executable, "-c", code], check=True, capture_output=True, text=True)
    return json.loads(out.stdout)


@pytest.mark.skipif(sys.platform != "linux", reason="reads /proc/self/status")
def test_streaming_holds_one_transaction_not_the_file():
    parse = peak_over_baseline("parse", 20)
    stream = peak_over_baseline("stream", 20)
    mib = 1024 * 1024
    # Both copy the input once; beyond that copy, stream holds the rows of
    # one transaction and parse holds every row and every segment's span.
    stream_beyond = stream["extra"] - stream["input"]
    parse_beyond = parse["extra"] - parse["input"]
    # What is measured: the peak resident set beyond the input copy while 20
    # copies of the file stream, which holds the rows of one transaction (the
    # edges included) and the room each table keeps for its next batch; 9.64
    # to 9.68 MiB in the Linux sandbox (make sandbox). The bound of 10 MiB sits
    # just above it, so streaming that held more than one transaction's rows,
    # or kept room for more, fails; parse holds four times more.
    assert stream_beyond < 10 * mib, (parse, stream)
    assert parse_beyond > 4 * max(stream_beyond, mib), (parse, stream)


def test_parse_lets_other_threads_run():
    data = repeated(LARGEST, 2)
    oxedi.parse(data)
    parsing = threading.Event()
    done = threading.Event()
    duration = []

    def worker():
        parsing.set()
        try:
            start = time.perf_counter()
            oxedi.parse(data)
            duration.append(time.perf_counter() - start)
        finally:
            done.set()

    thread = threading.Thread(target=worker)
    thread.start()
    parsing.wait()
    iterations = 0
    last = time.perf_counter()
    largest_gap = 0.0
    # A held GIL would stall this loop for the whole parse, so one gap close to
    # the parse's duration exposes it; a scheduler stall on a loaded runner is
    # a fraction of that, hence the half.
    while not done.is_set():
        now = time.perf_counter()
        largest_gap = max(largest_gap, now - last)
        last = now
        iterations += 1
    thread.join()
    assert duration, "oxedi.parse raised in the worker thread"
    assert iterations > 100, (iterations, duration[0])
    assert largest_gap < duration[0] / 2, (largest_gap, duration[0])


def test_a_stream_advanced_from_two_threads_names_the_rule():
    data = repeated(LARGEST, 10)
    expected = sum(1 for _ in oxedi.stream(data, by="2100"))
    stream = oxedi.stream(data, by="2100")
    barrier = threading.Barrier(2)
    messages = []
    unexpected = []
    batches = []

    def advance():
        barrier.wait()
        try:
            while True:
                try:
                    batches.append(next(stream))
                except StopIteration:
                    return
        except RuntimeError as err:
            messages.append(str(err))
        except BaseException as err:
            unexpected.append(err)

    threads = [threading.Thread(target=advance) for _ in range(2)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert not unexpected, unexpected
    assert messages
    assert set(messages) == {
        "Stream.__next__: this stream is already being advanced by another thread; "
        "a stream is advanced from one thread at a time"
    }
    # A thread that stopped on the error left the rest to the other one.
    assert len(batches) == expected


def test_batches_concatenated_in_polars_equal_the_parsed_table():
    import polars as pl

    data = repeated(LARGEST, 3)
    parts = [pl.DataFrame(batch.tables["services"]) for batch in oxedi.stream(data, by="2100")]
    assert pl.concat(parts).equals(pl.DataFrame(oxedi.parse(data).tables["services"]))


def test_input_without_an_isa_raises_parse_error():
    with pytest.raises(oxedi.ParseError) as info:
        oxedi.stream(b"ST*835~")
    assert str(info.value) == (
        "input does not start with an ISA segment "
        "(found bytes [53 54 2a 38 33 35 7e])"
    )


def test_with_a_given_spec_an_unknown_loop_is_reported_before_the_input_is_read():
    with pytest.raises(ValueError) as info:
        oxedi.stream(b"ST*835~", spec=oxedi.Spec.builtin(), by="claim")
    assert not isinstance(info.value, oxedi.ParseError)
    assert str(info.value).startswith('stream by "claim": the spec has no such loop')


def test_from_file_the_header_is_read_before_the_loop():
    with pytest.raises(oxedi.ParseError):
        oxedi.stream(b"ST*835~", by="claim")


def test_the_default_is_the_innermost_envelope(file_name):
    data = read(file_name)
    delimiters = delimiters_for(file_name)
    default = oxedi.stream(data, delimiters=delimiters)
    named = oxedi.stream(data, by="transaction", delimiters=delimiters)
    assert [b.tables.render() for b in default] == [b.tables.render() for b in named]


def test_a_member_of_another_parameter_is_refused_by_stream():
    with pytest.raises(TypeError) as info:
        oxedi.stream(b"", by=oxedi.SpecAuto.FROM_FILE)
    assert str(info.value) == "must be a str or ByAuto.INNERMOST_ENVELOPE, not SpecAuto"
    assert info.value.__notes__ == ["while processing 'by'"]


def test_a_spec_without_an_envelope_loop_needs_a_named_loop():
    spec = oxedi.Spec.from_json('{"name": "t", "loops": {"a": {"trigger": {"segment": "HD"}}}}')
    with pytest.raises(ValueError) as info:
        oxedi.stream(b"", spec=spec)
    assert str(info.value) == (
        "stream the spec has no envelope loop (a loop whose end segment checks it) "
        "to cut batches at; name a loop"
    )


def test_the_batch_repr():
    (batch,) = list(oxedi.stream(read("emedny_sample.txt")))
    assert repr(batch) == (
        "Batch(tables=Tables(adjustments: 4 rows, claims: 3 rows, payments: 1 rows, "
        "provider_adjustments: 0 rows, services: 10 rows, edges: 18 rows), diagnostics=0)"
    )


def test_stream_fills_the_table_set_it_is_given():
    data = path_837p("two_subscribers.837").read_bytes()
    whole = oxedi.parse(data, tables=oxedi.TableSet.ALL)
    batches = list(oxedi.stream(data, by="2300", tables=oxedi.TableSet.ALL))
    claims = [pa.table(batch.tables["2300"]).column("claim_information_clm01").to_pylist() for batch in batches]
    assert [id_ for rows in claims for id_ in rows] == (
        pa.table(whole.tables["2300"]).column("claim_information_clm01").to_pylist()
    )
    assert sum(len(rows) for rows in claims) == 3
    # Every table holds its batch's rows only: the batches add up to the parse.
    totals = {name: sum(len(batch.tables[name]) for batch in batches) for name in whole.tables}
    assert totals == row_counts(whole.tables)


def refusals(data: bytes, **options) -> tuple[str, str]:
    """The text `parse` and `stream` refuse `data` with, in that order."""
    with pytest.raises(oxedi.ParseError) as parsed:
        oxedi.parse(data, **options)
    with pytest.raises(oxedi.ParseError) as streamed:
        oxedi.stream(data, **options)
    return str(parsed.value), str(streamed.value)


@pytest.mark.parametrize("version", oxedi.Version.all(), ids=str)
def test_a_stream_refuses_another_transaction_set_as_parse_does(version):
    texts = refusals(PROFESSIONAL, spec=oxedi.Spec.builtin(version))
    assert texts == (refused(version), refused(version))


def test_a_stream_of_an_837_no_built_in_declares_is_refused_by_the_default_835():
    institutional = PROFESSIONAL.replace(b"005010X222A1", b"005010X223A2")
    default = refused(oxedi.Version.V5010)
    assert refusals(institutional) == (default, default)


def test_a_stream_reads_a_wrong_transaction_code_under_the_specs_own_version():
    typo = PROFESSIONAL.replace(b"HC", b"HP").replace(b"005010X222A1", b"005010X221A1").replace(b"ST*837", b"ST*853")
    streamed = [str(d) for batch in oxedi.stream(typo) for d in batch.diagnostics]
    assert streamed == [str(d) for d in oxedi.parse(typo).diagnostics]
    assert any("ST01" in text for text in streamed), streamed
