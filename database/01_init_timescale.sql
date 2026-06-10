-- 1. Enable TimescaleDB extension
CREATE EXTENSION IF NOT EXISTS timescaledb;

-- 2. Create the Node Metadata Table (Static)
CREATE TABLE IF NOT EXISTS node_metadata (
    h3_index VARCHAR(15) PRIMARY KEY,
    lat REAL NOT NULL,
    lon REAL NOT NULL,
    elevation REAL,
    lulc SMALLINT,
    is_ocean BOOLEAN
);

-- 3. Create the Time-Series Data Table
CREATE TABLE IF NOT EXISTS weather_data (
    timestamp TIMESTAMPTZ NOT NULL,
    h3_index VARCHAR(15) NOT NULL,
    temp_2m REAL,
    dewpoint REAL,
    humidity REAL,
    wind_u REAL,
    wind_v REAL,
    pressure REAL,
    solar_rad REAL,
    PRIMARY KEY (timestamp, h3_index)
);

-- 4. Convert weather_data to a Hypertable partitioned by timestamp
SELECT create_hypertable('weather_data', 'timestamp', if_not_exists => TRUE);

-- 5. Add a retention policy (Keep data for 10 years)
SELECT add_retention_policy('weather_data', INTERVAL '10 years');

-- 6. Create indexes for spatial query performance on the hypertable
CREATE INDEX IF NOT EXISTS ix_weather_data_h3 ON weather_data (h3_index, timestamp DESC);
