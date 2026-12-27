use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags};

/// Standard 16-byte SQLite 3 database file header prefix.
pub const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Errors returned by `show-storage` operations.
#[derive(Debug)]
pub enum StorageError {
    AlreadyExists(PathBuf),
    NotFound(PathBuf),
    InvalidDatabase(PathBuf),
    ReadOnly(PathBuf),
    NoActiveDatabase,
    Io(std::io::Error),
    Sqlite(rusqlite::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists(path) => {
                write!(
                    f,
                    "Path already exists and cannot be overwritten: {}",
                    path.display()
                )
            }
            Self::NotFound(path) => {
                write!(f, "Database file does not exist: {}", path.display())
            }
            Self::InvalidDatabase(path) => {
                write!(f, "File is not a valid SQLite database: {}", path.display())
            }
            Self::ReadOnly(path) => {
                write!(
                    f,
                    "Database file is read-only and cannot be opened for editing: {}",
                    path.display()
                )
            }
            Self::NoActiveDatabase => write!(f, "No show database is currently open."),
            Self::Io(err) => write!(f, "Filesystem error: {err}"),
            Self::Sqlite(err) => write!(f, "SQLite error: {err}"),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::Sqlite(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for StorageError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

/// Ensures a target database path uses the `.sqlite` extension when none is provided.
pub fn normalize_sqlite_path(path: &Path) -> PathBuf {
    if path.extension().is_none() {
        let mut os_path = path.as_os_str().to_os_string();
        os_path.push(".sqlite");
        PathBuf::from(os_path)
    } else {
        path.to_path_buf()
    }
}

fn verify_sqlite_header(path: &Path) -> Result<(), StorageError> {
    let mut file = File::open(path).map_err(|err| {
        if err.kind() == ErrorKind::NotFound {
            StorageError::NotFound(path.to_path_buf())
        } else {
            StorageError::Io(err)
        }
    })?;
    if !file.metadata()?.is_file() {
        return Err(StorageError::InvalidDatabase(path.to_path_buf()));
    }
    let mut header = [0u8; SQLITE_HEADER.len()];
    match file.read_exact(&mut header) {
        Ok(()) if &header == SQLITE_HEADER => Ok(()),
        Ok(()) => Err(StorageError::InvalidDatabase(path.to_path_buf())),
        Err(err) if err.kind() == ErrorKind::UnexpectedEof => {
            Err(StorageError::InvalidDatabase(path.to_path_buf()))
        }
        Err(err) => Err(StorageError::Io(err)),
    }
}

fn map_sqlite_open_error(path: &Path, err: rusqlite::Error) -> StorageError {
    match err.sqlite_error_code() {
        Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt) => {
            StorageError::InvalidDatabase(path.to_path_buf())
        }
        _ => StorageError::Sqlite(err),
    }
}

fn apply_connection_hardening(conn: &Connection) -> Result<(), StorageError> {
    // Connection-local hardening; does not modify database file bytes on open.
    conn.pragma_update(None, "trusted_schema", false)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    conn.pragma_update(None, "synchronous", "FULL")?;
    Ok(())
}

/// Handle to an open local SQLite show database.
#[derive(Debug)]
pub struct ShowDatabase {
    path: PathBuf,
    conn: Connection,
}

impl ShowDatabase {
    /// Opens and validates an existing SQLite show database without modifying its bytes.
    pub fn open_existing(path: &Path) -> Result<Self, StorageError> {
        verify_sqlite_header(path)?;

        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        let conn = Connection::open_with_flags(path, flags)
            .map_err(|err| map_sqlite_open_error(path, err))?;

        if conn.is_readonly(rusqlite::MAIN_DB)? {
            return Err(StorageError::ReadOnly(path.to_path_buf()));
        }

        apply_connection_hardening(&conn).map_err(|err| match err {
            StorageError::Sqlite(sqlite_err) => map_sqlite_open_error(path, sqlite_err),
            other => other,
        })?;

        conn.query_row("SELECT count(*) FROM sqlite_master;", [], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|err| map_sqlite_open_error(path, err))?;

        Ok(Self {
            path: path.to_path_buf(),
            conn,
        })
    }

    /// Creates a new valid SQLite show database without overwriting any existing file.
    pub fn create_new(path: &Path) -> Result<Self, StorageError> {
        let normalized = normalize_sqlite_path(path);

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }

        let claimed_file = options.open(&normalized).map_err(|err| {
            if err.kind() == ErrorKind::AlreadyExists {
                StorageError::AlreadyExists(normalized.clone())
            } else {
                StorageError::Io(err)
            }
        })?;
        drop(claimed_file);

        let init_result = (|| -> Result<Connection, StorageError> {
            let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
            let conn = Connection::open_with_flags(&normalized, flags)?;
            apply_connection_hardening(&conn)?;
            conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 0;")?;
            Ok(conn)
        })();

        match init_result {
            Ok(conn) => Ok(Self {
                path: normalized,
                conn,
            }),
            Err(err) => {
                if let Err(rm_err) = std::fs::remove_file(&normalized) {
                    return Err(StorageError::Io(rm_err));
                }
                Err(err)
            }
        }
    }

    /// Updates SQLite `user_version` immediately on the underlying database file.
    pub fn set_user_version(&self, version: i64) -> Result<(), StorageError> {
        self.conn.pragma_update(None, "user_version", version)?;
        Ok(())
    }

    /// Returns the filesystem path of the active show database.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Closes the active SQLite connection explicitly.
    pub fn close(self) -> Result<(), StorageError> {
        self.conn
            .close()
            .map_err(|(_, err)| StorageError::Sqlite(err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn create_new_sets_durability_and_round_trips_valid_header() {
        let dir = TempDir::new().expect("temp dir");
        let db = ShowDatabase::create_new(&dir.path().join("durability")).expect("create db");
        let created_path = db.path().to_path_buf();
        let journal_mode: String = db
            .conn
            .query_row("PRAGMA journal_mode;", [], |row| row.get(0))
            .expect("journal_mode");
        let synchronous: i64 = db
            .conn
            .query_row("PRAGMA synchronous;", [], |row| row.get(0))
            .expect("synchronous");
        assert_eq!(journal_mode.to_lowercase(), "delete");
        assert_eq!(synchronous, 2);

        db.close().expect("close created db");
        let bytes = std::fs::read(&created_path).expect("read created db");
        assert!(bytes.starts_with(SQLITE_HEADER));

        let reopened = ShowDatabase::open_existing(&created_path).expect("reopen created db");
        reopened.close().expect("close reopened db");
    }

    #[test]
    fn open_existing_sets_full_synchronous_and_persists_immediately() {
        let dir = TempDir::new().expect("temp dir");
        let db_path = dir.path().join("existing.sqlite");
        {
            let conn = Connection::open(&db_path).expect("seed db");
            conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 1;")
                .expect("seed pragmas");
        }
        let db = ShowDatabase::open_existing(&db_path).expect("open db");
        let synchronous: i64 = db
            .conn
            .query_row("PRAGMA synchronous;", [], |row| row.get(0))
            .expect("synchronous");
        assert_eq!(synchronous, 2);

        db.set_user_version(77).expect("immediate update");
        let reader = Connection::open(&db_path).expect("reader");
        let version: i64 = reader
            .query_row("PRAGMA user_version;", [], |row| row.get(0))
            .expect("read user_version");
        assert_eq!(version, 77);
    }

    #[test]
    fn open_existing_rejects_corrupt_header_missing_and_directory() {
        let dir = TempDir::new().expect("temp dir");

        let corrupt_path = dir.path().join("corrupt.sqlite");
        let mut corrupt_bytes = SQLITE_HEADER.to_vec();
        corrupt_bytes.extend_from_slice(&[0xFF; 64]);
        std::fs::write(&corrupt_path, &corrupt_bytes).expect("write corrupt");
        assert!(matches!(
            ShowDatabase::open_existing(&corrupt_path),
            Err(StorageError::InvalidDatabase(_))
        ));
        assert_eq!(
            std::fs::read(&corrupt_path).expect("read corrupt"),
            corrupt_bytes
        );

        let missing_path = dir.path().join("missing.sqlite");
        assert!(matches!(
            ShowDatabase::open_existing(&missing_path),
            Err(StorageError::NotFound(_))
        ));

        let subdir = dir.path().join("subdir.sqlite");
        std::fs::create_dir(&subdir).expect("create dir");
        assert!(matches!(
            ShowDatabase::open_existing(&subdir),
            Err(StorageError::InvalidDatabase(_)) | Err(StorageError::Io(_))
        ));
    }

    #[test]
    fn normalize_sqlite_path_and_create_new_extension_edge_cases() {
        assert_eq!(
            normalize_sqlite_path(Path::new("show.db")),
            PathBuf::from("show.db")
        );
        assert_eq!(
            normalize_sqlite_path(Path::new("dir.v1/show")),
            PathBuf::from("dir.v1/show.sqlite")
        );

        let dir = TempDir::new().expect("temp dir");
        let existing = dir.path().join("existing.sqlite");
        std::fs::write(&existing, b"keep me").expect("seed existing");
        let err = ShowDatabase::create_new(&dir.path().join("existing"))
            .expect_err("must refuse to overwrite existing.sqlite");
        assert!(matches!(err, StorageError::AlreadyExists(_)));
        assert_eq!(std::fs::read(&existing).expect("read existing"), b"keep me");
    }
}
