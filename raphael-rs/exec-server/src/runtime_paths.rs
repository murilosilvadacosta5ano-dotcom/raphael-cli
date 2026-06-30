use std::path::PathBuf;

use raphael_utils_absolute_path::AbsolutePathBuf;

/// Runtime paths needed by exec-server child processes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecServerRuntimePaths {
    /// Stable path to the Raphael executable used to launch hidden helper modes.
    pub raphael_self_exe: AbsolutePathBuf,
    /// Path to the Linux sandbox helper alias used when the platform sandbox
    /// needs to re-enter Raphael by argv0.
    pub raphael_linux_sandbox_exe: Option<AbsolutePathBuf>,
}

impl ExecServerRuntimePaths {
    pub fn from_optional_paths(
        raphael_self_exe: Option<PathBuf>,
        raphael_linux_sandbox_exe: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        let raphael_self_exe = raphael_self_exe.ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Raphael executable path is not configured",
            )
        })?;
        Self::new(raphael_self_exe, raphael_linux_sandbox_exe)
    }

    pub fn new(
        raphael_self_exe: PathBuf,
        raphael_linux_sandbox_exe: Option<PathBuf>,
    ) -> std::io::Result<Self> {
        Ok(Self {
            raphael_self_exe: absolute_path(raphael_self_exe)?,
            raphael_linux_sandbox_exe: raphael_linux_sandbox_exe.map(absolute_path).transpose()?,
        })
    }
}

fn absolute_path(path: PathBuf) -> std::io::Result<AbsolutePathBuf> {
    AbsolutePathBuf::from_absolute_path(path.as_path())
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidInput, err))
}
