use anyhow::Result;
use crate::scanner::finding::Finding;

pub struct JsonReporter;

impl JsonReporter {
    pub fn new() -> Self {
        JsonReporter
    }

    pub fn to_string(&self, findings: &[Finding]) -> Result<String> {
        Ok(serde_json::to_string_pretty(findings)?)
    }

    pub fn print(&self, findings: &[Finding]) -> Result<()> {
        println!("{}", self.to_string(findings)?);
        Ok(())
    }
}
