use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags, Transaction, TransactionBehavior};

/// Standard 16-byte SQLite 3 database file header prefix.
pub const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Current show database schema version stored in `PRAGMA user_version`.
pub const CURRENT_SCHEMA_VERSION: i64 = 1;

const SCHEMA_V1_SQL: &str = r#"
CREATE TABLE show_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    next_car_number INTEGER NOT NULL CHECK (next_car_number >= 1),
    member_vehicle_fee_cents INTEGER NOT NULL CHECK (member_vehicle_fee_cents >= 0),
    non_member_vehicle_fee_cents INTEGER NOT NULL CHECK (non_member_vehicle_fee_cents >= 0),
    booth_space_fee_cents INTEGER NOT NULL CHECK (booth_space_fee_cents >= 0)
) STRICT;

CREATE TRIGGER show_settings_next_car_number_non_decreasing
BEFORE UPDATE OF next_car_number ON show_settings
WHEN NEW.next_car_number < OLD.next_car_number
BEGIN
    SELECT RAISE(ABORT, 'next_car_number must not decrease');
END;

INSERT INTO show_settings (
    id,
    next_car_number,
    member_vehicle_fee_cents,
    non_member_vehicle_fee_cents,
    booth_space_fee_cents
) VALUES (1, 1, 0, 0, 0);

CREATE TABLE tshirt_prices (
    size TEXT PRIMARY KEY NOT NULL CHECK (size IN ('S', 'M', 'L', 'XL', 'XXL', 'XXXL')),
    unit_price_cents INTEGER NOT NULL CHECK (unit_price_cents >= 0)
) STRICT;

INSERT INTO tshirt_prices (size, unit_price_cents) VALUES
    ('S', 0),
    ('M', 0),
    ('L', 0),
    ('XL', 0),
    ('XXL', 0),
    ('XXXL', 0);

CREATE TABLE people (
    id INTEGER PRIMARY KEY,
    first_name TEXT NOT NULL CHECK (length(trim(first_name)) > 0),
    last_name TEXT NOT NULL CHECK (length(trim(last_name)) > 0),
    street_address TEXT NOT NULL CHECK (length(trim(street_address)) > 0),
    city TEXT NOT NULL CHECK (length(trim(city)) > 0),
    state TEXT NOT NULL CHECK (length(trim(state)) > 0),
    zip TEXT NOT NULL CHECK (length(trim(zip)) > 0),
    phone TEXT NOT NULL CHECK (length(phone) = 10 AND phone NOT GLOB '*[^0-9]*'),
    email TEXT NOT NULL CHECK (length(trim(email)) > 0),
    is_club_member INTEGER NOT NULL CHECK (is_club_member IN (0, 1)),
    fees_paid_cents INTEGER NOT NULL DEFAULT 0 CHECK (fees_paid_cents >= 0)
) STRICT;

CREATE TABLE vehicles (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    car_number INTEGER NOT NULL UNIQUE CHECK (car_number >= 1),
    year INTEGER NOT NULL CHECK (year BETWEEN 1000 AND 9999),
    make TEXT NOT NULL CHECK (length(trim(make)) > 0),
    model TEXT NOT NULL CHECK (length(trim(model)) > 0),
    is_featured INTEGER NOT NULL CHECK (is_featured IN (0, 1))
) STRICT;

CREATE TABLE vendor_booths (
    id INTEGER PRIMARY KEY,
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL CHECK (quantity >= 1),
    company_name TEXT CHECK (company_name IS NULL OR length(trim(company_name)) > 0),
    description TEXT NOT NULL CHECK (length(trim(description)) > 0)
) STRICT;

CREATE TABLE tshirt_orders (
    person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
    size TEXT NOT NULL REFERENCES tshirt_prices(size) ON DELETE RESTRICT,
    quantity INTEGER NOT NULL CHECK (quantity >= 1),
    PRIMARY KEY (person_id, size)
) STRICT;
"#;

