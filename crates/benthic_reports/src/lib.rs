mod report;

use std::{
    ffi::{CStr, c_char},
    path::PathBuf,
    sync::OnceLock,
};

use crate::report::record_report;
use sqlx::migrate::Migrator;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions, sqlite::SqlitePoolOptions};
use std::ffi::CString;
use tokio::runtime::{Builder, Runtime};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");
static DATABASE_PATH: OnceLock<PathBuf> = OnceLock::new();
static DATABASE_POOL: OnceLock<SqlitePool> = OnceLock::new();
static RUNTIME: OnceLock<Runtime> = OnceLock::new();

type LogCallback = extern "C" fn(level: i32, message: *const c_char);

static LOG_CALLBACK: OnceLock<LogCallback> = OnceLock::new();

const LOG_ERROR: i32 = 1;
const LOG_INFO: i32 = 0;

fn log_message(level: i32, message: &str) {
    match LOG_CALLBACK.get() {
        Some(callback) => {
            let message =
                CString::new(message.replace('\0', "\\0")).expect("replaced interior null bytes");
            callback(level, message.as_ptr());
        }
        None => {
            if level == LOG_ERROR {
                eprintln!("[benthic-reports] {message}");
            }
        }
    }
}

fn read_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }

    unsafe { CStr::from_ptr(ptr).to_str().ok().map(str::to_owned) }
}

#[unsafe(no_mangle)]
pub extern "C" fn benthic_reports_set_log_callback(callback: LogCallback) {
    let _ = LOG_CALLBACK.set(callback);
}

#[unsafe(no_mangle)]
pub extern "C" fn benthic_reports_init(path: *const c_char) -> i32 {
    let Some(path) = read_string(path) else {
        log_message(
            LOG_ERROR,
            "Reports init failed: path is null or not valid UTF-8",
        );
        return -1;
    };

    let path = PathBuf::from(path);

    if let Some(existing) = DATABASE_PATH.get() {
        if existing != &path {
            log_message(
                LOG_ERROR,
                &format!(
                    "Reports init failed: DB already initialized at {} (requested {})",
                    existing.display(),
                    path.display(),
                ),
            );
            return -1;
        }
    }

    if DATABASE_POOL.get().is_some() {
        return 0;
    }

    if RUNTIME.get().is_none() {
        let runtime = match Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(e) => {
                log_message(
                    LOG_ERROR,
                    &format!("Reports init failed: could not build tokio runtime: {e}"),
                );
                return -1;
            }
        };

        let _ = RUNTIME.set(runtime);
    }

    let Some(runtime) = RUNTIME.get() else {
        log_message(
            LOG_ERROR,
            "Reports init failed: tokio runtime unavailable after init",
        );
        return -1;
    };

    let db_existed = path.exists();

    if !db_existed {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                if let Err(e) = std::fs::create_dir_all(parent) {
                    log_message(
                        LOG_ERROR,
                        &format!(
                            "Reports init failed: could not create parent directory {}: {e}",
                            parent.display(),
                        ),
                    );
                    return -1;
                }
            }
        }
    }

    let options = SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true);

    let pool = match runtime.block_on(
        SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options),
    ) {
        Ok(pool) => pool,
        Err(e) => {
            log_message(
                LOG_ERROR,
                &format!(
                    "Reports init failed: could not connect to DB at {}: {e}",
                    path.display(),
                ),
            );
            return -1;
        }
    };

    if !db_existed {
        log_message(
            LOG_INFO,
            &format!("Reports DB created at {}", path.display()),
        );
    }

    if let Err(e) = runtime.block_on(MIGRATOR.run(&pool)) {
        log_message(
            LOG_ERROR,
            &format!(
                "Reports init failed: migrations failed for DB at {}: {e}",
                path.display(),
            ),
        );
        return -1;
    }

    let _ = DATABASE_PATH.set(path);
    let _ = DATABASE_POOL.set(pool);

    0
}

/// Stores an abuse report. All string args are NUL-terminated UTF-8.  
/// Returns 0 on success, nonzero on failure.  
#[unsafe(no_mangle)]
pub extern "C" fn benthic_store_report(
    reporter_id: *const c_char,
    region_name: *const c_char,
    abuser_id: *const c_char,
    category: i32,
    check_flags: i32,
    report_type: i32,
    object_id: *const c_char,
    position_x: f64,
    position_y: f64,
    position_z: f64,
    screenshot_id: *const c_char,
    summary: *const c_char,
    details: *const c_char,
) -> i32 {
    // reporter_id and region_name are always present in a real report;
    // the rest may legitimately be null/zero UUIDs, so pass them through
    // as Option<String> and let report.rs decide how to normalize.
    let (Some(reporter_id), Some(region_name)) =
        (read_string(reporter_id), read_string(region_name))
    else {
        return -1;
    };

    let (Some(runtime), Some(pool)) = (RUNTIME.get(), DATABASE_POOL.get()) else {
        return -1;
    };

    let report = report::Report {
        reporter_id,
        region_name,
        abuser_id: read_string(abuser_id),
        category,
        check_flags,
        report_type,
        object_id: read_string(object_id),
        position: (position_x, position_y, position_z),
        screenshot_id: read_string(screenshot_id),
        summary: read_string(summary),
        details: read_string(details),
    };

    match runtime.block_on(record_report(pool, &report)) {
        Ok(()) => 0,
        Err(e) => {
            log_message(LOG_ERROR, &format!("Failed to store report: {e}"));
            -1
        }
    }
}
