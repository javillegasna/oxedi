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
fn the_names_are_diagnostics_file_segments_elements_and_a_star() {
    let names = ReservedTable::ALL.map(ReservedTable::name);
    assert_eq!(names, ["diagnostics", "file", "segments", "elements", "*"]);
}
