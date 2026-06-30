pub(crate) use raphael_skills::install_system_skills;
pub(crate) use raphael_skills::system_cache_root_dir;

use raphael_utils_absolute_path::AbsolutePathBuf;

pub(crate) fn uninstall_system_skills(raphael_home: &AbsolutePathBuf) {
    let _ = std::fs::remove_dir_all(system_cache_root_dir(raphael_home));
}
