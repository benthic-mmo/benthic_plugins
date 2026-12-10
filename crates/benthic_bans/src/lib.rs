mod bans;

use std::{
    ffi::{CStr, c_char},
    path::PathBuf,
    sync::OnceLock,
};

use crate::bans::check_ban;

static DATABASE_PATH: OnceLock<PathBuf> = OnceLock::new();

fn read_string(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }

    unsafe { CStr::from_ptr(ptr).to_str().ok().map(str::to_owned) }
}

#[unsafe(no_mangle)]
pub extern "C" fn benthic_bans_init(path: *const c_char) -> i32 {
    let Some(path) = read_string(path) else {
        return -1;
    };

    let path = PathBuf::from(path);

    match DATABASE_PATH.set(path.clone()) {
        Ok(()) => 0,
        Err(_) if DATABASE_PATH.get() == Some(&path) => 0,
        Err(_) => -1,
    }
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

    let Some(path) = DATABASE_PATH.get() else {
        return -1;
    };

    check_ban(path, &user_id, &ip, &id0, &origin)
}
