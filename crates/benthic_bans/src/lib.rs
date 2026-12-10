mod bans;

use std::{
    ffi::{CStr, c_char},
    path::PathBuf,
    sync::OnceLock,
};

use crate::bans::{check_ban, log_user};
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
                eprintln!("[benthic-bans] {message}");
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
pub extern "C" fn benthic_bans_set_log_callback(callback: LogCallback) {
    let _ = LOG_CALLBACK.set(callback);
}

#[unsafe(no_mangle)]
pub extern "C" fn benthic_bans_init(path: *const c_char) -> i32 {
    let Some(path) = read_string(path) else {
        log_message(
            LOG_ERROR,
            "Bans init failed: path is null or not valid UTF-8",
        );
        return -1;
    };

    let path = PathBuf::from(path);

    if let Some(existing) = DATABASE_PATH.get() {
        if existing != &path {
            log_message(
                LOG_ERROR,
                &format!(
                    "Bans init failed: DB already initialized at {} (requested {})",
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
                    &format!("Bans init failed: could not build tokio runtime: {e}"),
                );
                return -1;
            }
        };

        let _ = RUNTIME.set(runtime);
    }

    let Some(runtime) = RUNTIME.get() else {
        log_message(
            LOG_ERROR,
            "Bans init failed: tokio runtime unavailable after init",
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
                            "Bans init failed: could not create parent directory {}: {e}",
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
                    "Bans init failed: could not connect to DB at {}: {e}",
                    path.display(),
                ),
            );
            return -1;
        }
    };

    // Only report creation after a successful connect — otherwise we'd lie about
    // a file that may not have been written.
    if !db_existed {
        log_message(LOG_INFO, &format!("Bans DB created at {}", path.display()));
    }

    // Run migrations before exposing the pool.
    if let Err(e) = runtime.block_on(MIGRATOR.run(&pool)) {
        log_message(
            LOG_ERROR,
            &format!(
                "Bans init failed: migrations failed for DB at {}: {e}",
                path.display(),
            ),
        );
        return -1;
    }

    let _ = DATABASE_PATH.set(path);
    let _ = DATABASE_POOL.set(pool);

    0
}

#[unsafe(no_mangle)]
pub extern "C" fn benthic_is_banned(
    user_id: *const c_char,
    ip: *const c_char,
    id0: *const c_char,
    origin: *const c_char,
) -> i32 {
    let (Some(user_id), Some(ip), Some(id0), Some(origin)) = (
        read_string(user_id),
        read_string(ip),
        read_string(id0),
        read_string(origin),
    ) else {
        return -1;
    };

    let (Some(runtime), Some(pool)) = (RUNTIME.get(), DATABASE_POOL.get()) else {
        return -1;
    };

    if let Err(e) = runtime.block_on(log_user(pool, &user_id, &ip, &id0, &origin)) {
        log_message(LOG_ERROR, &format!("User logging failed: {e}"));
    }

    runtime.block_on(check_ban(pool, &user_id, &ip, &id0, &origin))
}
