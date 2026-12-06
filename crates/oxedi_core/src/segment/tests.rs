use super::*;
use crate::delimiters::Delimiters;
use crate::delimiters::test_support::plain;
use crate::frame::Frame;
use std::borrow::Cow;

fn frame(body: &[u8]) -> Frame<'_> {
    Frame {
        raw: body,
        body,
        terminated: true,
    }
}

fn parsed(index: usize, body: &[u8]) -> Segment<'_> {
    Segment::parse(index, frame(body), &plain())
}

#[test]
fn parse_splits_id_and_elements() {
    let segment = parsed(7, b"ST*835*1234");
    assert_eq!(segment.index, 7);
    assert_eq!(segment.id, b"ST");
    assert_eq!(
        segment.elements,
        vec![
            Element::Simple(Cow::Borrowed(b"835")),
            Element::Simple(Cow::Borrowed(b"1234"))
        ]
    );
    assert!(segment.terminated);
}

#[test]
fn parse_of_empty_body_is_an_empty_segment() {
    let segment = parsed(0, b"");
    assert_eq!(segment.id, b"");
    assert!(segment.elements.is_empty());
    assert!(segment.is_empty());
}

#[test]
fn parse_keeps_trailing_empty_elements() {
    let segment = parsed(0, b"BPR*I**C");
    assert_eq!(segment.elements.len(), 3);
    assert_eq!(segment.element(2).and_then(Element::simple), Some(&b""[..]));
}

#[test]
fn element_is_one_based_like_x12() {
    let segment = parsed(0, b"CLP*123*1");
    assert_eq!(
        segment.element(1).and_then(Element::simple),
        Some(&b"123"[..])
    );
    assert_eq!(
        segment.element(2).and_then(Element::simple),
        Some(&b"1"[..])
    );
    assert_eq!(segment.element(0), None);
    assert_eq!(segment.element(3), None);
}

#[test]
fn component_is_one_based_and_component_one_of_a_simple_element_is_the_element() {
    let segment = parsed(0, b"XX*a*b:c");
    assert_eq!(segment.component(1, 1), Some(&b"a"[..]));
    assert_eq!(segment.component(1, 2), None);
    assert_eq!(segment.component(2, 2), Some(&b"c"[..]));
    assert_eq!(segment.component(2, 3), None);
    assert_eq!(segment.component(2, 0), None);
    assert_eq!(segment.component(0, 1), None);
    assert_eq!(segment.component(3, 1), None);
}

/// The bytes the serializer writes for `segment`: id, elements and
/// terminator, kept trailing separators, nothing from `raw`.
fn rebuilt(segment: &Segment<'_>, delims: &Delimiters) -> Vec<u8> {
    let mut out = Vec::new();
    let Ok(mut writer) =
        SegmentSerializer::begin(&mut out, delims.syntax(), Trailing::Keep, segment.id);
    for element in &segment.elements {
        let Ok(()) = writer.element();
        let parts: &[Cow<'_, [u8]>] = match element {
            Element::Simple(value) => std::slice::from_ref(value),
            Element::Composite(values) => values,
        };
        for (at, part) in parts.iter().enumerate() {
            if at > 0 {
                writer.component();
            }
            let Ok(()) = writer.value(part);
        }
    }
    let Ok(()) = writer.end();
    out
}

#[test]
fn a_parsed_segment_serializes_back_to_its_bytes_and_parses_again_equal() {
    let delims = plain().with_release(b'?');
    for body in [
        &b"SVC*HC:99213*100**12"[..],
        b"N1*A?*B?~C??D",
        b"NM1*QC*1*O?*NEIL*A?:B",
        b"SVC*HC:99213::*1**",
        b"LX",
    ] {
        let segment = Segment::parse(0, frame(body), &delims);
        let written = rebuilt(&segment, &delims);
        let mut expected = body.to_vec();
        expected.push(b'~');
        assert_eq!(written, expected, "{}", String::from_utf8_lossy(body));
        let again = Segment::parse(0, frame(&written[..written.len() - 1]), &delims);
        assert_eq!(again.elements, segment.elements);
    }
}

