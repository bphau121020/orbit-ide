use futures::executor::block_on;
use sqlez::{connection::Connection, domain::Domain, thread_safe_connection::ThreadSafeConnection};
use std::{
    collections::HashMap,
    fmt, fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

const MAX_TEXT_BYTES: usize = 256 * 1024;
const DB_INITIALIZE: &str = "PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;";
const CONNECTION_INITIALIZE: &str = "PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;";

const MIGRATIONS: &[&str] = &[
    r#"
CREATE TABLE orbit_store_meta (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);
INSERT INTO orbit_store_meta(key, value) VALUES ('schema_version', '1');
CREATE TABLE orbit_sessions (
    session_id INTEGER PRIMARY KEY NOT NULL,
    mode TEXT NOT NULL,
    selected_model TEXT,
    summary TEXT,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_turns (
    session_id INTEGER NOT NULL,
    turn_id INTEGER NOT NULL,
    prompt TEXT NOT NULL,
    response TEXT NOT NULL,
    state TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY(session_id, turn_id),
    FOREIGN KEY(session_id) REFERENCES orbit_sessions(session_id) ON DELETE CASCADE
);
CREATE TABLE orbit_tasks (
    task_id INTEGER PRIMARY KEY NOT NULL,
    session_id INTEGER,
    project_id TEXT NOT NULL,
    title TEXT NOT NULL,
    instructions TEXT NOT NULL,
    state TEXT NOT NULL,
    queue_order INTEGER NOT NULL,
    dependencies_json TEXT NOT NULL,
    unresolved_outcome INTEGER NOT NULL,
    created_at_ms INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_journal (
    task_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    action_id TEXT NOT NULL,
    status TEXT NOT NULL,
    durable_intent INTEGER NOT NULL,
    effect TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY(task_id, action_id)
);
CREATE TABLE orbit_quota_reservations (
    attempt_id INTEGER PRIMARY KEY NOT NULL,
    request_id INTEGER NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    state TEXT NOT NULL,
    unresolved INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE INDEX orbit_turns_session_order ON orbit_turns(session_id, turn_id);
CREATE INDEX orbit_tasks_queue_order ON orbit_tasks(queue_order, task_id);
CREATE INDEX orbit_journal_attempt ON orbit_journal(attempt_id);
"#,
    _MIGRATION_V2,
    r#"
ALTER TABLE orbit_runtime_ownership ADD COLUMN generation INTEGER NOT NULL DEFAULT 0;
UPDATE orbit_runtime_ownership SET generation = 1 WHERE generation = 0;
UPDATE orbit_store_meta SET value = '3' WHERE key = 'schema_version';
"#,
    r#"
ALTER TABLE orbit_sessions ADD COLUMN file_references_json TEXT NOT NULL DEFAULT '[]';
UPDATE orbit_store_meta SET value = '4' WHERE key = 'schema_version';
"#,
];

const _MIGRATION_V2: &str = r#"
CREATE TABLE orbit_requests (
    request_id INTEGER PRIMARY KEY NOT NULL,
    session_id INTEGER NOT NULL,
    turn_id INTEGER NOT NULL,
    task_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    network_attempt_id INTEGER NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    lifecycle TEXT NOT NULL,
    dispatch_authorized INTEGER NOT NULL,
    quota_reservation_id INTEGER NOT NULL,
    partial_response TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_network_attempts (
    network_attempt_id INTEGER PRIMARY KEY NOT NULL,
    request_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    state TEXT NOT NULL,
    unresolved INTEGER NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_request_lifecycle (
    request_id INTEGER NOT NULL,
    sequence INTEGER NOT NULL,
    lifecycle TEXT NOT NULL,
    partial_response TEXT NOT NULL,
    observed_at_ms INTEGER NOT NULL,
    PRIMARY KEY(request_id, sequence)
);
CREATE TABLE orbit_usage_events (
    event_id INTEGER PRIMARY KEY NOT NULL,
    request_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    lifecycle TEXT NOT NULL,
    input_tokens INTEGER,
    output_tokens INTEGER,
    total_tokens INTEGER,
    source TEXT NOT NULL,
    completeness TEXT NOT NULL,
    observed_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_checkpoints (
    checkpoint_id TEXT PRIMARY KEY NOT NULL,
    task_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    session_ref TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    payload_json TEXT NOT NULL,
    recovery_state TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_changes (
    change_id INTEGER PRIMARY KEY NOT NULL,
    session_id INTEGER NOT NULL,
    turn_id INTEGER NOT NULL,
    task_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    action_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    origin TEXT NOT NULL,
    disposition TEXT NOT NULL,
    path TEXT NOT NULL,
    secondary_path TEXT,
    original_content TEXT,
    original_revision TEXT,
    resulting_revision TEXT,
    updated_at_ms INTEGER NOT NULL
);
CREATE TABLE orbit_recovery (
    task_id INTEGER NOT NULL,
    attempt_id INTEGER NOT NULL,
    state TEXT NOT NULL,
    evidence_json TEXT NOT NULL,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY(task_id, attempt_id)
);
CREATE TABLE orbit_runtime_ownership (
    owner_id TEXT PRIMARY KEY NOT NULL,
    worker_id TEXT NOT NULL,
    process_id INTEGER NOT NULL,
    acquired_at_ms INTEGER NOT NULL,
    heartbeat_at_ms INTEGER NOT NULL,
    released_at_ms INTEGER
);
CREATE INDEX orbit_requests_task ON orbit_requests(task_id, updated_at_ms);
CREATE INDEX orbit_request_lifecycle_order ON orbit_request_lifecycle(request_id, sequence);
CREATE INDEX orbit_usage_request ON orbit_usage_events(request_id, event_id);
CREATE INDEX orbit_checkpoints_task ON orbit_checkpoints(task_id, sequence);
CREATE INDEX orbit_changes_task ON orbit_changes(task_id, updated_at_ms);
UPDATE orbit_store_meta SET value = '2' WHERE key = 'schema_version';
"#;

struct OrbitStoreDomain;

impl Domain for OrbitStoreDomain {
    const NAME: &str = "orbit_store";
    const MIGRATIONS: &[&str] = MIGRATIONS;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoreError {
    InvalidPath,
    Io(String),
    Database(String),
    Corrupt(String),
    Ownership(String),
    LimitExceeded(&'static str),
    Closed,
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath => {
                formatter.write_str("Orbit store path must be an absolute file path")
            }
            Self::Io(error) => write!(formatter, "Orbit store I/O error: {error}"),
            Self::Database(error) => write!(formatter, "Orbit store database error: {error}"),
            Self::Corrupt(error) => write!(formatter, "Orbit store integrity failure: {error}"),
            Self::Ownership(error) => write!(formatter, "Orbit store ownership rejected: {error}"),
            Self::LimitExceeded(field) => write!(formatter, "Orbit store limit exceeded: {field}"),
            Self::Closed => formatter.write_str("Orbit store is closed"),
        }
    }
}

impl std::error::Error for StoreError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionRecord {
    pub session_id: u64,
    pub mode: String,
    pub selected_model: Option<String>,
    pub summary: Option<String>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TurnRecord {
    pub session_id: u64,
    pub turn_id: u64,
    pub prompt: String,
    pub response: String,
    pub state: String,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskRecord {
    pub task_id: u64,
    pub session_id: Option<u64>,
    pub project_id: String,
    pub title: String,
    pub instructions: String,
    pub state: String,
    pub queue_order: u64,
    pub dependencies: Vec<u64>,
    pub unresolved_outcome: bool,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JournalRecord {
    pub task_id: u64,
    pub attempt_id: u64,
    pub action_id: String,
    pub status: String,
    pub durable_intent: bool,
    pub effect: String,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaReservationRecord {
    pub attempt_id: u64,
    pub request_id: u64,
    pub provider: String,
    pub model: String,
    pub state: String,
    pub unresolved: bool,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestRecord {
    pub request_id: u64,
    pub session_id: u64,
    pub turn_id: u64,
    pub task_id: u64,
    pub attempt_id: u64,
    pub network_attempt_id: u64,
    pub provider: String,
    pub model: String,
    pub lifecycle: String,
    pub dispatch_authorized: bool,
    pub quota_reservation_id: u64,
    pub partial_response: String,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkAttemptRecord {
    pub network_attempt_id: u64,
    pub request_id: u64,
    pub attempt_id: u64,
    pub provider: String,
    pub model: String,
    pub state: String,
    pub unresolved: bool,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestLifecycleRecord {
    pub request_id: u64,
    pub sequence: u64,
    pub lifecycle: String,
    pub partial_response: String,
    pub observed_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UsageEventRecord {
    pub event_id: u64,
    pub request_id: u64,
    pub attempt_id: u64,
    pub provider: String,
    pub model: String,
    pub lifecycle: String,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub source: String,
    pub completeness: String,
    pub observed_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckpointRecord {
    pub checkpoint_id: String,
    pub task_id: u64,
    pub attempt_id: u64,
    pub session_ref: String,
    pub sequence: u64,
    pub payload_json: String,
    pub recovery_state: String,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChangeRecord {
    pub change_id: u64,
    pub session_id: u64,
    pub turn_id: u64,
    pub task_id: u64,
    pub attempt_id: u64,
    pub action_id: String,
    pub kind: String,
    pub origin: String,
    pub disposition: String,
    pub path: String,
    pub secondary_path: Option<String>,
    pub original_content: Option<String>,
    pub original_revision: Option<String>,
    pub resulting_revision: Option<String>,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryRecord {
    pub task_id: u64,
    pub attempt_id: u64,
    pub state: String,
    pub evidence_json: String,
    pub updated_at_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnershipRecord {
    pub owner_id: String,
    pub worker_id: String,
    pub process_id: u64,
    pub acquired_at_ms: u64,
    pub heartbeat_at_ms: u64,
    pub released_at_ms: Option<u64>,
    pub generation: u64,
}

#[cfg(target_os = "windows")]
struct OwnershipGuard {
    handle: *mut std::ffi::c_void,
}

#[cfg(target_os = "windows")]
unsafe impl Send for OwnershipGuard {}

#[cfg(not(target_os = "windows"))]
struct OwnershipGuard;

#[cfg(target_os = "windows")]
impl Drop for OwnershipGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

#[derive(Clone)]
pub struct OrbitStore {
    connection: ThreadSafeConnection,
    path: PathBuf,
    ownership_guards: Arc<Mutex<HashMap<String, OwnershipGuard>>>,
}

impl fmt::Debug for OrbitStore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OrbitStore")
            .field("path", &self.path)
            .finish()
    }
}

impl OrbitStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        let path = path.as_ref();
        if !path.is_absolute() || path.as_os_str().is_empty() {
            return Err(StoreError::InvalidPath);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| StoreError::Io(error.to_string()))?;
        }
        let uri = path.to_str().ok_or(StoreError::InvalidPath)?.to_owned();
        let connection = block_on(
            ThreadSafeConnection::builder::<OrbitStoreDomain>(&uri, true)
                .with_db_initialization_query(DB_INITIALIZE)
                .with_connection_initialize_query(CONNECTION_INITIALIZE)
                .build(),
        )
        .map_err(|error| StoreError::Database(error.to_string()))?;
        let store = Self {
            connection,
            path: path.to_owned(),
            ownership_guards: Arc::new(Mutex::new(HashMap::new())),
        };
        store.integrity_check()?;
        Ok(store)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn close(self) -> Result<(), StoreError> {
        self.integrity_check()
    }

    pub fn integrity_check(&self) -> Result<(), StoreError> {
        let mut query = self
            .connection
            .select_row::<String>("PRAGMA integrity_check")
            .map_err(|error| StoreError::Database(error.to_string()))?;
        let result = query()
            .map_err(|error| StoreError::Database(error.to_string()))?
            .ok_or_else(|| StoreError::Corrupt("integrity_check returned no result".to_owned()))?;
        if result == "ok" {
            Ok(())
        } else {
            Err(StoreError::Corrupt(result))
        }
    }

    pub fn schema_version(&self) -> Result<u32, StoreError> {
        let mut query = self
            .connection
            .select_row::<String>("SELECT value FROM orbit_store_meta WHERE key = 'schema_version'")
            .map_err(|error| StoreError::Database(error.to_string()))?;
        let value = query()
            .map_err(|error| StoreError::Database(error.to_string()))?
            .ok_or_else(|| StoreError::Corrupt("schema version is missing".to_owned()))?;
        value
            .parse()
            .map_err(|_| StoreError::Corrupt("schema version is invalid".to_owned()))
    }

    pub fn save_session(&self, record: SessionRecord) -> Result<(), StoreError> {
        validate_text(&record.mode, "session mode")?;
        validate_optional_text(record.selected_model.as_deref(), "selected model")?;
        validate_optional_text(record.summary.as_deref(), "session summary")?;
        let selected_model = record.selected_model.unwrap_or_default();
        let summary = record.summary.unwrap_or_default();
        self.write(move |connection| {
            let mut statement = connection
                .exec_bound("INSERT INTO orbit_sessions(session_id, mode, selected_model, summary, created_at_ms, updated_at_ms) VALUES (?, ?, NULLIF(?, ''), NULLIF(?, ''), ?, ?) ON CONFLICT(session_id) DO UPDATE SET mode = excluded.mode, selected_model = excluded.selected_model, summary = excluded.summary, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.session_id, record.mode, selected_model, summary, record.created_at_ms, record.updated_at_ms))
        })
    }

    pub fn save_turn(&self, record: TurnRecord) -> Result<(), StoreError> {
        let prompt = redact_sensitive(&bounded_text(&record.prompt, "prompt")?);
        validate_optional_text(Some(&record.response), "response")?;
        let response = redact_sensitive(&record.response);
        validate_text(&record.state, "turn state")?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_turns(session_id, turn_id, prompt, response, state, created_at_ms, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(session_id, turn_id) DO UPDATE SET prompt = excluded.prompt, response = excluded.response, state = excluded.state, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.session_id, record.turn_id, prompt, response, record.state, record.created_at_ms, record.updated_at_ms))
        })
    }

    pub fn save_task(&self, record: TaskRecord) -> Result<(), StoreError> {
        self.save_task_with_turn(record, None)
    }

    pub fn save_task_with_turn(
        &self,
        record: TaskRecord,
        turn: Option<u64>,
    ) -> Result<(), StoreError> {
        let title = redact_sensitive(&bounded_text(&record.title, "task title")?);
        let instructions =
            redact_sensitive(&bounded_text(&record.instructions, "task instructions")?);
        validate_text(&record.project_id, "project id")?;
        validate_text(&record.state, "task state")?;
        let dependencies = serde_json::to_string(&record.dependencies)
            .map_err(|error| StoreError::Database(error.to_string()))?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_tasks(task_id, session_id, project_id, title, instructions, state, queue_order, dependencies_json, unresolved_outcome, created_at_ms, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, 0, 0) ON CONFLICT(task_id) DO UPDATE SET session_id = excluded.session_id, project_id = excluded.project_id, title = excluded.title, instructions = excluded.instructions, state = excluded.state, queue_order = excluded.queue_order, dependencies_json = excluded.dependencies_json")?;
            statement((record.task_id, record.session_id, record.project_id, title, instructions, record.state, record.queue_order, dependencies))?;
            let mut update = connection.exec_bound("UPDATE orbit_tasks SET unresolved_outcome = ?, created_at_ms = ?, updated_at_ms = ? WHERE task_id = ?")?;
            update((record.unresolved_outcome, record.created_at_ms, record.updated_at_ms, record.task_id))?;
            if let Some(turn)=turn {
                let mut insert=connection.exec_bound("INSERT INTO orbit_store_meta(key, value) VALUES (?, ?)")?;
                insert((format!("task-turn:{}",record.task_id),turn.to_string()))?;
            }
            Ok(())
        })
    }

    pub fn delete_task(&self, task_id: u64) -> Result<(), StoreError> {
        self.write(move |connection| {
            let mut statement =
                connection.exec_bound("DELETE FROM orbit_tasks WHERE task_id = ?")?;
            statement(task_id)
        })
    }

    pub fn save_journal(&self, record: JournalRecord) -> Result<(), StoreError> {
        let action_id = bounded_text(&record.action_id, "action id")?;
        let status = bounded_text(&record.status, "journal status")?;
        let effect = redact_sensitive(&bounded_text(&record.effect, "journal effect")?);
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_journal(task_id, attempt_id, action_id, status, durable_intent, effect, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(task_id, action_id) DO UPDATE SET attempt_id = excluded.attempt_id, status = excluded.status, durable_intent = excluded.durable_intent, effect = excluded.effect, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.task_id, record.attempt_id, action_id, status, record.durable_intent, effect, record.updated_at_ms))
        })
    }

    pub fn save_quota_reservation(&self, record: QuotaReservationRecord) -> Result<(), StoreError> {
        validate_text(&record.provider, "provider")?;
        validate_text(&record.model, "model")?;
        validate_text(&record.state, "reservation state")?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_quota_reservations(attempt_id, request_id, provider, model, state, unresolved, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(attempt_id) DO UPDATE SET request_id = excluded.request_id, provider = excluded.provider, model = excluded.model, state = excluded.state, unresolved = excluded.unresolved, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.attempt_id, record.request_id, record.provider, record.model, record.state, record.unresolved, record.updated_at_ms))
        })
    }

    pub fn save_request(&self, record: RequestRecord) -> Result<(), StoreError> {
        validate_text(&record.provider, "request provider")?;
        validate_text(&record.model, "request model")?;
        validate_text(&record.lifecycle, "request lifecycle")?;
        let partial_response = redact_sensitive(&bounded_text_allow_empty(
            &record.partial_response,
            "partial response",
        )?);
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_requests(request_id, session_id, turn_id, task_id, attempt_id, network_attempt_id, provider, model, lifecycle, dispatch_authorized, quota_reservation_id, partial_response, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'Started', 0, 0, '', 0) ON CONFLICT(request_id) DO UPDATE SET provider = excluded.provider, model = excluded.model")?;
            statement((record.request_id, record.session_id, record.turn_id, record.task_id, record.attempt_id, record.network_attempt_id, record.provider, record.model))?;
            let mut update = connection.exec_bound("UPDATE orbit_requests SET lifecycle = ?, dispatch_authorized = ?, quota_reservation_id = ?, partial_response = ?, updated_at_ms = ? WHERE request_id = ?")?;
            update((record.lifecycle, record.dispatch_authorized, record.quota_reservation_id, partial_response, record.updated_at_ms, record.request_id))
        })
    }

    pub fn authorize_dispatch(
        &self,
        request: RequestRecord,
        network: NetworkAttemptRecord,
        reservation: QuotaReservationRecord,
    ) -> Result<(), StoreError> {
        validate_text(&request.provider, "request provider")?;
        validate_text(&request.model, "request model")?;
        validate_text(&request.lifecycle, "request lifecycle")?;
        validate_text(&network.state, "network state")?;
        validate_text(&reservation.state, "reservation state")?;
        let partial_response = redact_sensitive(&bounded_text_allow_empty(
            &request.partial_response,
            "partial response",
        )?);
        self.write(move |connection| {
            let mut request_insert = connection.exec_bound("INSERT INTO orbit_requests(request_id, session_id, turn_id, task_id, attempt_id, network_attempt_id, provider, model, lifecycle, dispatch_authorized, quota_reservation_id, partial_response, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?, '', 0, 0, '', 0)")?;
            request_insert((request.request_id, request.session_id, request.turn_id, request.task_id, request.attempt_id, request.network_attempt_id, request.provider, request.model))?;
            let lifecycle = request.lifecycle.clone();
            let mut request_update = connection.exec_bound("UPDATE orbit_requests SET lifecycle = ?, dispatch_authorized = ?, quota_reservation_id = ?, partial_response = ?, updated_at_ms = ? WHERE request_id = ?")?;
            request_update((request.lifecycle, request.dispatch_authorized, request.quota_reservation_id, partial_response, request.updated_at_ms, request.request_id))?;
            let mut network_insert = connection.exec_bound("INSERT INTO orbit_network_attempts(network_attempt_id, request_id, attempt_id, provider, model, state, unresolved, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")?;
            network_insert((network.network_attempt_id, network.request_id, network.attempt_id, network.provider, network.model, network.state, network.unresolved, network.updated_at_ms))?;
            let mut reservation_insert = connection.exec_bound("INSERT INTO orbit_quota_reservations(attempt_id, request_id, provider, model, state, unresolved, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?)")?;
            reservation_insert((reservation.attempt_id, reservation.request_id, reservation.provider, reservation.model, reservation.state, reservation.unresolved, reservation.updated_at_ms))?;
            let mut lifecycle_insert = connection.exec_bound("INSERT INTO orbit_request_lifecycle(request_id, sequence, lifecycle, partial_response, observed_at_ms) VALUES (?, ?, ?, ?, ?)")?;
            lifecycle_insert((request.request_id, 0_u64, lifecycle, String::new(), request.updated_at_ms))
        })
    }

    pub fn mark_dispatch_boundary(
        &self,
        request_id: u64,
        network_attempt_id: u64,
        observed_at_ms: u64,
    ) -> Result<(), StoreError> {
        self.write(move |connection| {
            let mut request_update = connection.exec_bound("UPDATE orbit_requests SET lifecycle = 'DispatchBoundaryEntered', updated_at_ms = ? WHERE request_id = ? AND dispatch_authorized = 1")?;
            request_update((observed_at_ms, request_id))?;
            let mut network_update = connection.exec_bound("UPDATE orbit_network_attempts SET state = 'DispatchBoundaryEntered', updated_at_ms = ? WHERE network_attempt_id = ?")?;
            network_update((observed_at_ms, network_attempt_id))?;
            let mut lifecycle_insert = connection.exec_bound("INSERT INTO orbit_request_lifecycle(request_id, sequence, lifecycle, partial_response, observed_at_ms) VALUES (?, ?, ?, ?, ?)")?;
            lifecycle_insert((request_id, 1_u64, "DispatchBoundaryEntered".to_owned(), String::new(), observed_at_ms))
        })
    }

    pub fn update_network_attempt(
        &self,
        network_attempt_id: u64,
        state: String,
        unresolved: bool,
        updated_at_ms: u64,
    ) -> Result<(), StoreError> {
        validate_text(&state, "network state")?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("UPDATE orbit_network_attempts SET state = ?, unresolved = ?, updated_at_ms = ? WHERE network_attempt_id = ?")?;
            statement((state, unresolved, updated_at_ms, network_attempt_id))
        })
    }

    pub fn requests(&self) -> Result<Vec<RequestRecord>, StoreError> {
        let mut identity = self.connection.select::<(u64, u64, u64, u64, u64, u64, String, String)>("SELECT request_id, session_id, turn_id, task_id, attempt_id, network_attempt_id, provider, model FROM orbit_requests ORDER BY request_id").map_err(database_error)?;
        let identity = identity().map_err(database_error)?;
        let mut state = self.connection.select::<(u64, String, bool, u64, String, u64)>("SELECT request_id, lifecycle, dispatch_authorized, quota_reservation_id, partial_response, updated_at_ms FROM orbit_requests ORDER BY request_id").map_err(database_error)?;
        let state = state()
            .map_err(database_error)?
            .into_iter()
            .map(
                |(
                    request_id,
                    lifecycle,
                    dispatch_authorized,
                    quota_reservation_id,
                    partial_response,
                    updated_at_ms,
                )| {
                    (
                        request_id,
                        (
                            lifecycle,
                            dispatch_authorized,
                            quota_reservation_id,
                            partial_response,
                            updated_at_ms,
                        ),
                    )
                },
            )
            .collect::<HashMap<_, _>>();
        identity
            .into_iter()
            .map(
                |(
                    request_id,
                    session_id,
                    turn_id,
                    task_id,
                    attempt_id,
                    network_attempt_id,
                    provider,
                    model,
                )| {
                    let (
                        lifecycle,
                        dispatch_authorized,
                        quota_reservation_id,
                        partial_response,
                        updated_at_ms,
                    ) = state.get(&request_id).cloned().ok_or_else(|| {
                        StoreError::Corrupt(format!("missing request state for {request_id}"))
                    })?;
                    Ok(RequestRecord {
                        request_id,
                        session_id,
                        turn_id,
                        task_id,
                        attempt_id,
                        network_attempt_id,
                        provider,
                        model,
                        lifecycle,
                        dispatch_authorized,
                        quota_reservation_id,
                        partial_response,
                        updated_at_ms,
                    })
                },
            )
            .collect()
    }

    pub fn save_network_attempt(&self, record: NetworkAttemptRecord) -> Result<(), StoreError> {
        validate_text(&record.provider, "network provider")?;
        validate_text(&record.model, "network model")?;
        validate_text(&record.state, "network state")?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_network_attempts(network_attempt_id, request_id, attempt_id, provider, model, state, unresolved, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(network_attempt_id) DO UPDATE SET state = excluded.state, unresolved = excluded.unresolved, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.network_attempt_id, record.request_id, record.attempt_id, record.provider, record.model, record.state, record.unresolved, record.updated_at_ms))
        })
    }

    pub fn save_request_lifecycle(&self, record: RequestLifecycleRecord) -> Result<(), StoreError> {
        validate_text(&record.lifecycle, "request lifecycle")?;
        let partial_response = redact_sensitive(&bounded_text_allow_empty(
            &record.partial_response,
            "partial response",
        )?);
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT OR IGNORE INTO orbit_request_lifecycle(request_id, sequence, lifecycle, partial_response, observed_at_ms) VALUES (?, ?, ?, ?, ?)")?;
            statement((record.request_id, record.sequence, record.lifecycle, partial_response, record.observed_at_ms))
        })
    }

    pub fn update_request_lifecycle(
        &self,
        request_id: u64,
        lifecycle: String,
        partial_response: String,
        updated_at_ms: u64,
    ) -> Result<(), StoreError> {
        validate_text(&lifecycle, "request lifecycle")?;
        let partial_response = redact_sensitive(&bounded_text_allow_empty(
            &partial_response,
            "partial response",
        )?);
        self.write(move |connection| {
            let mut statement = connection.exec_bound(
                "UPDATE orbit_requests SET lifecycle = ?, partial_response = ?, updated_at_ms = ? WHERE request_id = ?",
            )?;
            statement((lifecycle, partial_response, updated_at_ms, request_id))
        })
    }

    pub fn save_usage_event(&self, record: UsageEventRecord) -> Result<(), StoreError> {
        validate_text(&record.provider, "usage provider")?;
        validate_text(&record.model, "usage model")?;
        validate_text(&record.lifecycle, "usage lifecycle")?;
        validate_text(&record.source, "usage source")?;
        validate_text(&record.completeness, "usage completeness")?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT OR IGNORE INTO orbit_usage_events(event_id, request_id, attempt_id, provider, model, lifecycle, input_tokens, output_tokens, source, completeness, observed_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'Unknown', 'Partial', 0)")?;
            statement((record.event_id, record.request_id, record.attempt_id, record.provider, record.model, record.lifecycle, record.input_tokens, record.output_tokens))?;
            let mut update = connection.exec_bound("UPDATE orbit_usage_events SET total_tokens = ?, source = ?, completeness = ?, observed_at_ms = ? WHERE event_id = ?")?;
            update((record.total_tokens, record.source, record.completeness, record.observed_at_ms, record.event_id))
        })
    }

    pub fn save_checkpoint(&self, record: CheckpointRecord) -> Result<(), StoreError> {
        validate_text(&record.checkpoint_id, "checkpoint id")?;
        validate_text(&record.session_ref, "checkpoint session")?;
        validate_text(&record.recovery_state, "checkpoint recovery state")?;
        let payload_json =
            redact_sensitive(&bounded_text(&record.payload_json, "checkpoint payload")?);
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_checkpoints(checkpoint_id, task_id, attempt_id, session_ref, sequence, payload_json, recovery_state, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(checkpoint_id) DO UPDATE SET payload_json = excluded.payload_json, recovery_state = excluded.recovery_state, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.checkpoint_id, record.task_id, record.attempt_id, record.session_ref, record.sequence, payload_json, record.recovery_state, record.updated_at_ms))
        })
    }

    pub fn checkpoints(&self) -> Result<Vec<CheckpointRecord>, StoreError> {
        let mut query = self
            .connection
            .select::<(String, u64, u64, String, u64, String, String, u64)>(
                "SELECT checkpoint_id, task_id, attempt_id, session_ref, sequence, payload_json, recovery_state, updated_at_ms FROM orbit_checkpoints ORDER BY task_id, sequence, checkpoint_id",
            )
            .map_err(database_error)?;
        query()
            .map(|rows| {
                rows.into_iter()
                    .map(
                        |(
                            checkpoint_id,
                            task_id,
                            attempt_id,
                            session_ref,
                            sequence,
                            payload_json,
                            recovery_state,
                            updated_at_ms,
                        )| CheckpointRecord {
                            checkpoint_id,
                            task_id,
                            attempt_id,
                            session_ref,
                            sequence,
                            payload_json,
                            recovery_state,
                            updated_at_ms,
                        },
                    )
                    .collect()
            })
            .map_err(database_error)
    }

    pub fn save_change(&self, record: ChangeRecord) -> Result<(), StoreError> {
        validate_text(&record.action_id, "change action")?;
        validate_text(&record.kind, "change kind")?;
        validate_text(&record.origin, "change origin")?;
        validate_text(&record.disposition, "change disposition")?;
        validate_text(&record.path, "change path")?;
        let original_content = record
            .original_content
            .map(|value| redact_sensitive(&value));
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_changes(change_id, session_id, turn_id, task_id, attempt_id, action_id, kind, origin, disposition, path, updated_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'Pending', '', 0) ON CONFLICT(change_id) DO UPDATE SET kind = excluded.kind, origin = excluded.origin")?;
            statement((record.change_id, record.session_id, record.turn_id, record.task_id, record.attempt_id, record.action_id, record.kind, record.origin))?;
            let mut update = connection.exec_bound("UPDATE orbit_changes SET disposition = ?, path = ?, secondary_path = ?, original_content = ?, original_revision = ?, resulting_revision = ?, updated_at_ms = ? WHERE change_id = ?")?;
            update((record.disposition, record.path, record.secondary_path, original_content, record.original_revision, record.resulting_revision, record.updated_at_ms, record.change_id))
        })
    }

    pub fn save_recovery(&self, record: RecoveryRecord) -> Result<(), StoreError> {
        validate_text(&record.state, "recovery state")?;
        let evidence_json = bounded_text(&record.evidence_json, "recovery evidence")?;
        self.write(move |connection| {
            let mut statement = connection.exec_bound("INSERT INTO orbit_recovery(task_id, attempt_id, state, evidence_json, updated_at_ms) VALUES (?, ?, ?, ?, ?) ON CONFLICT(task_id, attempt_id) DO UPDATE SET state = excluded.state, evidence_json = excluded.evidence_json, updated_at_ms = excluded.updated_at_ms")?;
            statement((record.task_id, record.attempt_id, record.state, evidence_json, record.updated_at_ms))
        })
    }

    pub fn changes(&self) -> Result<Vec<ChangeRecord>, StoreError> {
        let mut identity = self
            .connection
            .select::<(u64, u64, u64, u64, u64, String, String, String)>(
                "SELECT change_id, session_id, turn_id, task_id, attempt_id, action_id, kind, origin FROM orbit_changes ORDER BY change_id",
            )
            .map_err(database_error)?;
        let identity = identity().map_err(database_error)?;
        let mut details = self
            .connection
            .select::<(u64, String, String, Option<String>, Option<String>, Option<String>, Option<String>, u64)>(
                "SELECT change_id, disposition, path, secondary_path, original_content, original_revision, resulting_revision, updated_at_ms FROM orbit_changes ORDER BY change_id",
            )
            .map_err(database_error)?;
        let details = details()
            .map_err(database_error)?
            .into_iter()
            .map(
                |(
                    change_id,
                    disposition,
                    path,
                    secondary_path,
                    original_content,
                    original_revision,
                    resulting_revision,
                    updated_at_ms,
                )| {
                    (
                        change_id,
                        (
                            disposition,
                            path,
                            secondary_path,
                            original_content,
                            original_revision,
                            resulting_revision,
                            updated_at_ms,
                        ),
                    )
                },
            )
            .collect::<HashMap<_, _>>();
        identity
            .into_iter()
            .map(
                |(change_id, session_id, turn_id, task_id, attempt_id, action_id, kind, origin)| {
                    let (
                        disposition,
                        path,
                        secondary_path,
                        original_content,
                        original_revision,
                        resulting_revision,
                        _updated_at_ms,
                    ) = details.get(&change_id).cloned().ok_or_else(|| {
                        StoreError::Corrupt(format!("missing change details for {change_id}"))
                    })?;
                    Ok(ChangeRecord {
                        change_id,
                        session_id,
                        turn_id,
                        task_id,
                        attempt_id,
                        action_id,
                        kind,
                        origin,
                        disposition,
                        path,
                        secondary_path,
                        original_content,
                        original_revision,
                        resulting_revision,
                        updated_at_ms: _updated_at_ms,
                    })
                },
            )
            .collect()
    }

    pub fn acquire_ownership(&self, record: OwnershipRecord) -> Result<u64, StoreError> {
        validate_text(&record.owner_id, "owner id")?;
        validate_text(&record.worker_id, "worker id")?;
        let owner_id = record.owner_id.clone();
        if self
            .ownership_guards
            .lock()
            .map_err(|_| StoreError::Ownership("ownership guard lock poisoned".to_owned()))?
            .contains_key(&owner_id)
        {
            return Err(StoreError::Ownership(
                "runtime owner is already active".to_owned(),
            ));
        }
        let guard = acquire_ownership_guard(&self.path)?;
        let database_owner_id = owner_id.clone();
        let generation = self.write_value(move |connection| {
            let mut query = connection.select_bound::<String, (u64, u64, Option<u64>)>(
                "SELECT generation, process_id, released_at_ms FROM orbit_runtime_ownership WHERE owner_id = ?",
            )?;
            let previous = query(database_owner_id)?.into_iter().next();
            if previous.is_some_and(|(_, process_id, released)| {
                released.is_none() && process_id == std::process::id() as u64
            }) {
                return Err(anyhow::anyhow!("runtime owner is already active"));
            }
            let generation = previous
                .map(|(generation, _, _)| generation.saturating_add(1))
                .unwrap_or(1);
            let mut statement = connection.exec_bound("INSERT INTO orbit_runtime_ownership(owner_id, worker_id, process_id, acquired_at_ms, heartbeat_at_ms, released_at_ms, generation) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(owner_id) DO UPDATE SET worker_id = excluded.worker_id, process_id = excluded.process_id, acquired_at_ms = excluded.acquired_at_ms, heartbeat_at_ms = excluded.heartbeat_at_ms, released_at_ms = excluded.released_at_ms, generation = excluded.generation")?;
            statement((record.owner_id, record.worker_id, record.process_id, record.acquired_at_ms, record.heartbeat_at_ms, record.released_at_ms, generation))?;
            Ok(generation)
        }).map_err(|error| match error {
            StoreError::Database(message) if message.to_ascii_lowercase().contains("already active") || message.to_ascii_lowercase().contains("constraint") => {
                StoreError::Ownership("runtime owner is already active".to_owned())
            }
            other => other,
        })?;
        self.ownership_guards
            .lock()
            .map_err(|_| StoreError::Ownership("ownership guard lock poisoned".to_owned()))?
            .insert(owner_id, guard);
        Ok(generation)
    }

    pub fn validate_ownership(&self, owner_id: &str, generation: u64) -> Result<(), StoreError> {
        let mut query = self.connection.select_bound::<String, (u64, u64, Option<u64>)>(
            "SELECT generation, process_id, released_at_ms FROM orbit_runtime_ownership WHERE owner_id = ?",
        ).map_err(database_error)?;
        let row = query(owner_id.to_owned())
            .map_err(database_error)?
            .into_iter()
            .next();
        if row.is_some_and(|(stored_generation, _, released)| {
            stored_generation == generation && released.is_none()
        }) {
            Ok(())
        } else {
            Err(StoreError::Ownership(
                "stale runtime owner generation".to_owned(),
            ))
        }
    }

    pub fn heartbeat_ownership(
        &self,
        owner_id: &str,
        heartbeat_at_ms: u64,
    ) -> Result<(), StoreError> {
        let owner_id = owner_id.to_owned();
        self.write(move |connection| {
            let mut statement = connection.exec_bound("UPDATE orbit_runtime_ownership SET heartbeat_at_ms = ? WHERE owner_id = ? AND released_at_ms IS NULL")?;
            statement((heartbeat_at_ms, owner_id))
        })
    }

    pub fn release_ownership(&self, owner_id: &str, released_at_ms: u64) -> Result<(), StoreError> {
        self.release_ownership_generation(owner_id, None, released_at_ms)
    }

    pub fn release_ownership_generation(
        &self,
        owner_id: &str,
        generation: Option<u64>,
        released_at_ms: u64,
    ) -> Result<(), StoreError> {
        let owner_id = owner_id.to_owned();
        let database_owner_id = owner_id.clone();
        self.write(move |connection| {
            if let Some(generation) = generation {
                let mut statement = connection.exec_bound("UPDATE orbit_runtime_ownership SET released_at_ms = ? WHERE owner_id = ? AND generation = ? AND released_at_ms IS NULL")?;
                statement((released_at_ms, database_owner_id, generation))
            } else {
                let mut statement = connection.exec_bound("UPDATE orbit_runtime_ownership SET released_at_ms = ? WHERE owner_id = ? AND released_at_ms IS NULL")?;
                statement((released_at_ms, database_owner_id))
            }
        })?;
        self.ownership_guards
            .lock()
            .map_err(|_| StoreError::Ownership("ownership guard lock poisoned".to_owned()))?
            .remove(&owner_id);
        Ok(())
    }

    pub fn journals(&self) -> Result<Vec<JournalRecord>, StoreError> {
        let mut query = self
            .connection
            .select::<(u64, u64, String, String, bool, String, u64)>(
                "SELECT task_id, attempt_id, action_id, status, durable_intent, effect, updated_at_ms FROM orbit_journal ORDER BY updated_at_ms, task_id, action_id",
            )
            .map_err(database_error)?;
        query()
            .map(|rows| {
                rows.into_iter()
                    .map(
                        |(
                            task_id,
                            attempt_id,
                            action_id,
                            status,
                            durable_intent,
                            effect,
                            updated_at_ms,
                        )| JournalRecord {
                            task_id,
                            attempt_id,
                            action_id,
                            status,
                            durable_intent,
                            effect,
                            updated_at_ms,
                        },
                    )
                    .collect()
            })
            .map_err(database_error)
    }

    pub fn task_turns(&self) -> Result<Vec<(u64, u64)>, StoreError> {
        let mut query = self
            .connection
            .select::<(String, String)>(
                "SELECT substr(key,11),value FROM orbit_store_meta WHERE key LIKE 'task-turn:%'",
            )
            .map_err(database_error)?;
        query()
            .map_err(database_error)?
            .into_iter()
            .map(|(task, turn)| {
                let invalid = |_| StoreError::Corrupt("invalid task-turn binding".into());
                Ok((
                    task.parse().map_err(invalid)?,
                    turn.parse().map_err(invalid)?,
                ))
            })
            .collect()
    }

    pub fn session_files(&self, id: u64) -> Result<String, StoreError> {
        let mut query = self
            .connection
            .select_bound::<u64, String>(
                "SELECT file_references_json FROM orbit_sessions WHERE session_id = ?",
            )
            .map_err(database_error)?;
        query(id)
            .map_err(database_error)?
            .pop()
            .ok_or_else(|| StoreError::Corrupt("missing session".to_owned()))
    }

    pub fn save_session_files(&self, id: u64, files: String) -> Result<(), StoreError> {
        self.write(move |connection| {
            let mut update = connection.exec_bound(
                "UPDATE orbit_sessions SET file_references_json = ? WHERE session_id = ?",
            )?;
            update((files, id))
        })
    }

    pub fn save_session_model(&self, id: u64, model: Option<String>) -> Result<(), StoreError> {
        validate_optional_text(model.as_deref(), "selected model")?;
        self.write(move |connection| {
            let mut update = connection.exec_bound(
                "UPDATE orbit_sessions SET selected_model = NULLIF(?, '') WHERE session_id = ?",
            )?;
            update((model.unwrap_or_default(), id))
        })
    }

    pub fn sessions(&self) -> Result<Vec<SessionRecord>, StoreError> {
        let mut query = self.connection.select::<(u64, String, Option<String>, Option<String>, u64, u64)>("SELECT session_id, mode, selected_model, summary, created_at_ms, updated_at_ms FROM orbit_sessions ORDER BY session_id").map_err(database_error)?;
        query()
            .map(|rows| {
                rows.into_iter()
                    .map(
                        |(
                            session_id,
                            mode,
                            selected_model,
                            summary,
                            created_at_ms,
                            updated_at_ms,
                        )| SessionRecord {
                            session_id,
                            mode,
                            selected_model,
                            summary,
                            created_at_ms,
                            updated_at_ms,
                        },
                    )
                    .collect()
            })
            .map_err(database_error)
    }

    pub fn turns(&self, session_id: u64) -> Result<Vec<TurnRecord>, StoreError> {
        let mut query = self.connection.select_bound::<u64, (u64, String, String, String, u64, u64)>("SELECT turn_id, prompt, response, state, created_at_ms, updated_at_ms FROM orbit_turns WHERE session_id = ? ORDER BY turn_id").map_err(database_error)?;
        query(session_id)
            .map(|rows| {
                rows.into_iter()
                    .map(
                        |(turn_id, prompt, response, state, created_at_ms, updated_at_ms)| {
                            TurnRecord {
                                session_id,
                                turn_id,
                                prompt,
                                response,
                                state,
                                created_at_ms,
                                updated_at_ms,
                            }
                        },
                    )
                    .collect()
            })
            .map_err(database_error)
    }

    pub fn tasks(&self) -> Result<Vec<TaskRecord>, StoreError> {
        let mut query = self.connection.select::<(u64, Option<u64>, String, String, String, String, u64, String)>("SELECT task_id, session_id, project_id, title, instructions, state, queue_order, dependencies_json FROM orbit_tasks ORDER BY queue_order, task_id").map_err(database_error)?;
        let rows = query().map_err(database_error)?;
        let mut metadata_query = self
            .connection
            .select::<(u64, bool, u64, u64)>(
                "SELECT task_id, unresolved_outcome, created_at_ms, updated_at_ms FROM orbit_tasks",
            )
            .map_err(database_error)?;
        let metadata = metadata_query()
            .map_err(database_error)?
            .into_iter()
            .map(
                |(task_id, unresolved_outcome, created_at_ms, updated_at_ms)| {
                    (task_id, (unresolved_outcome, created_at_ms, updated_at_ms))
                },
            )
            .collect::<HashMap<_, _>>();
        rows.into_iter()
            .map(
                |(
                    task_id,
                    session_id,
                    project_id,
                    title,
                    instructions,
                    state,
                    queue_order,
                    dependencies_json,
                )| {
                    let dependencies = serde_json::from_str(&dependencies_json)
                        .map_err(|error| StoreError::Corrupt(error.to_string()))?;
                    let (unresolved_outcome, created_at_ms, updated_at_ms) =
                        metadata.get(&task_id).copied().ok_or_else(|| {
                            StoreError::Corrupt(format!("missing task metadata for {task_id}"))
                        })?;
                    Ok(TaskRecord {
                        task_id,
                        session_id,
                        project_id,
                        title,
                        instructions,
                        state,
                        queue_order,
                        dependencies,
                        unresolved_outcome,
                        created_at_ms,
                        updated_at_ms,
                    })
                },
            )
            .collect()
    }

    fn write<F>(&self, operation: F) -> Result<(), StoreError>
    where
        F: FnOnce(&Connection) -> anyhow::Result<()> + Send + 'static,
    {
        self.write_value(operation)
    }

    fn write_value<F, T>(&self, operation: F) -> Result<T, StoreError>
    where
        F: FnOnce(&Connection) -> anyhow::Result<T> + Send + 'static,
        T: Send + Sync + 'static,
    {
        block_on(self.connection.write(move |connection| {
            connection.with_savepoint("orbit_store_write", || operation(connection))
        }))
        .map_err(database_error)
    }
}

