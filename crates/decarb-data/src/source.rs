//! Data source trait and implementations (stub)

use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DataSourceError {
    #[error("Fetch failed: {0}")]
    FetchFailed(String),
    
    #[error("Parse error: {0}")]
    ParseError(String),
}

/// A data record from any source
#[derive(Debug, Clone)]
pub struct DataRecord {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub source: String,
    pub data: HashMap<String, f64>,
}

/// Common interface for data sources
#[async_trait::async_trait]
pub trait DataSource: Send + Sync {
    async fn fetch(&self) -> Result<Vec<DataRecord>, DataSourceError>;
    fn source_name(&self) -> &str;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    struct MockSource;
    
    #[async_trait::async_trait]
    impl DataSource for MockSource {
        async fn fetch(&self) -> Result<Vec<DataRecord>, DataSourceError> {
            Ok(vec![])
        }
        
        fn source_name(&self) -> &str {
            "mock"
        }
    }
    
    #[tokio::test]
    async fn test_mock_source() {
        let source = MockSource;
        let result = source.fetch().await;
        assert!(result.is_ok());
    }
}
