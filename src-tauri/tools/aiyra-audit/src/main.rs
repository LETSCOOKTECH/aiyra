pub mod analyzers;
pub mod ci;
pub mod compliance;
pub mod graph;
pub mod parser;
pub mod reporters;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "aiyra-audit")]
#[command(about = "AIYRA Architecture Audit System", long_about = None)]
struct Cli {
    /// Enable strict mode (fail on any architectural violation)
    #[arg(long)]
    strict: bool,

    /// Audit for release mode
    #[arg(long)]
    release: bool,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    println!("AIYRA Architecture Audit System initialized.");

    if cli.strict {
        println!("Mode: Strict");
    } else if cli.release {
        println!("Mode: Release");
    } else {
        println!("Mode: Default (cargo aiyra audit)");
    }

    let mut graph = graph::UniversalGraph::new();

    match parser::metadata::parse_workspace_metadata("Cargo.toml") {
        Ok(metadata) => {
            parser::metadata::map_metadata_to_graph(&metadata, &mut graph);
            println!(
                "Graph constructed with {} nodes and {} edges.",
                graph.nodes.len(),
                graph.edges.len()
            );
        }
        Err(e) => {
            eprintln!("Failed to parse workspace metadata: {}", e);
        }
    }

    match parser::ast::parse_directory(std::path::Path::new("src")) {
        Ok(parsed_files) => {
            graph.files = parsed_files;
        }
        Err(e) => {
            eprintln!("Failed to parse directory: {}", e);
        }
    }

    let mut results: Vec<compliance::PluginReport> = vec![];

    let analyzers: Vec<(String, Box<dyn analyzers::Analyzer>)> = vec![
        (
            "FileAnalyzer".to_string(),
            Box::new(analyzers::file::FileAnalyzer),
        ),
        (
            "DependencyAnalyzer".to_string(),
            Box::new(analyzers::dependency::DependencyAnalyzer),
        ),
        (
            "DeadCodeAnalyzer".to_string(),
            Box::new(analyzers::dead_code::DeadCodeAnalyzer),
        ),
        (
            "PerformanceInspector".to_string(),
            Box::new(analyzers::perf_inspector::PerformanceInspector),
        ),
        (
            "CompatibilityInspector".to_string(),
            Box::new(analyzers::compat_inspector::CompatibilityInspector),
        ),
        (
            "DocumentationInspector".to_string(),
            Box::new(analyzers::doc_inspector::DocumentationInspector),
        ),
        (
            "SecurityInspector".to_string(),
            Box::new(analyzers::security_inspector::SecurityInspector),
        ),
        (
            "CoverageInspector".to_string(),
            Box::new(analyzers::coverage_inspector::CoverageInspector),
        ),
        (
            "RuntimeInspector".to_string(),
            Box::new(analyzers::runtime_inspector::RuntimeInspector),
        ),
    ];

    for (name, analyzer) in analyzers {
        let res = analyzer.analyze(&graph);
        let comp_res = compliance::PluginReport {
            plugin_name: name,
            result: res,
        };
        results.push(comp_res);
    }

    let score = compliance::aggregate_results(results);
    reporters::MarkdownReporter::print_report(&score);

    if cli.strict && compliance::has_critical_violations(&score) {
        eprintln!("Strict mode: Critical violations found. Failing audit.");
        std::process::exit(1);
    }

    if cli.release && score.overall_score < 95.0 {
        eprintln!(
            "Release mode: Overall score ({:.2}%) is below 95%. Failing audit.",
            score.overall_score
        );
        std::process::exit(1);
    }

    Ok(())
}
