CREATE TABLE users (
    id UUID PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    email TEXT UNIQUE NOT NULL,
    pass_hash TEXT NOT NULL,
    role user_role NOT NULL
);

CREATE TABLE locations (
    id UUID PRIMARY KEY,
    addr TEXT NOT NULL,
    lat FLOAT8 NOT NULL,
    lon FLOAT8 NOT NULL
);

CREATE TABLE stations (
    id UUID PRIMARY KEY,
    location_id UUID NOT NULL REFERENCES locations(id),
    code TEXT UNIQUE NOT NULL,
    name TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE devices (
    id UUID PRIMARY KEY,
    station_id UUID NOT NULL REFERENCES stations(id),
    serial_number TEXT UNIQUE NOT NULL,
    firmware_version TEXT NOT NULL,
    api_key_hash TEXT NOT NULL,
    status device_status NOT NULL,
    installed_at TIMESTAMPTZ NOT NULL,
    retired_at TIMESTAMPTZ,
    last_heartbeat TIMESTAMPTZ
);

CREATE TABLE logs (
    device_id UUID NOT NULL REFERENCES devices(id),
    timestamp TIMESTAMPTZ NOT NULL,
    temp FLOAT4 NOT NULL,
    hum FLOAT4 NOT NULL,
    air_q FLOAT4 NOT NULL,
    PRIMARY KEY (device_id, timestamp)
);

CREATE INDEX logs_device_time_idx ON logs (device_id, timestamp DESC);
CREATE INDEX devices_station_idx ON devices (station_id);
CREATE INDEX stations_location_idx ON stations (location_id);