fn validate_text(value: &str, field: &'static str) -> Result<(), StoreError> {
    if value.is_empty() || value.len() > MAX_TEXT_BYTES {
        return Err(StoreError::LimitExceeded(field));
    }
    Ok(())
}

fn validate_optional_text(value: Option<&str>, field: &'static str) -> Result<(), StoreError> {
    if let Some(value) = value {
        if value.len() > MAX_TEXT_BYTES {
            return Err(StoreError::LimitExceeded(field));
        }
    }
    Ok(())
}

fn bounded_text(value: &str, field: &'static str) -> Result<String, StoreError> {
    validate_text(value, field)?;
    Ok(value.to_owned())
}

fn bounded_text_allow_empty(value: &str, field: &'static str) -> Result<String, StoreError> {
    if value.len() > MAX_TEXT_BYTES {
        return Err(StoreError::LimitExceeded(field));
    }
    Ok(value.to_owned())
}

fn redact_sensitive(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut bearer = false;
    for part in value.split_inclusive(char::is_whitespace) {
        let token = part.trim_end();
        if !token.is_empty() {
            let header = token.eq_ignore_ascii_case("bearer");
            if bearer
                || header
                || token.starts_with("sk-")
                || token.starts_with("gsk_")
                || token.starts_with("or-")
            {
                output.push_str("[REDACTED]");
            } else {
                output.push_str(token);
            }
            bearer = header;
        }
        output.push_str(&part[token.len()..]);
    }
    output
}