mod props {
    use super::*;
    use crate::tokenizer::Tokenizer;
    use proptest::prelude::*;

    const RELEASE: u8 = b'?';

    /// Bytes that are never a delimiter, so a value survives with or without a release byte.
    fn plain_value() -> impl Strategy<Value = Vec<u8>> {
        prop::collection::vec(
            any::<u8>().prop_filter("not a delimiter", |b| !b"*:~?".contains(b)),
            0..8,
        )
    }

    /// Any bytes at all, delimiters included: only a release byte can carry these.
    fn any_value() -> impl Strategy<Value = Vec<u8>> {
        prop::collection::vec(any::<u8>(), 0..8)
    }

    /// One value is a simple element; two or more are a composite.
    fn elements_from(values: Vec<Vec<Vec<u8>>>) -> Vec<Element<'static>> {
        values
            .into_iter()
            .map(|mut parts| {
                if parts.len() == 1 {
                    Element::Simple(Cow::Owned(parts.remove(0)))
                } else {
                    Element::Composite(parts.into_iter().map(Cow::Owned).collect())
                }
            })
            .collect()
    }

    /// The segment written by the serializer and read back by the tokenizer.
    fn round_trip(id: &[u8], elements: Vec<Element<'static>>, delims: Delimiters) {
        let segment = Segment {
            index: 0,
            raw: b"",
            id,
            elements: elements.clone(),
            terminated: true,
        };
        let written = rebuilt(&segment, &delims);
        let back: Vec<Segment<'_>> = Tokenizer::with_delimiters(&written, delims).collect();
        assert_eq!(back.len(), 1, "written bytes: {written:?}");
        assert_eq!(back[0].id, id);
        assert_eq!(back[0].elements, elements);
    }

    proptest! {
        #[test]
        fn write_then_tokenize_restores_id_and_elements(
            id in "[A-Z][A-Z0-9]{1,2}",
            values in prop::collection::vec(prop::collection::vec(plain_value(), 1..3), 0..6),
        ) {
            round_trip(id.as_bytes(), elements_from(values), plain());
        }

        #[test]
        fn with_a_release_byte_any_value_survives(
            id in "[A-Z][A-Z0-9]{1,2}",
            values in prop::collection::vec(prop::collection::vec(any_value(), 1..3), 0..6),
        ) {
            round_trip(id.as_bytes(), elements_from(values), plain().with_release(RELEASE));
        }

        /// Every segment the tokenizer reads from arbitrary bytes, whose id holds no
        /// structural byte, is written back to bytes that tokenize to the same id and elements.
        #[test]
        fn every_tokenized_segment_with_a_writable_id_round_trips(
            input in prop::collection::vec(any::<u8>(), 0..64),
            use_release in any::<bool>(),
        ) {
            let mut delims = plain();
            if use_release {
                delims = delims.with_release(RELEASE);
            }
            for segment in Tokenizer::with_delimiters(&input, delims) {
                if segment.id.iter().any(|&byte| delims.syntax().is_structural(byte)) {
                    continue;
                }
                let written = rebuilt(&segment, &delims);
                let back: Vec<Segment<'_>> =
                    Tokenizer::with_delimiters(&written, delims).collect();
                prop_assert_eq!(back.len(), 1, "written {:?}", written);
                prop_assert_eq!(back[0].id, segment.id, "written {:?}", written);
                prop_assert_eq!(&back[0].elements, &segment.elements, "written {:?}", written);
            }
        }
    }
}

#[test]
fn the_serializer_writes_no_trivia_from_raw() {
    let delims = plain();
    let segment = Segment::parse(
        0,
        Frame {
            raw: b"\nSE*2*1~",
            body: b"SE*2*1",
            terminated: true,
        },
        &delims,
    );
    assert_eq!(rebuilt(&segment, &delims), b"SE*2*1~");
}

