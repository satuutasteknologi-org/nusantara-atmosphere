use crate::models::{H3TelemetryNode, RawTelemetry};
use h3o::Resolution;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::mpsc;
use tracing::{error, info};

pub struct TelemetryIngester {
    pub tx: mpsc::Sender<RawTelemetry>,
}

impl TelemetryIngester {
    pub fn new(db_pool: Arc<PgPool>) -> Self {
        // High-capacity channel to handle burst spikes (Backpressure Control)
        let (tx, mut rx) = mpsc::channel::<RawTelemetry>(1_000_000);

        let pool = db_pool.clone();
        
        tokio::spawn(async move {
            let mut batch = Vec::with_capacity(50_000);
            
            while let Some(raw_msg) = rx.recv().await {
                // 1. Spatialize: Convert to H3 Index
                if let Ok(h3_node) = H3TelemetryNode::from_raw(&raw_msg, Resolution::Eight) {
                    batch.push(h3_node);
                }

                // 2. Batch Processing to TimescaleDB
                if batch.len() >= 50_000 {
                    let current_batch = std::mem::replace(&mut batch, Vec::with_capacity(50_000));
                    let pool_clone = pool.clone();
                    
                    // Spawn DB write to avoid blocking the ingestion pipeline
                    tokio::spawn(async move {
                        if let Err(e) = Self::persist_batch(&pool_clone, &current_batch).await {
                            error!("Failed to persist batch to TimescaleDB: {}", e);
                        } else {
                            info!("Successfully persisted batch of {}", current_batch.len());
                        }
                    });
                }
            }
        });

        Self { tx }
    }

    async fn persist_batch(pool: &PgPool, batch: &[H3TelemetryNode]) -> Result<(), sqlx::Error> {
        // Optimized bulk insert using UNNEST for TimescaleDB
        let mut timestamps = Vec::with_capacity(batch.len());
        let mut h3_indices = Vec::with_capacity(batch.len());
        let mut temps = Vec::with_capacity(batch.len());
        let mut wind_us = Vec::with_capacity(batch.len());
        let mut wind_vs = Vec::with_capacity(batch.len());
        let mut pressures = Vec::with_capacity(batch.len());

        for node in batch {
            // Unix timestamp to Postgres timestamp
            let ts = chrono::DateTime::from_timestamp(node.timestamp, 0)
                .unwrap_or_default();
            timestamps.push(ts);
            h3_indices.push(node.h3_index.clone());
            temps.push(node.temp_2m);
            wind_us.push(node.wind_u);
            wind_vs.push(node.wind_v);
            pressures.push(node.pressure);
        }

        sqlx::query!(
            r#"
            INSERT INTO weather_data (timestamp, h3_index, temp_2m, wind_u, wind_v, pressure)
            SELECT * FROM UNNEST($1::timestamptz[], $2::varchar[], $3::real[], $4::real[], $5::real[], $6::real[])
            ON CONFLICT (timestamp, h3_index) DO UPDATE 
            SET temp_2m = EXCLUDED.temp_2m,
                wind_u = EXCLUDED.wind_u,
                wind_v = EXCLUDED.wind_v,
                pressure = EXCLUDED.pressure
            "#,
            &timestamps as &[chrono::DateTime<chrono::Utc>],
            &h3_indices as &[String],
            &temps as &[f32],
            &wind_us as &[f32],
            &wind_vs as &[f32],
            &pressures as &[f32]
        )
        .execute(pool)
        .await?;

        Ok(())
    }
}