fn database_error(error: anyhow::Error) -> StoreError {
    StoreError::Database(error.to_string())
}

#[cfg(target_os = "windows")]
fn acquire_ownership_guard(path: &Path) -> Result<OwnershipGuard, StoreError> {
    use std::os::windows::io::AsRawHandle;
    const FILE_ID_INFO_CLASS: i32 = 18;
    #[repr(C)]
    #[derive(Default)]
    struct FileIdInfo {
        volume: u64,
        identifier: [u8; 16],
    }
    let file = fs::File::open(path).map_err(|error| StoreError::Io(error.to_string()))?;
    let mut info = FileIdInfo::default();
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            FILE_ID_INFO_CLASS,
            std::ptr::from_mut(&mut info).cast(),
            std::mem::size_of::<FileIdInfo>() as u32,
        )
    } == 0
    {
        return Err(StoreError::Ownership(
            "database identity unavailable".into(),
        ));
    }
    const ERROR_ALREADY_EXISTS: u32 = 183;
    let name = format!(
        "Global\\OrbitIDE-Runtime-{:016x}-{:032x}",
        info.volume,
        u128::from_le_bytes(info.identifier)
    );
    let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return Err(StoreError::Ownership(
            "runtime mutex creation failed".to_owned(),
        ));
    }
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if already_exists {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return Err(StoreError::Ownership(
            "runtime owner is already active".to_owned(),
        ));
    }
    Ok(OwnershipGuard { handle })
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn CreateMutexW(
        attributes: *const std::ffi::c_void,
        initial_owner: i32,
        name: *const u16,
    ) -> *mut std::ffi::c_void;
    fn GetLastError() -> u32;
    fn GetFileInformationByHandleEx(
        handle: *mut std::ffi::c_void,
        class: i32,
        info: *mut std::ffi::c_void,
        size: u32,
    ) -> i32;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}

