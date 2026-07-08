use crate::graph::UniversalGraph;
use anyhow::Result;
use cargo_metadata::MetadataCommand;

pub fn parse_workspace_metadata(path: &str) -> Result<cargo_metadata::Metadata> {
    let metadata = MetadataCommand::new().manifest_path(path).exec()?;
    Ok(metadata)
}

pub fn map_metadata_to_graph(metadata: &cargo_metadata::Metadata, graph: &mut UniversalGraph) {
    if let Some(resolve) = &metadata.resolve {
        for node in &resolve.nodes {
            let pkg_id = node.id.to_string();
            if !graph.nodes.contains(&pkg_id) {
                graph.nodes.push(pkg_id.clone());
            }

            for dep in &node.dependencies {
                graph.edges.push((pkg_id.clone(), dep.to_string()));
            }
        }
    } else {
        for package in &metadata.packages {
            let pkg_name = package.name.clone();
            if !graph.nodes.contains(&pkg_name) {
                graph.nodes.push(pkg_name.clone());
            }
            for dep in &package.dependencies {
                graph.edges.push((pkg_name.clone(), dep.name.clone()));
            }
        }
    }
}
