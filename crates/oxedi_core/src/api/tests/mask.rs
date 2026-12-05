use std::sync::Arc;

use crate::api::{ReadOptions, mask_diagnostics, read};
use crate::diagnostic::{Diagnostic, Rule, SnipLevel};
use crate::document::Document;
use crate::mask::Mask;
use crate::process::Processor;
use crate::project::Projector;
use crate::spec::Spec;
use crate::spec_load::{Builtin, Version};
use crate::vocabulary::DateMode;

const FILE: &[u8] = include_bytes!("../../../tests/fixtures/masked_findings_5010_sample.txt");

fn mask() -> Mask {
    Mask::new(&[7u8; 32], DateMode::Year).unwrap()
}

#[test]
fn without_own_text_it_masks_as_the_projector() {
    let document = Document::parse(FILE).unwrap();
    let spec = &Builtin::fallback().spec;
    let (_, found) = Processor::run(spec, &document, None);
    let mask = mask();
    let mut expected = found.clone();
    Projector::new(spec, document.delimiters())
        .with_mask(&mask)
        .mask_found(&mut expected, &document);
    let mut masked = found;
    mask_diagnostics(&mut masked, &document, spec, &mask, &[]);
    assert_eq!(masked, expected);
}

#[test]
fn an_own_message_is_kept_and_its_datum_masked() {
    let document = Document::parse(FILE).unwrap();
    let spec = &Builtin::fallback().spec;
    let at = |raw: &[u8]| raw.windows(17).any(|w| w == b"NM1*QC*1*DOE*JANE");
    let segment = (0..document.len())
        .find(|&i| document.raw(i).is_some_and(at))
        .unwrap();
    let message = "the first name JANE is not accepted".to_string();
    let rule = Rule::External {
        origin: "tool".into(),
        code: None,
        message: message.clone(),
        level: SnipLevel::L1,
    };
    let found = Diagnostic::new(rule, Some(segment), Some(4), None, vec![], b"JANE".to_vec());
    let message_of = |d: &Diagnostic| match &d.rule {
        Rule::External { message, .. } => message.clone(),
        _ => String::new(),
    };
    let mut own = vec![found.clone()];
    mask_diagnostics(&mut own, &document, spec, &mask(), &[true]);
    assert_eq!(message_of(&own[0]), message);
    assert_ne!(own[0].datum, b"JANE");
    let mut foreign = vec![found];
    mask_diagnostics(&mut foreign, &document, spec, &mask(), &[false]);
    assert_ne!(message_of(&foreign[0]), message);
}

/// `subscriber_claims.837` with a subscriber's name past its length and a
/// member id where a code belongs.
fn broken_837p() -> Vec<u8> {
    let file = include_str!("../../../tests/fixtures/837p/subscriber_claims.837");
    let long_name = format!("NM1*IL*1*TESTPERSON{}*ALPHA", "Z".repeat(60));
    file.replacen("NM1*IL*1*TESTPERSON*ALPHA", &long_name, 1)
        .replacen("SBR*P*18*", "SBR*MBR000001*18*", 1)
        .into_bytes()
}

#[test]
fn a_spec_that_flags_no_place_masks_every_datum() {
    let bytes = broken_837p();
    let mask = mask();
    let options = ReadOptions {
        mask: Some(&mask),
        ..ReadOptions::<Arc<Spec>>::default()
    };
    let reading = read(&bytes[..], options).unwrap();
    assert!(!reading.spec.spec().masks_anything());
    let plain = read(&bytes[..], ReadOptions::<Arc<Spec>>::default()).unwrap();
    let written: Vec<&[u8]> = plain.diagnostics.iter().map(|d| &d.datum[..]).collect();
    let long_name = format!("TESTPERSON{}", "Z".repeat(60));
    assert_eq!(written, [b"MBR000001", long_name.as_bytes()]);
    assert_eq!(reading.diagnostics.len(), plain.diagnostics.len());
    for diagnostic in &reading.diagnostics {
        let datum = &diagnostic.datum;
        let held = datum.is_empty() || bytes.windows(datum.len()).any(|w| w == &datum[..]);
        assert!(!held, "{diagnostic}");
        assert!(
            !diagnostic.to_string().contains("TESTPERSON"),
            "{diagnostic}"
        );
    }
}

#[test]
fn a_spec_that_flags_no_place_masks_every_value_an_external_message_quotes() {
    let bytes = broken_837p();
    let document = Document::parse(&bytes[..]).unwrap();
    let spec = &Builtin::find("837", Version::V5010).unwrap().spec;
    let segment = (0..document.len())
        .find(|&i| document.segment(i).is_some_and(|s| s.id == b"DMG"))
        .unwrap();
    let rule = Rule::External {
        origin: "pyx12".into(),
        code: Some("8".into()),
        message: "DMG holds the birth date 19800101 for gender F".into(),
        level: SnipLevel::L2,
    };
    let mut found = vec![Diagnostic::new(
        rule,
        Some(segment),
        None,
        None,
        vec![],
        vec![],
    )];
    let mask = mask();
    Projector::new(spec, document.delimiters())
        .with_mask(&mask)
        .mask_found(&mut found, &document);
    let Rule::External { message, .. } = &found[0].rule else {
        panic!("not an external finding");
    };
    assert!(!message.contains("19800101"), "{message}");
    assert!(!message.contains(" F"), "{message}");
}
