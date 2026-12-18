use crate::helpers::{
    faults, files_of_the_migrations, folder_of_the_test, generate_the_first, lines, run, write,
    write_the_state, NOT_IN_THE_SUM,
};

#[test]
fn a_run_that_was_cut_after_the_migration() {
    let folder = folder_of_the_test("a_run_that_was_cut_after_the_migration");
    generate_the_first(&folder, &[("a", "A")]);
    let before = files_of_the_migrations(&folder);
    write_the_state(&folder, &[("a", "B")]);
    run(&folder, &["generate", "--name", "next"]);
    for name in ["snapshot", "sum"] {
        write(&folder, &[(&format!("migrations/{name}"), &before[name])]);
    }
    let told = faults(&lines(&[
        &format!("error: {NOT_IN_THE_SUM}"),
        " --> migrations/0002_next.migration",
    ]));
    assert_eq!(run(&folder, &["check"]), told);
    assert_eq!(run(&folder, &["generate", "--name", "next"]), told);
}

#[cfg(unix)]
#[test]
fn a_run_that_may_not_write_one_of_the_files() {
    use std::fs::{set_permissions, Permissions};
    use std::os::unix::fs::PermissionsExt;

    for (refused, written) in [("snapshot", [].as_slice()), ("sum", &["snapshot"])] {
        let folder = folder_of_the_test("a_run_that_may_not_write_one_of_the_files").join(refused);
        generate_the_first(&folder, &[("a", "A")]);
        let before = files_of_the_migrations(&folder);
        write_the_state(&folder, &[("a", "B")]);
        let file = folder.join("migrations").join(refused);
        set_permissions(&file, Permissions::from_mode(0o444)).unwrap();
        assert_eq!(
            run(&folder, &["generate", "--name", "next"]),
            faults(&lines(&[
                "error: the file could not be written: Permission denied (os error 13)",
                &format!(" --> migrations/{refused}"),
            ]))
        );
        let after = files_of_the_migrations(&folder);
        assert!(after["0002_next.migration"].ends_with("update shop.a { name: \"A\" => \"B\" }\n"));
        for name in ["snapshot", "sum"] {
            assert_eq!(after[name] != before[name], written.contains(&name));
        }
    }
}

#[cfg(unix)]
#[test]
fn a_migration_that_another_run_wrote_meanwhile() {
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::process::{Command, Stdio};

    use crate::helpers::run_of;

    let folder = folder_of_the_test("a_migration_that_another_run_wrote_meanwhile");
    generate_the_first(&folder, &[("a", "A")]);
    let before = files_of_the_migrations(&folder);
    write_the_state(&folder, &[("a", "B")]);
    let snapshot = folder.join("migrations/snapshot");
    fs::remove_file(&snapshot).unwrap();
    assert!(Command::new("mkfifo")
        .arg(&snapshot)
        .status()
        .unwrap()
        .success());
    let child = Command::new(env!("CARGO_BIN_EXE_pleand"))
        .args(["generate", "--name", "next"])
        .current_dir(&folder)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = OpenOptions::new().write(true).open(&snapshot).unwrap();
    fs::remove_file(&snapshot).unwrap();
    write(
        &folder,
        &[("migrations/0002_next.migration", "of another run")],
    );
    pipe.write_all(before["snapshot"].as_bytes()).unwrap();
    drop(pipe);
    assert_eq!(
        run_of(child.wait_with_output().unwrap()),
        faults(&lines(&[
            "error: the file could not be written: File exists (os error 17)",
            " --> migrations/0002_next.migration",
        ]))
    );
    let after = files_of_the_migrations(&folder);
    assert!(!after.contains_key("snapshot"));
    assert_eq!(after["0002_next.migration"], "of another run");
    assert_eq!(after["sum"], before["sum"]);
}
