use super::{IDataReader, LogEntry, IAnalyzer, AnalysisResult};
use std::collections::HashMap;

/// Implementation of IDataReader for CSV files.
pub struct CSVReader {
    #[allow(dead_code)]
    path: String,
}

impl CSVReader {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
        }
    }
}

impl IDataReader for CSVReader {
    fn read_all(&self) -> Result<Vec<LogEntry>, String> {
        // Mock data
        let mut entries = Vec::new();
        for i in 0..10 {
            let mut entry = LogEntry::new(i * 1000);
            entry.add_signal("Speed", 50.0 + (i as f64 * 2.0));
            entry.add_signal("RPM", 2000.0 + (i as f64 * 100.0));
            entries.push(entry);
        }
        Ok(entries)
    }
}

/// Implementation of IAnalyzer for basic summary statistics.
pub struct SummaryAnalyzer;

impl IAnalyzer for SummaryAnalyzer {
    fn name(&self) -> String {
        "Summary Analyzer".to_string()
    }

    fn analyze(&self, entries: &[LogEntry]) -> AnalysisResult {
        let mut metrics = HashMap::new();
        let count = entries.len() as f64;
        
        if count > 0.0 {
            let mut total_speed = 0.0;
            let mut total_rpm = 0.0;
            for entry in entries {
                total_speed += entry.get_signal("Speed").cloned().unwrap_or(0.0);
                total_rpm += entry.get_signal("RPM").cloned().unwrap_or(0.0);
            }
            metrics.insert("Average Speed".to_string(), total_speed / count);
            metrics.insert("Average RPM".to_string(), total_rpm / count);
        }

        AnalysisResult {
            analyzer_name: self.name(),
            summary: format!("Processed {} log entries.", count),
            metrics,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyse::AnalysisManager;

    #[test]
    fn test_end_to_end_analysis() {
        let mut manager = AnalysisManager::new();
        let reader = CSVReader::new("test.csv");
        let analyzer = SummaryAnalyzer;

        manager.load_data(&reader).expect("Failed to load data");
        assert_eq!(manager.entry_count(), 10);

        let result = manager.run_analysis(&analyzer);
        assert_eq!(result.analyzer_name, "Summary Analyzer");
        assert!(result.metrics.contains_key("Average Speed"));
    }
}