/// Errors returned by `show-storage` operations.
#[derive(Debug)]
pub enum StorageError {
    AlreadyExists(PathBuf),
    NotFound(PathBuf),
    InvalidDatabase(PathBuf),
    UnsupportedSchemaVersion { found: i64, supported: i64 },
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
            Self::UnsupportedSchemaVersion { found, supported } => {
                write!(
                    f,
                    "Database schema version {found} is newer than supported version {supported}."
                )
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
    conn.pragma_update(None, "foreign_keys", true)?;
    Ok(())
}

fn read_user_version(conn: &Connection) -> Result<i64, StorageError> {
    conn.query_row("PRAGMA user_version;", [], |row| row.get(0))
        .map_err(StorageError::Sqlite)
}

fn apply_migration_v1(tx: &Transaction<'_>) -> Result<(), StorageError> {
    tx.execute_batch(SCHEMA_V1_SQL)?;
    tx.pragma_update(None, "user_version", 1i64)?;
    Ok(())
}

fn migrate_to_current(path: &Path, conn: &mut Connection) -> Result<(), StorageError> {
    let current = read_user_version(conn)?;
    if current == CURRENT_SCHEMA_VERSION {
        return Ok(());
    }
    if current < 0 {
        return Err(StorageError::InvalidDatabase(path.to_path_buf()));
    }
    if current > CURRENT_SCHEMA_VERSION {
        return Err(StorageError::UnsupportedSchemaVersion {
            found: current,
            supported: CURRENT_SCHEMA_VERSION,
        });
    }

    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version = read_user_version(&tx)?;
    match version {
        v if v == CURRENT_SCHEMA_VERSION => {}
        v if v < 0 => return Err(StorageError::InvalidDatabase(path.to_path_buf())),
        v if v > CURRENT_SCHEMA_VERSION => {
            return Err(StorageError::UnsupportedSchemaVersion {
                found: v,
                supported: CURRENT_SCHEMA_VERSION,
            });
        }
        0 => apply_migration_v1(&tx)?,
        v => {
            return Err(StorageError::UnsupportedSchemaVersion {
                found: v,
                supported: CURRENT_SCHEMA_VERSION,
            });
        }
    }
    tx.commit()?;
    Ok(())
}

/// Handle to an open local SQLite show database.
#[derive(Debug)]
pub struct ShowDatabase {
    path: PathBuf,
    conn: Connection,
}

impl ShowDatabase {
    /// Opens and validates an existing SQLite show database.
    ///
    /// Databases already at `CURRENT_SCHEMA_VERSION` are opened without modifying file bytes.
    /// Lower schema versions are upgraded atomically inside a transaction.
    /// Higher unsupported schema versions are rejected without modifying file bytes.
    pub fn open_existing(path: &Path) -> Result<Self, StorageError> {
        verify_sqlite_header(path)?;

        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        let mut conn = Connection::open_with_flags(path, flags)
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

        migrate_to_current(path, &mut conn).map_err(|err| match err {
            StorageError::Sqlite(sqlite_err) => map_sqlite_open_error(path, sqlite_err),
            other => other,
        })?;

        Ok(Self {
            path: path.to_path_buf(),
            conn,
        })
    }

    /// Creates a new valid SQLite show database initialized to `CURRENT_SCHEMA_VERSION`
    /// without overwriting any existing file.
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
            let mut conn = Connection::open_with_flags(&normalized, flags)?;
            apply_connection_hardening(&conn)?;
            conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 0;")?;
            migrate_to_current(&normalized, &mut conn)?;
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

    /// Returns the database schema version from `PRAGMA user_version`.
    pub fn schema_version(&self) -> Result<i64, StorageError> {
        read_user_version(&self.conn)
    }

    /// Returns whether `PRAGMA foreign_keys` is currently enabled on this connection.
    pub fn foreign_keys_enabled(&self) -> Result<bool, StorageError> {
        let enabled: i64 = self
            .conn
            .query_row("PRAGMA foreign_keys;", [], |row| row.get(0))?;
        Ok(enabled != 0)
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

    /// Returns a shared reference to the underlying SQLite connection.
    pub(crate) fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Returns a mutable reference to the underlying SQLite connection.
    pub(crate) fn connection_mut(&mut self) -> &mut Connection {
        &mut self.conn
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
    fn create_new_sets_durability_schema_and_round_trips_valid_header() {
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
        let foreign_keys: i64 = db
            .conn
            .query_row("PRAGMA foreign_keys;", [], |row| row.get(0))
            .expect("foreign_keys");
        assert_eq!(journal_mode.to_lowercase(), "delete");
        assert_eq!(synchronous, 2);
        assert_eq!(foreign_keys, 1);
        assert_eq!(
            db.schema_version().expect("version"),
            CURRENT_SCHEMA_VERSION
        );

        db.close().expect("close created db");
        let bytes = std::fs::read(&created_path).expect("read created db");
        assert!(bytes.starts_with(SQLITE_HEADER));

        let reopened = ShowDatabase::open_existing(&created_path).expect("reopen created db");
        assert!(reopened.foreign_keys_enabled().expect("reopened fk"));
        assert_eq!(
            std::fs::read(&created_path).expect("read after reopen"),
            bytes
        );
        reopened.close().expect("close reopened db");
    }

    #[test]
    fn open_existing_sets_full_synchronous_and_persists_immediately() {
        let dir = TempDir::new().expect("temp dir");
        let db_path = dir.path().join("existing.sqlite");
        ShowDatabase::create_new(&db_path)
            .expect("seed db")
            .close()
            .expect("close seed");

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
    fn open_existing_upgrades_v0_and_rejects_higher_version() {
        let dir = TempDir::new().expect("temp dir");
        let v0_path = dir.path().join("v0.sqlite");
        {
            let conn = Connection::open(&v0_path).expect("seed v0");
            conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 0;")
                .expect("init v0");
        }
        let upgraded = ShowDatabase::open_existing(&v0_path).expect("upgrade v0");
        assert_eq!(
            upgraded.schema_version().expect("version"),
            CURRENT_SCHEMA_VERSION
        );
        upgraded.close().expect("close upgraded");

        let v2_path = dir.path().join("v2.sqlite");
        {
            let conn = Connection::open(&v2_path).expect("seed v2");
            conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 2;")
                .expect("init v2");
        }
        let v2_bytes = std::fs::read(&v2_path).expect("read v2");
        let err = ShowDatabase::open_existing(&v2_path).expect_err("must reject v2");
        assert!(matches!(
            err,
            StorageError::UnsupportedSchemaVersion {
                found: 2,
                supported: 1
            }
        ));
        assert_eq!(std::fs::read(&v2_path).expect("read v2 after"), v2_bytes);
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
