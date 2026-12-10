use std::path::PathBuf;

pub(crate) fn check_ban(
    _path: &PathBuf,
    _user_id: &str,
    _ip: &str,
    _id0: &str,
    _origin: &str,
) -> i32 {
    -1
}
