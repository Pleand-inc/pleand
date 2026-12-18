with the_run as (
  update pleand.environment
  set written_at = clock_timestamp(), has_ended = $2
  where run = $1
  returning written_at
),
targets as (
  insert into pleand.targets (name, provider, type, fields)
  select row.name, row.provider, row.type, row.fields
  from the_run, jsonb_to_recordset($3::text::jsonb)
    as row(name text, provider text, type text, fields jsonb)
  on conflict (name) do update set fields = excluded.fields
),
migrations as (
  insert into pleand.migrations (name, place, hash, carried_out_at)
  select row.name, row.place, row.hash, case when row.is_carried_out then the_run.written_at end
  from the_run, jsonb_to_recordset($4::text::jsonb)
    as row(name text, place bigint, hash text, is_carried_out boolean)
  on conflict (name) do update set carried_out_at = excluded.carried_out_at
),
things as (
  insert into pleand.things
    (made_in, made_at, address, provider, type, fields, assigned, after, is_there, written_at)
  select row.made_in, row.made_at, row.address, row.provider, row.type, row.fields, row.assigned,
    row.after, row.is_there, the_run.written_at
  from the_run, jsonb_to_recordset($5::text::jsonb)
    as row(made_in text, made_at text, address text, provider text, type text, fields jsonb,
      assigned jsonb, after text, is_there boolean)
  on conflict (made_in, made_at) do update set address = excluded.address,
    fields = excluded.fields, assigned = excluded.assigned, after = excluded.after,
    is_there = excluded.is_there, written_at = excluded.written_at
),
no_request as (
  delete from pleand.request using the_run where $6
),
request as (
  insert into pleand.request (made_in, made_at, address, kind, after, written_at)
  select row.made_in, row.made_at, row.address, row.kind, row.after, the_run.written_at
  from the_run, jsonb_to_recordset($7::text::jsonb)
    as row(made_in text, made_at text, address text, kind text, after text)
  on conflict (one_row) do update set made_in = excluded.made_in, made_at = excluded.made_at,
    address = excluded.address, kind = excluded.kind, after = excluded.after,
    written_at = excluded.written_at
)
select count(*) from the_run
