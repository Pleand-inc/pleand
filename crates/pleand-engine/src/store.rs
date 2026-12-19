use std::fmt;
use std::time::Duration;

use pleand_migrations::{MigrationOfTheRecords, Origin};
use pleand_state::Address;
use postgres::error::SqlState;
use postgres::{Client, GenericClient, IsolationLevel, Row, Statement};

use crate::failure::{Failure, RefusedRecords};
use crate::request::Kind;
use crate::rows::{Assigned, TargetRow};
use crate::there::FieldThatWasThere;
use crate::write::Write;

const FORM_OF_THE_TABLES: i64 = 1;

const SCHEMA: &str = include_str!("schema.sql");
const BEGIN: &str = include_str!("begin.sql");
const WRITE: &str = include_str!("write.sql");

const HAS_THE_SCHEMA: &str = "select count(*) = 1 from pg_namespace where nspname = 'pleand'";

const HAS_THE_FORM: &str = "select count(*) = 2
from pg_namespace
  join pg_class on relnamespace = pg_namespace.oid and relname = 'environment'
  join pg_attribute on attrelid = pg_class.oid and attname in ('one_row', 'form')
where nspname = 'pleand' and not attisdropped";

const FORM: &str = "select form::bigint from pleand.environment";

const ENVIRONMENT: &str = "select name, run, has_ended,
  (extract(epoch from written_at) * 1000000)::bigint,
  floor(extract(epoch from clock_timestamp() - written_at) * 1000)::bigint
from pleand.environment";

const TARGETS: &str = "select name, provider, type, fields::text from pleand.targets order by name";

const MIGRATIONS: &str =
    "select name, hash, carried_out_at is not null from pleand.migrations order by place";

const THINGS: &str = "select made_in, made_at, address, after, is_there, assigned::text
from pleand.things order by made_in, made_at";

const REQUEST: &str = "select made_in, made_at, address, after, kind,
  (extract(epoch from written_at) * 1000000)::bigint,
  case when kind = 'update' then there::text else '[]' end
from pleand.request";

const AGE_OF_THE_REQUEST: &str =
    "select floor(extract(epoch from clock_timestamp() - written_at) * 1000)::bigint
from pleand.request";

const NEW_ENVIRONMENT: &str =
    "insert into pleand.environment (name, form, run, has_ended, written_at)
values ($1, $2, 1, false, clock_timestamp())";

const FIRST_RUN: i64 = 1;

#[derive(Debug)]
pub enum Reason {
    Code(String),
    OfTheDriver(postgres::Error),
    NotInJson(serde_json::Error),
}

pub struct Store {
    client: Client,
    write: Option<Statement>,
}

pub(crate) struct HeldThing {
    pub(crate) origin: Origin,
    pub(crate) address: Address,
    pub(crate) after: String,
    pub(crate) is_there: bool,
    pub(crate) assigned: Assigned,
}

pub(crate) struct HeldRequest {
    pub(crate) origin: Origin,
    pub(crate) address: Address,
    pub(crate) after: String,
    pub(crate) kind: Kind,
    pub(crate) written_at: i64,
    pub(crate) there: Vec<FieldThatWasThere>,
}

pub(crate) struct HeldRecords {
    pub(crate) name: String,
    pub(crate) run: i64,
    pub(crate) has_ended: bool,
    pub(crate) written_at: i64,
    pub(crate) since_the_write: Duration,
    pub(crate) targets: Vec<TargetRow>,
    pub(crate) migrations: Vec<MigrationOfTheRecords>,
    pub(crate) things: Vec<HeldThing>,
    pub(crate) request: Option<HeldRequest>,
}

impl From<postgres::Error> for Reason {
    fn from(error: postgres::Error) -> Self {
        match error.code() {
            Some(code) => Self::Code(code.code().to_owned()),
            None => Self::OfTheDriver(error),
        }
    }
}

