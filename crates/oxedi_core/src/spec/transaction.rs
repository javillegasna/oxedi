//! A file of another transaction set than the spec reads.

/// A file whose transaction header holds a code the spec does not read there
/// and which declares no version the spec covers, or one that both share: another transaction set or
/// guide than the spec reads. The spec does not say which element of its
/// header names the transaction set, so every element it restricts to codes
/// there counts; the X12 guides restrict the transaction set identifier only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherTransaction {
    /// 0-based index of the header segment in the file.
    pub segment: usize,
    /// The header's element, its segment id and 1-based position, e.g. `ST01`.
    pub at: String,
    /// The value the file holds there.
    pub found: String,
    /// The codes the spec reads there.
    pub codes: Box<[String]>,
    /// Where the spec reads the version a file declares, e.g. `GS08`.
    pub version_at: String,
    /// The versions the spec covers there.
    pub versions: Box<[String]>,
    /// Whether the file does declare one of those versions, which the
    /// transaction set it holds shares with the spec's.
    pub version_shared: bool,
}

impl std::error::Error for OtherTransaction {}
