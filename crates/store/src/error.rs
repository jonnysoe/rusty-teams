pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("cannot create the data directory {path}: {source}")]
    DataDirectory {
        path: String,
        source: std::io::Error,
    },
    #[error("no platform data directory available")]
    NoDataDirectory,
    #[error("database schema version {found} is newer than this build supports ({supported})")]
    SchemaTooNew { found: i64, supported: i64 },
    #[error("image file cache: {0}")]
    ImageFiles(#[from] std::io::Error),
    #[error("cannot access Google Calendar credentials in the OS keyring")]
    GoogleCredentials,
    #[error("database lock poisoned")]
    Poisoned,
}

impl Error {
    pub fn is_corruption(&self) -> bool {
        matches!(
            self,
            Error::Sqlite(rusqlite::Error::SqliteFailure(code, _))
                if matches!(
                    code.code,
                    rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase
                )
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn identifies_corrupt_or_unrecognized_sqlite_databases() {
        for code in [rusqlite::ffi::SQLITE_CORRUPT, rusqlite::ffi::SQLITE_NOTADB] {
            let error = Error::Sqlite(rusqlite::Error::SqliteFailure(
                rusqlite::ffi::Error::new(code),
                None,
            ));
            assert!(error.is_corruption());
        }
    }

    #[test]
    fn does_not_classify_other_sqlite_errors_as_corruption() {
        let error = Error::Sqlite(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
            None,
        ));
        assert!(!error.is_corruption());
        assert!(
            !Error::SchemaTooNew {
                found: 43,
                supported: 42,
            }
            .is_corruption()
        );
    }
}
