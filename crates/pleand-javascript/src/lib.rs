mod answer;
mod arguments;
mod mistake;
mod operation;
mod plain;
mod value;

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::JsValue;

use crate::answer::Answer;
use crate::arguments::{answers_and_name_in, last_migration_in, texts_in};

#[wasm_bindgen]
pub fn things(files: &JsValue) -> Result<JsValue, JsValue> {
    let texts = texts_in(files)?;
    Ok(Answer::with_the_things(&texts).as_an_object()?)
}

#[wasm_bindgen]
pub fn generate(files: &JsValue, answers: &JsValue) -> Result<JsValue, JsValue> {
    let texts = texts_in(files)?;
    let (name, answers) = answers_and_name_in(answers)?;
    Ok(Answer::with_the_next_migration(&texts, name.as_ref(), &answers).as_an_object()?)
}

#[wasm_bindgen(js_name = planAfter)]
pub fn plan_after(files: &JsValue, migration: &JsValue) -> Result<JsValue, JsValue> {
    let texts = texts_in(files)?;
    let last = last_migration_in(migration)?;
    Ok(Answer::with_the_plan(&texts, last.as_deref()).as_an_object()?)
}
