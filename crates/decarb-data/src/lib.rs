//! Data ingestion and storage for DecarbPlatform
//!
//! This crate provides data source abstractions and storage layers.
//! Current version includes stub implementations to be expanded.

pub mod source;

pub use source::{DataRecord, DataSource, DataSourceError};

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
