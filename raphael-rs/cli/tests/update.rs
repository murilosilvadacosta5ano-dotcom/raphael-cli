use anyhow::Result;
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;

fn raphael_command(raphael_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(raphael_utils_cargo_bin::cargo_bin("raphael")?);
    cmd.env("CODEX_HOME", raphael_home);
    Ok(cmd)
}

#[cfg(debug_assertions)]
#[tokio::test]
async fn update_does_not_start_interactive_prompt() -> Result<()> {
    let raphael_home = TempDir::new()?;

    raphael_command(raphael_home.path())?
        .arg("update")
        .assert()
        .failure()
        .stderr(contains("`raphael update` is not available in debug builds"));

    Ok(())
}
