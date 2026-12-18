update pleand.environment
set run = run + 1, has_ended = false, written_at = clock_timestamp()
where run = $1
  and (extract(epoch from written_at) * 1000000)::bigint = $2
  and (has_ended or clock_timestamp() - written_at >= $3::bigint * interval '1 millisecond')
returning run