#[test]
fn reparse_into_one_buffer_equals_a_fresh_parse_of_each_frame() {
    let delims = plain().with_release(b'?');
    // Long, then short, then composite, then simple at the composite's
    // position, then a composite with fewer components after a longer one,
    // an escaped value, an empty frame, and an unterminated last frame.
    let bodies: [&[u8]; 9] = [
        b"CLP*1*2*100*80**12*CLM*11*1*X*Y*Z",
        b"LX*1",
        b"SVC*HC:99213:25:59*100*80**1*HC:99214",
        b"SVC*99213*100",
        b"SVC*HC:99213:25:59:XU*1",
        b"SVC*AD:1",
        b"NM1*QC*1*O?*NEIL*A?:B",
        b"",
        b"SE*3*0001",
    ];
    let mut buffer = Segment::empty();
    for (index, body) in bodies.iter().enumerate() {
        let frame = Frame {
            raw: body,
            body,
            terminated: index + 1 < bodies.len(),
        };
        buffer.reparse(index, frame, &delims);
        assert_eq!(
            buffer,
            Segment::parse(index, frame, &delims),
            "frame {index}"
        );
    }
}

#[test]
fn reparse_overwrites_a_composite_slot_with_a_simple_value_and_back() {
    let delims = plain();
    let mut buffer = Segment::empty();
    buffer.reparse(0, frame(b"SVC*HC:1:2:3"), &delims);
    buffer.reparse(1, frame(b"SVC*HC"), &delims);
    assert_eq!(buffer.elements, vec![Element::Simple(Cow::Borrowed(b"HC"))]);
    buffer.reparse(2, frame(b"SVC*AD:9"), &delims);
    assert_eq!(
        buffer.elements,
        vec![Element::Composite(vec![
            Cow::Borrowed(&b"AD"[..]),
            Cow::Borrowed(&b"9"[..])
        ])]
    );
}

proptest::proptest! {
    #[test]
    fn reparse_of_any_frame_sequence_equals_fresh_parses(
        bodies in proptest::collection::vec(
            proptest::collection::vec(proptest::sample::select(b"AB1*:?".to_vec()), 0..24),
            1..12,
        ),
        release in proptest::bool::ANY,
    ) {
        let delims = if release {
            plain().with_release(b'?')
        } else {
            plain()
        };
        let mut buffer = Segment::empty();
        for (index, body) in bodies.iter().enumerate() {
            buffer.reparse(index, frame(body), &delims);
            proptest::prop_assert_eq!(&buffer, &Segment::parse(index, frame(body), &delims));
        }
    }
}

#[test]
fn leaf_reads_an_element_or_a_component_and_a_composite_at_its_first_component() {
    let segment = parsed(0, b"SV*HC:99213:*A**");
    assert_eq!(segment.leaf(1, None), Some(&b"HC"[..]));
    assert_eq!(segment.leaf(1, Some(1)), Some(&b"HC"[..]));
    assert_eq!(segment.leaf(1, Some(2)), Some(&b"99213"[..]));
    assert_eq!(segment.leaf(1, Some(3)), Some(&b""[..]));
    assert_eq!(segment.leaf(1, Some(4)), None);
    assert_eq!(segment.leaf(2, None), Some(&b"A"[..]));
    assert_eq!(segment.leaf(2, Some(1)), Some(&b"A"[..]));
    assert_eq!(segment.leaf(2, Some(2)), None);
    assert_eq!(segment.leaf(4, None), Some(&b""[..]));
    assert_eq!(segment.leaf(5, None), None);
    assert_eq!(segment.leaf(0, None), None);
}

#[test]
fn text_joins_a_composite_and_conditions_hold_on_simple_elements_only() {
    let segment = parsed(0, b"SV*HC:99213*A");
    let mut joined = Vec::new();
    assert_eq!(segment.text(1, b':', &mut joined), Some(&b"HC:99213"[..]));
    assert_eq!(segment.text(2, b':', &mut joined), Some(&b"A"[..]));
    assert_eq!(segment.text(3, b':', &mut joined), None);
    assert!(segment.holds(&[(2, b"A".to_vec())]));
    assert!(segment.holds(&[]));
    assert!(!segment.holds(&[(1, b"HC".to_vec())]));
    assert!(!segment.holds(&[(3, b"".to_vec())]));
}
