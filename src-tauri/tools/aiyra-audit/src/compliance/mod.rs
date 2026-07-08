use crate::analyzers::AnalyzerResult;

pub struct PluginReport {
    pub plugin_name: String,
    pub result: AnalyzerResult,
}

pub struct OverallAuditScore {
    pub architecture_score: f64,
    pub security_score: f64,
    pub overall_score: f64,
    pub results: Vec<PluginReport>,
}

pub fn aggregate_results(reports: Vec<PluginReport>) -> OverallAuditScore {
    let mut total_score = 0.0;
    let mut arch_score = 0.0;
    let mut sec_score = 0.0;
    let mut arch_count = 0;
    let mut sec_count = 0;

    for report in &reports {
        let score_f64 = report.result.score as f64;
        total_score += score_f64;
        let lower_name = report.plugin_name.to_lowercase();

        if lower_name.contains("arch")
            || lower_name.contains("dependency")
            || lower_name.contains("file")
        {
            arch_score += score_f64;
            arch_count += 1;
        } else if lower_name.contains("sec") {
            sec_score += score_f64;
            sec_count += 1;
        } else {
            // Default to architecture if not specified
            arch_score += score_f64;
            arch_count += 1;
        }
    }

    let count = reports.len() as f64;
    let overall_score = if count > 0.0 {
        total_score / count
    } else {
        100.0
    };
    let architecture_score = if arch_count > 0 {
        arch_score / arch_count as f64
    } else {
        100.0
    };
    let security_score = if sec_count > 0 {
        sec_score / sec_count as f64
    } else {
        100.0
    };

    OverallAuditScore {
        architecture_score,
        security_score,
        overall_score,
        results: reports,
    }
}

pub fn has_critical_violations(score: &OverallAuditScore) -> bool {
    // Treat any violation from a dependency analyzer as critical for now
    // or just checking if any violations exist. The prompt says "if any critical violation is found (e.g. circular dependency)".
    score.results.iter().any(|report| {
        report
            .result
            .violations
            .iter()
            .any(|v| v.to_lowercase().contains("circular dependency"))
    })
}
