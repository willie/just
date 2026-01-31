use super::*;

#[test]
fn exec_with_simple_command() {
  Test::new()
    .arg("--exec")
    .justfile(
      "
default:
    @echo hello
",
    )
    .stdout("hello\n")
    .success();
}

#[test]
fn exec_with_multiple_lines() {
  Test::new()
    .arg("--exec")
    .justfile(
      "
default:
    @echo first
    @echo second
",
    )
    .stdout("first\nsecond\n")
    .success();
}

#[test]
fn exec_with_dependencies() {
  Test::new()
    .arg("--exec")
    .justfile(
      "
default: setup
    @echo main

setup:
    @echo setup
",
    )
    .stdout("setup\nmain\n")
    .success();
}

#[test]
fn exec_env_var() {
  Test::new()
    .env("JUST_EXEC", "true")
    .justfile(
      "
default:
    @echo hello
",
    )
    .stdout("hello\n")
    .success();
}

#[test]
fn exec_with_dry_run() {
  Test::new()
    .args(["--exec", "--dry-run"])
    .justfile(
      "
default:
    echo hello
",
    )
    .stderr("echo hello\n")
    .success();
}

#[test]
fn exec_with_multiple_recipes() {
  Test::new()
    .args(["--exec", "first", "second"])
    .justfile(
      "
first:
    @echo first

second:
    @echo second
",
    )
    .stdout("first\nsecond\n")
    .success();
}

#[test]
fn exec_with_script_recipe() {
  Test::new()
    .arg("--exec")
    .justfile(
      "
default:
    #!/bin/sh
    echo hello from script
",
    )
    .stdout("hello from script\n")
    .success();
}

#[test]
fn exec_does_not_affect_subsequent_dependencies() {
  // When a recipe has subsequent dependencies (&&), exec should not
  // replace the process since we need to run those dependencies after
  Test::new()
    .arg("--exec")
    .justfile(
      "
default: && cleanup
    @echo main

cleanup:
    @echo cleanup
",
    )
    .stdout("main\ncleanup\n")
    .success();
}

// Unix-specific test to verify process replacement behavior
#[test]
#[cfg(unix)]
fn exec_replaces_process() {
  use std::process::{Command, Stdio};

  let tmp = tempdir();
  fs::write(tmp.path().join("justfile"), "default:\n    exec sleep 60\n").unwrap();

  let mut child = Command::new(JUST)
    .current_dir(&tmp)
    .arg("--exec")
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("just invocation failed");

  // Give the process time to exec
  std::thread::sleep(std::time::Duration::from_millis(500));

  // The process should still be running (sleep 60)
  assert!(
    child.try_wait().unwrap().is_none(),
    "process should still be running"
  );

  // Kill the process
  child.kill().unwrap();
}

#[test]
fn exec_with_quiet_recipe() {
  Test::new()
    .arg("--exec")
    .justfile(
      "
@default:
    echo hello
",
    )
    .stdout("hello\n")
    .success();
}

#[test]
fn exec_with_infallible_line() {
  Test::new()
    .arg("--exec")
    .justfile(
      "
default:
    -@false
    @echo success
",
    )
    .stdout("success\n")
    .success();
}
