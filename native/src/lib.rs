use napi::bindgen_prelude::{Float64Array, Result};
use napi_derive::napi;

mod detector;
mod model;

use detector::Detector;
use model::{Candle, Options};

#[napi]
pub struct HeadAndShouldersDetector {
    detector: Detector,
}

fn json(value: &impl serde::Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|error| napi::Error::from_reason(error.to_string()))
}

#[napi]
impl HeadAndShouldersDetector {
    #[napi(constructor)]
    pub fn new(options: String) -> Result<Self> {
        let options: Options = serde_json::from_str(&options)
            .map_err(|error| napi::Error::from_reason(error.to_string()))?;
        Ok(Self {
            detector: Detector::new(options),
        })
    }

    #[napi]
    pub fn next(
        &mut self,
        timestamp: f64,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
        volume: f64,
    ) -> Result<Option<String>> {
        self.detector
            .next(Candle {
                timestamp,
                open,
                high,
                low,
                close,
                volume,
            })
            .map(json)
            .transpose()
    }

    #[napi]
    pub fn snapshot(&self) -> Result<String> {
        json(&self.detector.snapshot())
    }

    /// Returns pairs of batch-relative indexes and pattern JSON.
    #[napi]
    pub fn scan(&mut self, candles: Float64Array) -> Result<String> {
        let mut chunks = candles.chunks_exact(6);
        if !chunks.remainder().is_empty() {
            return Err(napi::Error::from_reason(
                "Expected timestamp/open/high/low/close/volume rows",
            ));
        }
        let mut patterns = Vec::new();
        for (index, row) in chunks.by_ref().enumerate() {
            if let Some(pattern) = self.detector.next(Candle {
                timestamp: row[0],
                open: row[1],
                high: row[2],
                low: row[3],
                close: row[4],
                volume: row[5],
            }) {
                patterns.push((index, pattern.clone()));
            }
        }
        json(&patterns)
    }
}
