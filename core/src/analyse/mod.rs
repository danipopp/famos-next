use std::collections::HashMap;

pub mod impls;

/// Represents a single data point from a vehicle log.
/// Encapsulates the state of a specific moment in time.
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: u64,
    pub signals: HashMap<String, f64>,
}

impl LogEntry {
    pub fn new(timestamp: u64) -> Self {
        Self {
            timestamp,
            signals: HashMap::new(),
        }
    }

    pub fn add_signal(&mut self, name: &str, value: f64) {
        self.signals.insert(name.to_string(), value);
    }

    pub fn get_signal(&self, name: &str) -> Option<&f64> {
        self.signals.get(name)
    }
}

/// Interface (Trait) for Data Readers.
/// Defines the behavior for loading vehicle data from various sources.
pub trait IDataReader {
    fn read_all(&self) -> Result<Vec<LogEntry>, String>;
}

/// Interface (Trait) for Analyzers.
/// Defines the behavior for processing a set of log entries.
pub trait IAnalyzer {
    fn name(&self) -> String;
    fn analyze(&self, entries: &[LogEntry]) -> AnalysisResult;
}

/// Encapsulates the outcome of an analysis.
#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub analyzer_name: String,
    pub summary: String,
    pub metrics: HashMap<String, f64>,
}

/// The Controller/Manager object.
/// Orchestrates the analysis process by delegating to Readers and Analyzers.
pub struct AnalysisManager {
    entries: Vec<LogEntry>,
}

impl AnalysisManager {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// High-level method to load data using any object that implements IDataReader.
    pub fn load_data(&mut self, reader: &dyn IDataReader) -> Result<(), String> {
        self.entries = reader.read_all()?;
        Ok(())
    }

    /// High-level method to run an analysis using any object that implements IAnalyzer.
    pub fn run_analysis(&self, analyzer: &dyn IAnalyzer) -> AnalysisResult {
        analyzer.analyze(&self.entries)
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}
