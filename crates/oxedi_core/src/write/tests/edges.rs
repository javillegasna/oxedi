//! The parent a read `edges` table gives an instance.

use crate::column::{Cell, Table, Tables};
use crate::spec::{EDGES_TABLE, EdgeColumn, Spec};
use crate::write::edges::read_edges;

#[test]
fn an_instance_finds_its_parent_and_the_row_of_its_edge() {
    let spec = Spec::builtin_835();
    let columns = EdgeColumn::ALL.map(|column| (column.name().to_owned(), column.kind()));
    let mut table = Table::new(EDGES_TABLE, columns);
    for (child, ordinal, parent, parent_ordinal) in [
        ("2100", 1, "2000", 1),
        ("2110", 2, "2100", 1),
        ("2110", 1, "2100", 1),
    ] {
        let row = [
            Cell::Binary(child.as_bytes()),
            Cell::Int64(ordinal),
            Cell::Binary(parent.as_bytes()),
            Cell::Int64(parent_ordinal),
            Cell::Binary(b"nesting"),
        ];
        assert_eq!(table.push_row(&row), Ok(()));
    }
    let id = |name| spec.loop_id(name).expect("the 835 defines it");
    let Ok(Some(lineage)) = read_edges(&spec, &Tables::new(vec![table])) else {
        panic!("the edges are well formed");
    };
    assert_eq!(lineage.parent(id("2110"), 1), Some((id("2100"), 1, 2)));
    assert_eq!(lineage.parent(id("2110"), 2), Some((id("2100"), 1, 1)));
    assert_eq!(lineage.parent(id("2100"), 1), Some((id("2000"), 1, 0)));
    assert_eq!(lineage.parent(id("2110"), 3), None);
    assert_eq!(lineage.parent(id("2000"), 1), None);
}
