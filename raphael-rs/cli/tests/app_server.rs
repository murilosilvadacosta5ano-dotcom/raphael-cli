use std::path::Path;

use anyhow::Result;
use app_test_support::app_server_json_shutdown_event;
use predicates::str::contains;
use pretty_assertions::assert_eq;
use serde_json::json;
use tempfile::TempDir;

fn raphael_command(raphael_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(raphael_utils_cargo_bin::cargo_bin("raphael")?);
    cmd.env("CODEX_HOME", raphael_home);
    Ok(cmd)
}

#[test]
fn strict_config_rejects_unknown_config_fields_for_app_server() -> Result<()> {
    let raphael_home = TempDir::new()?;
    std::fs::write(
        raphael_home.path().join("config.toml"),
        r#"
foo = "bar"
"#,
    )?;

    let mut cmd = raphael_command(raphael_home.path())?;
    cmd.args(["app-server", "--strict-config", "--listen", "off"])
        .assert()
        .failure()
        .stderr(contains("unknown configuration field"));

    Ok(())
}

#[test]
fn app_server_emits_json_info_events() -> Result<()> {
    let raphael_home = TempDir::new()?;
    let event = app_server_json_shutdown_event("raphael", &["app-server"], raphael_home.path())?;

    assert_eq!(
        event,
        json!({
            "level": "INFO",
            "fields": {
                "message": "processor task exited",
                "exit_reason": "last_connection_closed",
                "remaining_connection_count": 0,
                "shutdown_forced": false,
            },
            "target": "raphael_app_server",
        })
    );

    Ok(())
}
