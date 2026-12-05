//! A value a spec writes either as one text or as a list of texts.

use std::fmt;

use serde::de::{self, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// One text, or a list of texts, as the spec writes it; written back in the
/// form it was read, so a single text stays a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextOrList {
    /// A single text, e.g. `"82"`.
    Text(String),
    /// A list of texts, e.g. `["DN", "P3"]`, in the order written.
    List(Vec<String>),
}

impl TextOrList {
    /// The texts, a single text as a list of one.
    pub fn texts(&self) -> &[String] {
        match self {
            TextOrList::Text(text) => std::slice::from_ref(text),
            TextOrList::List(texts) => texts,
        }
    }
}

impl Serialize for TextOrList {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            TextOrList::Text(text) => serializer.serialize_str(text),
            TextOrList::List(texts) => serializer.collect_seq(texts),
        }
    }
}

// Read through the visitor rather than an untagged enum, so a refused value
// fails with this expectation at its own path.
impl<'de> Deserialize<'de> for TextOrList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TextOrListVisitor)
    }
}

struct TextOrListVisitor;

impl<'de> Visitor<'de> for TextOrListVisitor {
    type Value = TextOrList;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a text or a list of texts")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<TextOrList, E> {
        Ok(TextOrList::Text(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<TextOrList, E> {
        Ok(TextOrList::Text(text))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<TextOrList, A::Error> {
        let mut texts = Vec::new();
        while let Some(text) = items.next_element::<String>()? {
            texts.push(text);
        }
        Ok(TextOrList::List(texts))
    }
}
