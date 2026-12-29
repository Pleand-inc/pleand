#![cfg(test)]

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::Duration;

use pleand_project::{things_in, Texts};

use crate::helpers::{each_answer, example, example_with_the_price, texts, with, PROJECT};

const FILE_OF_THE_ANSWERS: &str = "PLEAND_TEST_FILE_OF_THE_ANSWERS";

const VALUE_OF_A_SECRET: &str = "a value of a secret";

const VARIABLES_OF_THE_RECORDS: [&str; 2] = ["DEVELOP_RECORDS_URL", "MAIN_RECORDS_URL"];

const VARIABLE_OF_THE_APP: &str = "CAFE24_APP";

fn folder_of_the_test(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn this_test_as_a_program(test: &str) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command.args(["--exact", "--nocapture", "--test-threads=1"]);
    command.arg(format!(
        "{}::{test}",
        module_path!().split_once("::").unwrap().1
    ));
    command
}

fn write_the_answers_for(projects: &[Texts], file: &Path) {
    let variables: Vec<_> = env::vars_os().collect();
    let answers: Vec<_> = projects.iter().map(each_answer).collect();
    assert_eq!(env::vars_os().collect::<Vec<_>>(), variables);
    fs::write(file, format!("{answers:#?}")).unwrap();
}

fn succeeded(command: &mut Command) -> Output {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    output
}

fn files_in(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(folder)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files_in(&path)
            } else {
                BTreeMap::from([(path.clone(), fs::read(&path).unwrap())])
            }
        })
        .collect()
}

#[test]
fn variables_and_a_folder_beside_the_program() {
    if let Some(file) = env::var_os(FILE_OF_THE_ANSWERS) {
        write_the_answers_for(&[example_with_the_price("14000")], Path::new(&file));
        return;
    }
    let test = "variables_and_a_folder_beside_the_program";
    let folder = folder_of_the_test(test);
    let empty = folder.join("empty");
    fs::create_dir(&empty).unwrap();
    let of_another_project = folder.join("another");
    fs::create_dir_all(of_another_project.join("migrations")).unwrap();
    for (file, text) in [
        ("project.pleand", PROJECT),
        ("main.pleand", "manage shop { }\n"),
        ("migrations/sum", "@"),
    ] {
        fs::write(of_another_project.join(file), text).unwrap();
    }
    let files_of_another_project = files_in(&of_another_project);
    let records = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!(
        "postgres://records:word@{}/records",
        records.local_addr().unwrap()
    );

    let answers_without = folder.join("answers_without");
    let mut without = this_test_as_a_program(test);
    without
        .current_dir(&empty)
        .env(FILE_OF_THE_ANSWERS, &answers_without)
        .env_remove(VARIABLE_OF_THE_APP);
    for variable in VARIABLES_OF_THE_RECORDS {
        without.env_remove(variable);
    }
    succeeded(&mut without);

    thread::sleep(Duration::from_secs(1));

    let answers_with = folder.join("answers_with");
    let mut with = this_test_as_a_program(test);
    with.current_dir(&of_another_project)
        .env(FILE_OF_THE_ANSWERS, &answers_with)
        .env(VARIABLE_OF_THE_APP, VALUE_OF_A_SECRET);
    for variable in VARIABLES_OF_THE_RECORDS {
        with.env(variable, &address);
    }
    succeeded(&mut with);

    let answers = fs::read_to_string(answers_with).unwrap();
    assert_eq!(answers, fs::read_to_string(answers_without).unwrap());
    assert!(answers.contains("0003_next"), "{answers}");
    assert!(!answers.contains(VALUE_OF_A_SECRET));
    assert!(!answers.contains(&address));
    assert_eq!(files_in(&empty), BTreeMap::new());
    assert_eq!(files_in(&of_another_project), files_of_another_project);
    records.set_nonblocking(true).unwrap();
    assert_eq!(records.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

fn output_without_its_time(output: &Output) -> String {
    let shown = String::from_utf8(output.stdout.clone()).unwrap();
    let (before, _) = shown.split_once("finished in").unwrap();
    before.to_owned()
}

#[test]
fn a_program_that_prints_nothing_itself() {
    const ASKS: &str = "PLEAND_TEST_ASKS";
    if let Some(file) = env::var_os(FILE_OF_THE_ANSWERS) {
        let with_a_fault = with(&example(), &[("main.pleand", "let a = missing")]);
        let projects = if env::var_os(ASKS).is_some() {
            vec![example(), with_a_fault]
        } else {
            Vec::new()
        };
        write_the_answers_for(&projects, Path::new(&file));
        return;
    }
    let test = "a_program_that_prints_nothing_itself";
    let folder = folder_of_the_test(test);
    let answers = folder.join("answers");
    let mut asks_nothing = this_test_as_a_program(test);
    let asks_nothing = succeeded(asks_nothing.env(FILE_OF_THE_ANSWERS, &answers));
    assert_eq!(fs::read_to_string(&answers).unwrap(), "[]");
    let mut asks = this_test_as_a_program(test);
    let asks = succeeded(asks.env(FILE_OF_THE_ANSWERS, &answers).env(ASKS, "1"));
    let answers = fs::read_to_string(&answers).unwrap();
    assert!(answers.contains("`missing`"), "{answers}");
    assert_eq!(
        output_without_its_time(&asks),
        output_without_its_time(&asks_nothing)
    );
    assert_eq!(asks.stderr, asks_nothing.stderr);
    assert_eq!(String::from_utf8(asks.stderr).unwrap(), "");
}

#[test]
fn two_projects_one_after_the_other() {
    let example = example();
    let with_a_fault = texts(&[("project.pleand", PROJECT), ("main.pleand", "let a = @")]);
    let first = things_in(&example);
    assert!(first.is_ok());
    assert!(things_in(&with_a_fault).is_err());
    assert_eq!(things_in(&example), first);
}