impl From<postgres::Error> for Failure {
    fn from(error: postgres::Error) -> Self {
        Self::RecordsNotRead(error.into())
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Code(code) => write!(formatter, "the database gives the code {code}"),
            Self::OfTheDriver(error) => write!(formatter, "{error}"),
            Self::NotInJson(error) => write!(formatter, "a row has no form in JSON: {error}"),
        }
    }
}

fn in_milliseconds(count: i64) -> Duration {
    Duration::from_millis(u64::try_from(count).unwrap_or(0))
}

fn address_in(text: &str) -> Result<Address, RefusedRecords> {
    let (target, name) = text
        .split_once('.')
        .ok_or_else(|| RefusedRecords::not_read(&text, &"it is no address"))?;
    Ok(Address {
        target: target.to_owned(),
        name: name.to_owned(),
    })
}

fn origin_in(row: &Row) -> Result<Origin, Failure> {
    let address: String = row.try_get(1)?;
    Ok(Origin {
        migration: row.try_get(0)?,
        address: address_in(&address)?,
    })
}

fn address_of(row: &Row) -> Result<Address, Failure> {
    let address: String = row.try_get(2)?;
    Ok(address_in(&address)?)
}

fn target_in(row: &Row) -> Result<TargetRow, Failure> {
    let name: String = row.try_get(0)?;
    let fields: String = row.try_get(3)?;
    let fields =
        serde_json::from_str(&fields).map_err(|error| RefusedRecords::not_read(&name, &error))?;
    Ok(TargetRow {
        name,
        provider: row.try_get(1)?,
        ty: row.try_get(2)?,
        fields,
    })
}

fn migration_in(row: &Row) -> Result<MigrationOfTheRecords, Failure> {
    Ok(MigrationOfTheRecords {
        name: row.try_get(0)?,
        hash: row.try_get(1)?,
        is_carried_out: row.try_get(2)?,
    })
}

fn thing_in(row: &Row) -> Result<HeldThing, Failure> {
    let address = address_of(row)?;
    let assigned: String = row.try_get(5)?;
    let assigned = serde_json::from_str(&assigned)
        .map_err(|error| RefusedRecords::not_read(&address, &error))?;
    Ok(HeldThing {
        origin: origin_in(row)?,
        address,
        after: row.try_get(3)?,
        is_there: row.try_get(4)?,
        assigned,
    })
}

fn request_in(row: &Row) -> Result<HeldRequest, Failure> {
    let address = address_of(row)?;
    let text: String = row.try_get(4)?;
    let kind = Kind::read(&text).ok_or_else(|| {
        RefusedRecords::not_read(&address, &format!("`{text}` is no kind of a request"))
    })?;
    let there: String = row.try_get(6)?;
    let there =
        serde_json::from_str(&there).map_err(|error| RefusedRecords::not_read(&address, &error))?;
    Ok(HeldRequest {
        origin: origin_in(row)?,
        address,
        after: row.try_get(3)?,
        kind,
        written_at: row.try_get(5)?,
        there,
    })
}

fn each<T>(
    client: &mut impl GenericClient,
    query: &str,
    read: fn(&Row) -> Result<T, Failure>,
) -> Result<Vec<T>, Failure> {
    client.query(query, &[])?.iter().map(read).collect()
}

fn answer_is_yes(client: &mut impl GenericClient, query: &str) -> Result<bool, Failure> {
    Ok(client.query_one(query, &[])?.try_get(0)?)
}

