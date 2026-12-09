use crate::spec::ReservedTable;

#[test]
fn each_reserved_name_is_found_and_only_those() {
    for table in ReservedTable::ALL {
        assert_eq!(ReservedTable::of(table.name()), Some(table));
    }
    for other in ["", "claims", "edges", "File", "Diagnostics", "**"] {
        assert_eq!(ReservedTable::of(other), None, "{other:?}");
    }
}

#[test]
fn only_the_star_has_no_table_yet() {
    let without: Vec<_> = ReservedTable::ALL
        .into_iter()
        .filter(|t| !t.has_table())
        .collect();
    assert_eq!(without, [ReservedTable::Every]);
}

#[test]
fn the_names_are_diagnostics_file_segments_and_a_star() {
    let names = ReservedTable::ALL.map(ReservedTable::name);
    assert_eq!(names, ["diagnostics", "file", "segments", "*"]);
}
