CREATE TABLE events (
    id uuid PRIMARY KEY,
    organizer_id uuid NOT NULL REFERENCES users (id),
    name text NOT NULL,
    description text NOT NULL DEFAULT '',
    latitude double precision NOT NULL CHECK (latitude BETWEEN -90 AND 90),
    longitude double precision NOT NULL CHECK (longitude BETWEEN -180 AND 180),
    location_name text,
    max_precipitation_probability smallint CHECK (max_precipitation_probability BETWEEN 0 AND 100),
    max_wind_speed_mps double precision CHECK (max_wind_speed_mps > 0 AND max_wind_speed_mps <= 100),
    created_at timestamptz NOT NULL
);

CREATE INDEX events_organizer_idx ON events (organizer_id);

CREATE TABLE audit_logs (
    id uuid PRIMARY KEY,
    actor_id uuid,
    action text NOT NULL,
    target_type text NOT NULL,
    target_id uuid NOT NULL,
    detail jsonb NOT NULL,
    created_at timestamptz NOT NULL
);
