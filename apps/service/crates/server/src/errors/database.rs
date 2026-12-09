use std::fmt;

#[derive(Debug)]
pub enum DatabaseError {
    NotFound,
    ConnectionPool(r2d2::Error),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DatabaseError::NotFound => write!(f, "Database error: Not found"),
            DatabaseError::ConnectionPool(e) => {
                write!(f, "Database error: Connection pool error: {}", e)
            }
            DatabaseError::Sqlite(e) => write!(f, "Database error: SQLite error: {}", e),
        }
    }
}

impl std::error::Error for DatabaseError {}

impl From<rusqlite::Error> for DatabaseError {
    fn from(err: rusqlite::Error) -> Self {
        match err {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            other => Self::Sqlite(other),
        }
    }
}

impl From<r2d2::Error> for DatabaseError {
    fn from(err: r2d2::Error) -> Self {
        Self::ConnectionPool(err)
    }
}