#[cfg(not(target_os = "windows"))]
fn acquire_ownership_guard(_path: &Path) -> Result<OwnershipGuard, StoreError> {
    Err(StoreError::Ownership(
        "runtime process ownership requires a supported OS mutex".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn temp_path(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "orbit-store-{label}-{}-{stamp}.sqlite",
            std::process::id()
        ))
    }

    #[test]
    fn redaction_preserves_layout_and_masks_bearer_values() {
        assert_eq!(
            redact_sensitive("  one\r\n\ttwo   three\n"),
            "  one\r\n\ttwo   three\n"
        );
        assert_eq!(
            redact_sensitive("Bearer  synthetic\n\tsk-demo "),
            "[REDACTED]  [REDACTED]\n\t[REDACTED] "
        );
    }

    #[test]
    fn version_three_session_survives_migration_and_reopening() {
        struct VersionThree;
        impl Domain for VersionThree {
            const NAME: &str = OrbitStoreDomain::NAME;
            const MIGRATIONS: &[&str] = &[MIGRATIONS[0], MIGRATIONS[1], MIGRATIONS[2]];
        }
        let path = temp_path("migration");
        {
            let connection = block_on(
                ThreadSafeConnection::builder::<VersionThree>(path.to_str().unwrap(), true)
                    .with_db_initialization_query(DB_INITIALIZE)
                    .with_connection_initialize_query(CONNECTION_INITIALIZE)
                    .build(),
            )
            .unwrap();
            block_on(connection.write(|db| db.exec("INSERT INTO orbit_sessions(session_id,mode,selected_model,created_at_ms,updated_at_ms) VALUES(17,'Agent','groq/model',1,2)")?())).unwrap();
        }
        {
            let store = OrbitStore::open(&path).unwrap();
            assert_eq!(store.schema_version().unwrap(), 4);
            assert_eq!(store.session_files(17).unwrap(), "[]");
            assert_eq!(
                store.sessions().unwrap()[0].selected_model.as_deref(),
                Some("groq/model")
            );
            store
                .save_session_files(17, r#"["src/lib.rs"]"#.into())
                .unwrap();
        }
        let reopened = OrbitStore::open(&path).unwrap();
        assert_eq!(reopened.session_files(17).unwrap(), r#"["src/lib.rs"]"#);
        reopened.integrity_check().unwrap();
    }

    #[test]
    fn sessions_tasks_journal_and_quota_survive_close_and_reopen() {
        let path = temp_path("roundtrip");
        {
            let store = OrbitStore::open(&path).unwrap();
            assert_eq!(store.schema_version().unwrap(), 4);
            store
                .save_session(SessionRecord {
                    session_id: 1,
                    mode: "Agent".to_owned(),
                    selected_model: Some("groq/model".to_owned()),
                    summary: None,
                    created_at_ms: 1,
                    updated_at_ms: 2,
                })
                .unwrap();
            assert_eq!(store.session_files(1).unwrap(), "[]");
            store
                .save_session_files(1, r#"["src/lib.rs"]"#.to_owned())
                .unwrap();
            store
                .save_session_model(1, Some("groq:model".to_owned()))
                .unwrap();
            store
                .save_turn(TurnRecord {
                    session_id: 1,
                    turn_id: 1,
                    prompt: "hello sk-secret".to_owned(),
                    response: "world".to_owned(),
                    state: "Completed".to_owned(),
                    created_at_ms: 2,
                    updated_at_ms: 3,
                })
                .unwrap();
            store
                .save_task(TaskRecord {
                    task_id: 7,
                    session_id: Some(1),
                    project_id: "project".to_owned(),
                    title: "task gsk_synthetic".to_owned(),
                    instructions: "do it".to_owned(),
                    state: "Running".to_owned(),
                    queue_order: 1,
                    dependencies: vec![2],
                    unresolved_outcome: true,
                    created_at_ms: 3,
                    updated_at_ms: 4,
                })
                .unwrap();
            store
                .save_journal(JournalRecord {
                    task_id: 7,
                    attempt_id: 8,
                    action_id: "action".to_owned(),
                    status: "Started".to_owned(),
                    durable_intent: true,
                    effect: "Bearer sk-secret".to_owned(),
                    updated_at_ms: 4,
                })
                .unwrap();
            store
                .save_quota_reservation(QuotaReservationRecord {
                    attempt_id: 8,
                    request_id: 9,
                    provider: "Groq".to_owned(),
                    model: "model".to_owned(),
                    state: "OutcomeUnknown".to_owned(),
                    unresolved: true,
                    updated_at_ms: 4,
                })
                .unwrap();
            assert_eq!(store.turns(1).unwrap()[0].prompt, "hello [REDACTED]");
            store.close().unwrap();
        }
        let reopened = OrbitStore::open(&path).unwrap();
        assert_eq!(reopened.sessions().unwrap().len(), 1);
        assert_eq!(reopened.session_files(1).unwrap(), r#"["src/lib.rs"]"#);
        assert_eq!(
            reopened.sessions().unwrap()[0].selected_model.as_deref(),
            Some("groq:model")
        );
        let tasks = reopened.tasks().unwrap();
        assert_eq!(tasks[0].title, "task [REDACTED]");
        assert_eq!(tasks[0].unresolved_outcome, true);
        assert_eq!(tasks[0].dependencies, vec![2]);
        reopened.integrity_check().unwrap();
        drop(reopened);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn rollback_and_invalid_path_fail_closed() {
        assert!(matches!(
            OrbitStore::open("relative/orbit.sqlite"),
            Err(StoreError::InvalidPath)
        ));
        let path = temp_path("rollback");
        let store = OrbitStore::open(&path).unwrap();
        let error = store.write(|connection| {
            let mut statement = connection.exec("INSERT INTO orbit_sessions(session_id, mode, created_at_ms, updated_at_ms) VALUES (1, 'Agent', 1, 1)")?;
            statement()?;
            anyhow::bail!("synthetic rollback")
        });
        assert!(error.is_err());
        assert!(store.sessions().unwrap().is_empty());
        drop(store);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn durable_runtime_records_survive_reopen_and_usage_is_idempotent() {
        let path = temp_path("durable-runtime");
        {
            let store = OrbitStore::open(&path).unwrap();
            store
                .save_request(RequestRecord {
                    request_id: 1,
                    session_id: 2,
                    turn_id: 3,
                    task_id: 4,
                    attempt_id: 5,
                    network_attempt_id: 6,
                    provider: "Groq".to_owned(),
                    model: "free-model".to_owned(),
                    lifecycle: "Started".to_owned(),
                    dispatch_authorized: true,
                    quota_reservation_id: 5,
                    partial_response: "partial".to_owned(),
                    updated_at_ms: 7,
                })
                .unwrap();
            store
                .save_network_attempt(NetworkAttemptRecord {
                    network_attempt_id: 6,
                    request_id: 1,
                    attempt_id: 5,
                    provider: "Groq".to_owned(),
                    model: "free-model".to_owned(),
                    state: "Started".to_owned(),
                    unresolved: true,
                    updated_at_ms: 7,
                })
                .unwrap();
            store
                .save_request_lifecycle(RequestLifecycleRecord {
                    request_id: 1,
                    sequence: 0,
                    lifecycle: "Started".to_owned(),
                    partial_response: "partial".to_owned(),
                    observed_at_ms: 7,
                })
                .unwrap();
            let usage = UsageEventRecord {
                event_id: 8,
                request_id: 1,
                attempt_id: 5,
                provider: "Groq".to_owned(),
                model: "free-model".to_owned(),
                lifecycle: "Streaming".to_owned(),
                input_tokens: Some(3),
                output_tokens: Some(4),
                total_tokens: Some(7),
                source: "Reported".to_owned(),
                completeness: "Partial".to_owned(),
                observed_at_ms: 8,
            };
            store.save_usage_event(usage.clone()).unwrap();
            store.save_usage_event(usage).unwrap();
            store
                .save_checkpoint(CheckpointRecord {
                    checkpoint_id: "checkpoint-1".to_owned(),
                    task_id: 4,
                    attempt_id: 5,
                    session_ref: "orbit-session-2".to_owned(),
                    sequence: 1,
                    payload_json: "{\"pending\":[\"action-1\"]}".to_owned(),
                    recovery_state: "RequiresReconciliation".to_owned(),
                    updated_at_ms: 9,
                })
                .unwrap();
            store
                .save_change(ChangeRecord {
                    change_id: 10,
                    session_id: 2,
                    turn_id: 3,
                    task_id: 4,
                    attempt_id: 5,
                    action_id: "action-1".to_owned(),
                    kind: "Modified".to_owned(),
                    origin: "Agent".to_owned(),
                    disposition: "Pending".to_owned(),
                    path: "file.txt".to_owned(),
                    secondary_path: None,
                    original_content: Some("token sk-secret".to_owned()),
                    original_revision: Some("before".to_owned()),
                    resulting_revision: Some("after".to_owned()),
                    updated_at_ms: 10,
                })
                .unwrap();
            store
                .save_recovery(RecoveryRecord {
                    task_id: 4,
                    attempt_id: 5,
                    state: "OutcomeUnknown".to_owned(),
                    evidence_json: "{\"reconcile\":true}".to_owned(),
                    updated_at_ms: 11,
                })
                .unwrap();
            store.close().unwrap();
        }
        let reopened = OrbitStore::open(&path).unwrap();
        assert_eq!(reopened.requests().unwrap().len(), 1);
        let usage_count = {
            let mut query = reopened
                .connection
                .select::<u64>("SELECT COUNT(*) FROM orbit_usage_events")
                .unwrap();
            query().unwrap()
        };
        assert_eq!(usage_count, vec![1]);
        let redaction = {
            let mut query = reopened
                .connection
                .select::<String>("SELECT original_content FROM orbit_changes WHERE change_id = 10")
                .unwrap();
            query().unwrap()
        };
        assert_eq!(redaction, vec!["token [REDACTED]".to_owned()]);
        drop(reopened);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn runtime_ownership_rejects_duplicate_and_allows_release_reacquire() {
        let path = temp_path("ownership");
        let store = OrbitStore::open(&path).unwrap();
        let owner = OwnershipRecord {
            owner_id: "orbit-runtime".to_owned(),
            worker_id: "worker-a".to_owned(),
            process_id: 1,
            acquired_at_ms: 1,
            heartbeat_at_ms: 1,
            released_at_ms: None,
            generation: 0,
        };
        assert_eq!(store.acquire_ownership(owner.clone()).unwrap(), 1);
        assert!(matches!(
            store.acquire_ownership(owner.clone()),
            Err(StoreError::Ownership(_))
        ));
        store.heartbeat_ownership(&owner.owner_id, 2).unwrap();
        store.release_ownership(&owner.owner_id, 3).unwrap();
        store
            .acquire_ownership(OwnershipRecord {
                worker_id: "worker-b".to_owned(),
                acquired_at_ms: 4,
                heartbeat_at_ms: 4,
                ..owner
            })
            .unwrap();
        drop(store);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }

    #[test]
    fn ownership_fixture_child() {
        if std::env::var_os("ORBIT_OWNERSHIP_FIXTURE_CHILD").is_none() {
            return;
        }
        let database = PathBuf::from(std::env::var_os("ORBIT_OWNERSHIP_DATABASE").unwrap());
        let ready = PathBuf::from(std::env::var_os("ORBIT_OWNERSHIP_READY").unwrap());
        let stop = std::env::var_os("ORBIT_OWNERSHIP_STOP").map(PathBuf::from);
        let store = OrbitStore::open(database).unwrap();
        store
            .acquire_ownership(OwnershipRecord {
                owner_id: "orbit-runtime-fixture".to_owned(),
                worker_id: format!("child-{}", std::process::id()),
                process_id: std::process::id() as u64,
                acquired_at_ms: 1,
                heartbeat_at_ms: 1,
                released_at_ms: None,
                generation: 0,
            })
            .unwrap();
        fs::write(ready, b"ready").unwrap();
        loop {
            if stop.as_ref().is_some_and(|path| path.is_file()) {
                std::process::exit(17);
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    #[allow(clippy::disallowed_methods)]
    #[test]
    fn ownership_recovers_after_fixture_process_exit_with_generation_advance() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "orbit-ownership-process-{stamp}-{}",
            std::process::id()
        ));
        fs::create_dir_all(&root).unwrap();
        let database = root.join("orbit.sqlite");
        let ready = root.join("ready");
        let stop = root.join("stop");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("tests::ownership_fixture_child")
            .arg("--nocapture")
            .env("ORBIT_OWNERSHIP_FIXTURE_CHILD", "1")
            .env("ORBIT_OWNERSHIP_DATABASE", &database)
            .env("ORBIT_OWNERSHIP_READY", &ready)
            .env("ORBIT_OWNERSHIP_STOP", &stop)
            .spawn()
            .unwrap();
        for _ in 0..200 {
            if ready.is_file() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(ready.is_file());
        let store = OrbitStore::open(&database).unwrap();
        assert!(matches!(
            store.acquire_ownership(OwnershipRecord {
                owner_id: "orbit-runtime-fixture".to_owned(),
                worker_id: "parent-active".to_owned(),
                process_id: std::process::id() as u64,
                acquired_at_ms: 2,
                heartbeat_at_ms: 2,
                released_at_ms: None,
                generation: 0,
            }),
            Err(StoreError::Ownership(_))
        ));
        fs::write(&stop, b"exit").unwrap();
        assert_eq!(child.wait().unwrap().code(), Some(17));
        let mut generation = None;
        for _ in 0..100 {
            match store.acquire_ownership(OwnershipRecord {
                owner_id: "orbit-runtime-fixture".to_owned(),
                worker_id: "parent-recovered".to_owned(),
                process_id: std::process::id() as u64,
                acquired_at_ms: 3,
                heartbeat_at_ms: 3,
                released_at_ms: None,
                generation: 0,
            }) {
                Ok(value) => {
                    generation = Some(value);
                    break;
                }
                Err(StoreError::Ownership(_)) => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(error) => panic!("unexpected ownership recovery error: {error}"),
            }
        }
        let generation = generation.expect("fixture owner did not become reclaimable");
        assert_eq!(generation, 2);
        assert!(matches!(
            store.validate_ownership("orbit-runtime-fixture", 1),
            Err(StoreError::Ownership(_))
        ));
        store
            .release_ownership_generation("orbit-runtime-fixture", Some(generation), 4)
            .unwrap();
        drop(store);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn corrupt_database_fails_closed_without_replacement() {
        let path = temp_path("corrupt");
        let original = b"not a sqlite database".to_vec();
        fs::write(&path, &original).unwrap();
        assert!(matches!(
            OrbitStore::open(&path),
            Err(StoreError::Database(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), original);
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(path.with_extension("sqlite-wal"));
        let _ = fs::remove_file(path.with_extension("sqlite-shm"));
    }
}
