use super::StoryCatalog;

#[test]
fn each_catalog_page_materializes_its_required_nodes_and_complete_contract() {
    let mut failures = Vec::new();
    for example in StoryCatalog.examples() {
        let nodes = StoryCatalog::node_count(example.tree.root());
        if nodes < example.minimum_nodes || !example.contract.is_complete() {
            failures.push(format!(
                "{}: nodes={nodes}, minimum={}, contract={:?}",
                example.page, example.minimum_nodes, example.contract,
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
