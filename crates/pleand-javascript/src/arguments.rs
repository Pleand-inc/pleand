use std::collections::BTreeMap;

use js_sys::Array;
use pleand_migrations::{Answers, Rename};
use pleand_project::{address_of, NameOfAMigration, Texts};
use serde::Deserialize;
use wasm_bindgen::JsValue;

use crate::mistake::Mistake;
use crate::plain::{
    entries_of, part_of, read_as, refuse_half_a_character, refuse_what_json_would_change,
};

const FILES: &str = "`files`";
const ANSWERS: &str = "`answers`";
const ITEM_OF_THE_ANSWERS: &str = "an item of a list of `answers`";
const MIGRATION: &str = "`migration`";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GivenRename {
    from: String,
    to: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GivenAnswers {
    name: Option<String>,
    #[serde(default)]
    renames: Vec<GivenRename>,
    #[serde(default)]
    no_other_rename: bool,
    #[serde(default)]
    agrees_to_deletions: bool,
}

pub fn texts_in(files: &JsValue) -> Result<Texts, Mistake> {
    for (path, text) in entries_of(FILES, files)? {
        let what = part_of(FILES, &path);
        if !text.is_string() {
            return Err(Mistake::NoText(what));
        }
        refuse_half_a_character(&what, &text)?;
    }
    let texts = read_as::<BTreeMap<String, String>>(FILES, files)?;
    Ok(texts
        .into_iter()
        .map(|(path, text)| (path, text.into_bytes()))
        .collect())
}

fn look_at_the_entries_of(what: &str, value: &JsValue) -> Result<Vec<JsValue>, Mistake> {
    let mut lists = Vec::new();
    for (key, entry) in entries_of(what, value)? {
        if Array::is_array(&entry) {
            lists.push(entry);
        } else if !entry.is_undefined() {
            refuse_what_json_would_change(&part_of(what, &key), &entry)?;
        }
    }
    Ok(lists)
}

fn look_at_the_answers(answers: &JsValue) -> Result<(), Mistake> {
    for list in look_at_the_entries_of(ANSWERS, answers)? {
        for item in Array::from(&list).iter() {
            look_at_the_entries_of(ITEM_OF_THE_ANSWERS, &item)?;
        }
    }
    Ok(())
}

fn rename_of(given: &GivenRename) -> Result<Rename, Mistake> {
    Ok(Rename {
        from: address_of(&given.from).map_err(Mistake::NotOfItsForm)?,
        to: address_of(&given.to).map_err(Mistake::NotOfItsForm)?,
    })
}

pub fn answers_and_name_in(
    answers: &JsValue,
) -> Result<(Option<NameOfAMigration>, Answers), Mistake> {
    look_at_the_answers(answers)?;
    let given = read_as::<GivenAnswers>(ANSWERS, answers)?;
    let name = given
        .name
        .map(|name| NameOfAMigration::read(&name))
        .transpose()
        .map_err(Mistake::NotOfItsForm)?;
    let renames = given
        .renames
        .iter()
        .map(rename_of)
        .collect::<Result<Vec<_>, _>>()?;
    let answers = Answers {
        renames,
        no_other_rename: given.no_other_rename,
        deletions: given.agrees_to_deletions,
    };
    Ok((name, answers))
}

pub fn last_migration_in(migration: &JsValue) -> Result<Option<String>, Mistake> {
    if migration.is_null() {
        return Ok(None);
    }
    refuse_what_json_would_change(MIGRATION, migration)?;
    read_as::<String>(MIGRATION, migration).map(Some)
}