fn records_in(client: &mut impl GenericClient) -> Result<Option<HeldRecords>, Failure> {
    if !answer_is_yes(client, HAS_THE_SCHEMA)? {
        return Ok(None);
    }
    if !answer_is_yes(client, HAS_THE_FORM)? {
        return Err(RefusedRecords::OfAnotherProgram.into());
    }
    let form: i64 = match client.query_opt(FORM, &[])? {
        Some(row) => row.try_get(0)?,
        None => return Err(RefusedRecords::OfAnotherProgram.into()),
    };
    if form != FORM_OF_THE_TABLES {
        return Err(RefusedRecords::InAnotherForm {
            held: form,
            known: FORM_OF_THE_TABLES,
        }
        .into());
    }
    let row = client.query_one(ENVIRONMENT, &[])?;
    Ok(Some(HeldRecords {
        name: row.try_get(0)?,
        run: row.try_get(1)?,
        has_ended: row.try_get(2)?,
        written_at: row.try_get(3)?,
        since_the_write: in_milliseconds(row.try_get(4)?),
        targets: each(client, TARGETS, target_in)?,
        migrations: each(client, MIGRATIONS, migration_in)?,
        things: each(client, THINGS, thing_in)?,
        request: each(client, REQUEST, request_in)?.pop(),
    }))
}

impl Store {
    pub(crate) fn of(client: Client) -> Self {
        Self {
            client,
            write: None,
        }
    }

    pub(crate) fn records(&mut self) -> Result<Option<HeldRecords>, Failure> {
        let mut transaction = self
            .client
            .build_transaction()
            .isolation_level(IsolationLevel::RepeatableRead)
            .read_only(true)
            .start()?;
        let records = records_in(&mut transaction)?;
        transaction.commit()?;
        Ok(records)
    }

    pub(crate) fn begin_in_a_new_environment(&mut self, name: &str) -> Result<i64, Failure> {
        match self.make_the_tables(name) {
            Ok(()) => Ok(FIRST_RUN),
            Err(error) => match error.code() {
                Some(code)
                    if *code == SqlState::DUPLICATE_SCHEMA
                        || *code == SqlState::UNIQUE_VIOLATION =>
                {
                    Err(Failure::AnotherRunIsAtWork)
                }
                Some(_) | None => Err(lost(error.into())),
            },
        }
    }

    fn make_the_tables(&mut self, name: &str) -> Result<(), postgres::Error> {
        let mut transaction = self.client.transaction()?;
        transaction.batch_execute(SCHEMA)?;
        transaction.execute(NEW_ENVIRONMENT, &[&name, &FORM_OF_THE_TABLES])?;
        transaction.commit()
    }

    pub(crate) fn begin_after(
        &mut self,
        held: &HeldRecords,
        silence: Duration,
    ) -> Result<i64, Failure> {
        let silence = i64::try_from(silence.as_millis()).unwrap_or(i64::MAX);
        let begun = self
            .client
            .query_opt(BEGIN, &[&held.run, &held.written_at, &silence])
            .map_err(|error| lost(error.into()))?;
        match begun {
            Some(row) => Ok(row.try_get(0)?),
            None => Err(Failure::AnotherRunIsAtWork),
        }
    }

    pub(crate) fn age_of_the_request(&mut self) -> Result<Duration, Failure> {
        let age = self.client.query_opt(AGE_OF_THE_REQUEST, &[])?;
        match age {
            Some(row) => Ok(in_milliseconds(row.try_get(0)?)),
            None => Err(Failure::AnotherRunTookOver),
        }
    }

    fn statement_of_a_write(&mut self) -> Result<Statement, postgres::Error> {
        if let Some(statement) = &self.write {
            return Ok(statement.clone());
        }
        let statement = self.client.prepare(WRITE)?;
        self.write = Some(statement.clone());
        Ok(statement)
    }

    pub(crate) fn write(&mut self, run: i64, write: Write) -> Result<bool, Reason> {
        let rows = write.in_json().map_err(Reason::NotInJson)?;
        let statement = self.statement_of_a_write()?;
        let written: i64 = self
            .client
            .query_one(
                &statement,
                &[
                    &run,
                    &rows.has_ended,
                    &rows.targets,
                    &rows.migrations,
                    &rows.things,
                    &rows.takes_the_request_out,
                    &rows.request,
                    &rows.kept,
                ],
            )?
            .try_get(0)?;
        Ok(written == 1)
    }
}

fn lost(reason: Reason) -> Failure {
    Failure::RecordsLost { reason, last: None }
}
