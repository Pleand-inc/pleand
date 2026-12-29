create schema pleand;

create table pleand.environment (
  one_row boolean primary key default true check (one_row),
  name text not null,
  form bigint not null,
  run bigint not null,
  has_ended boolean not null,
  written_at timestamptz not null
);

create table pleand.targets (
  name text primary key,
  provider text not null,
  type text not null,
  fields jsonb not null
);

create table pleand.migrations (
  name text primary key,
  place bigint not null,
  hash text not null,
  carried_out_at timestamptz
);

create table pleand.things (
  made_in text not null,
  made_at text not null,
  address text not null,
  provider text not null,
  type text not null,
  fields jsonb not null,
  assigned jsonb not null,
  after text not null,
  is_there boolean not null,
  written_at timestamptz not null,
  primary key (made_in, made_at)
);

create table pleand.request (
  one_row boolean primary key default true check (one_row),
  made_in text not null,
  made_at text not null,
  address text not null,
  kind text not null,
  after text not null,
  there jsonb not null,
  written_at timestamptz not null
);

create table pleand.kept (
  place bigint generated always as identity primary key,
  made_in text not null,
  made_at text not null,
  address text not null,
  field text,
  value jsonb,
  is_secret boolean not null,
  is_of_the_tool boolean,
  migration text not null,
  written_at timestamptz not null
);

create index kept_of_a_thing on pleand.kept (made_in, made_at);
