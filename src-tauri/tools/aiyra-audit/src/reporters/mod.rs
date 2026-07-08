use crate::compliance::OverallAuditScore;

pub struct MarkdownReporter;

impl MarkdownReporter {
    pub fn generate_report(score: &OverallAuditScore) -> String {
        let mut report = String::new();
        report.push_str("# AIYRA Audit Report\n\n");
        report.push_str("## Overall Scores\n");
        report.push_str(&format!(
            "- **Architecture:** {:.2}%\n",
            score.architecture_score
        ));
        report.push_str(&format!("- **Security:** {:.2}%\n", score.security_score));
        report.push_str(&format!("- **Overall:** {:.2}%\n\n", score.overall_score));

        report.push_str("## Plugin Results\n");
        for report_item in &score.results {
            report.push_str(&format!("### {}\n", report_item.plugin_name));
            report.push_str(&format!("- **Score:** {}%\n", report_item.result.score));
            if report_item.result.violations.is_empty() {
                report.push_str("- No violations found.\n\n");
            } else {
                report.push_str("- **Violations:**\n");
                for v in &report_item.result.violations {
                    let severity = if v.to_lowercase().contains("circular dependency") {
                        "CRITICAL"
                    } else {
                        "WARNING"
                    };
                    report.push_str(&format!("  - [{}]: {}\n", severity, v));
                }
                report.push_str("\n");
            }
        }

        report
    }

    pub fn print_report(score: &OverallAuditScore) {
        let report = Self::generate_report(score);
        println!("{}", report);
    }
}
