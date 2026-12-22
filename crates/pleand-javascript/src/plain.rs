use js_sys::{Object, Reflect, JSON};
use serde::de::DeserializeOwned;
use wasm_bindgen::JsValue;

use crate::mistake::Mistake;

fn plain_object_in(value: &JsValue) -> Result<Option<&Object>, Mistake> {
    let Some(object) = Object::try_from(value) else {
        return Ok(None);
    };
    let prototype = Reflect::get_prototype_of(value).map_err(Mistake::Thrown)?;
    let is_plain =
        prototype.is_null() || prototype == Object::get_prototype_of(&Object::new().into());
    Ok(is_plain.then_some(object))
}

pub fn part_of(what: &str, key: &str) -> String {
    format!("`{key}` of {what}")
}

pub fn refuse_half_a_character(what: &str, value: &JsValue) -> Result<(), Mistake> {
    let is_whole = value
        .as_string()
        .is_none_or(|text| JsValue::from_str(&text) == *value);
    if is_whole {
        return Ok(());
    }
    Err(Mistake::HalfACharacter(what.to_owned()))
}

pub fn entries_of(what: &str, value: &JsValue) -> Result<Vec<(String, JsValue)>, Mistake> {
    let object = plain_object_in(value)?.ok_or_else(|| Mistake::NoPlainObject(what.to_owned()))?;
    let keys = Reflect::own_keys(value).map_err(Mistake::Thrown)?;
    if keys.length() != Object::keys(object).length() {
        return Err(Mistake::HiddenKey(what.to_owned()));
    }
    keys.iter()
        .map(|key| {
            refuse_half_a_character(&format!("a key of {what}"), &key)?;
            let entry = Reflect::get(value, &key).map_err(Mistake::Thrown)?;
            Ok((key.as_string().unwrap_or_default(), entry))
        })
        .collect()
}

fn kind_of(value: &JsValue) -> String {
    if value.is_null() {
        return String::from("null");
    }
    value.js_typeof().as_string().unwrap_or_default()
}

pub fn refuse_what_json_would_change(what: &str, value: &JsValue) -> Result<(), Mistake> {
    if value.is_null_or_undefined()
        || value.is_object()
        || value.is_function()
        || value.is_symbol()
        || value.is_bigint()
    {
        return Err(Mistake::OfNoUse {
            what: what.to_owned(),
            kind: kind_of(value),
        });
    }
    refuse_half_a_character(what, value)
}

pub fn read_as<Read: DeserializeOwned>(what: &str, value: &JsValue) -> Result<Read, Mistake> {
    let json = String::from(JSON::stringify(value).map_err(Mistake::Thrown)?);
    serde_json::from_str(&json).map_err(|failure| Mistake::NotRead {
        what: what.to_owned(),
        json,
        failure,
    })
}
