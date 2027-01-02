CREATE TABLE event_slots (
    id uuid PRIMARY KEY,
    event_id uuid NOT NULL REFERENCES events (id),
    starts_at timestamptz NOT NULL,
    ends_at timestamptz NOT NULL,
    capacity integer NOT NULL CHECK (capacity BETWEEN 1 AND 10000),
    reserved_count integer NOT NULL,
    cancelled_at timestamptz,
    created_at timestamptz NOT NULL,
    CHECK (starts_at < ends_at AND ends_at - starts_at <= interval '7 days'),
    CHECK (reserved_count BETWEEN 0 AND capacity)
);

CREATE INDEX event_slots_event_idx ON event_slots (event_id, starts_at, id);
CREATE INDEX event_slots_starts_idx ON event_slots (starts_at) WHERE cancelled_at IS NULL;
