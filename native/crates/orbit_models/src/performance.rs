use crate::model::{EvidenceFreshness, ModelKey};
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RequestTiming {
    pub request_start: Duration,
    pub first_meaningful_output: Option<Duration>,
    pub last_meaningful_output: Option<Duration>,
    pub stream_completion: Option<Duration>,
}

impl RequestTiming {
    pub fn ttft(&self) -> Result<Option<Duration>, PerformanceError> {
        match self.first_meaningful_output {
            Some(first) if first >= self.request_start => Ok(Some(first - self.request_start)),
            Some(_) => Err(PerformanceError::OutOfOrderTiming),
            None => Ok(None),
        }
    }

    pub fn output_tps_milli(&self, output_tokens: u64) -> Result<Option<u64>, PerformanceError> {
        if output_tokens == 0 {
            return Ok(None);
        }
        let (Some(first), Some(last)) = (self.first_meaningful_output, self.last_meaningful_output)
        else {
            return Ok(None);
        };
        if last < first {
            return Err(PerformanceError::OutOfOrderTiming);
        }
        let interval_ms = last
            .checked_sub(first)
            .ok_or(PerformanceError::OutOfOrderTiming)?
            .as_millis();
        if interval_ms == 0 {
            return Ok(None);
        }
        let numerator = u128::from(output_tokens)
            .checked_mul(1_000)
            .ok_or(PerformanceError::Overflow)?;
        let rate = numerator / interval_ms;
        u64::try_from(rate)
            .map(Some)
            .map_err(|_| PerformanceError::Overflow)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetricSource {
    Observed,
    Estimated,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PerformanceSample {
    pub ttft_ms: Option<u64>,
    pub output_tps_milli: Option<u64>,
    pub source: MetricSource,
    pub observed_at_ms: u64,
    pub freshness: EvidenceFreshness,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PerformanceSummary {
    pub sample_count: usize,
    pub latest: Option<PerformanceSample>,
    pub average_ttft_ms: Option<u64>,
    pub average_output_tps_milli: Option<u64>,
    pub recent_ttft_ms: Option<u64>,
    pub freshness: EvidenceFreshness,
    pub confidence: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PerformanceUpdate {
    Inserted,
    EstimatedIgnored,
    CapacityExceeded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PerformanceError {
    OutOfOrderTiming,
    Overflow,
}

#[derive(Clone, Debug)]
pub struct PerformanceStore {
    model_capacity: usize,
    sample_capacity_per_model: usize,
    total_sample_capacity: usize,
    samples: BTreeMap<ModelKey, VecDeque<PerformanceSample>>,
    total_samples: usize,
}

impl PerformanceStore {
    pub fn new(
        model_capacity: usize,
        sample_capacity_per_model: usize,
        total_sample_capacity: usize,
    ) -> Self {
        Self {
            model_capacity,
            sample_capacity_per_model,
            total_sample_capacity,
            samples: BTreeMap::new(),
            total_samples: 0,
        }
    }

    pub fn model_count(&self) -> usize {
        self.samples.len()
    }

    pub fn sample_count(&self) -> usize {
        self.total_samples
    }

    pub fn record(&mut self, key: ModelKey, sample: PerformanceSample) -> PerformanceUpdate {
        if sample.source != MetricSource::Observed {
            return PerformanceUpdate::EstimatedIgnored;
        }
        if self.sample_capacity_per_model == 0 || self.total_sample_capacity == 0 {
            return PerformanceUpdate::CapacityExceeded;
        }
        if !self.samples.contains_key(&key) && self.samples.len() >= self.model_capacity {
            return PerformanceUpdate::CapacityExceeded;
        }
        if self.total_samples >= self.total_sample_capacity {
            if let Some(oldest_bucket) = self.samples.values_mut().find(|items| !items.is_empty()) {
                oldest_bucket.pop_front();
                self.total_samples -= 1;
            } else {
                return PerformanceUpdate::CapacityExceeded;
            }
        }
        let bucket = self.samples.entry(key).or_default();
        if bucket.len() >= self.sample_capacity_per_model {
            bucket.pop_front();
            self.total_samples -= 1;
        }
        bucket.push_back(sample);
        self.total_samples += 1;
        PerformanceUpdate::Inserted
    }

    pub fn summary(&self, key: &ModelKey) -> PerformanceSummary {
        let Some(samples) = self.samples.get(key) else {
            return PerformanceSummary::default();
        };
        let observed: Vec<&PerformanceSample> = samples
            .iter()
            .filter(|sample| sample.source == MetricSource::Observed)
            .collect();
        if observed.is_empty() {
            return PerformanceSummary::default();
        }
        let average_ttft_ms = average(observed.iter().filter_map(|sample| sample.ttft_ms));
        let average_output_tps_milli =
            average(observed.iter().filter_map(|sample| sample.output_tps_milli));
        let latest = observed.last().copied().cloned();
        PerformanceSummary {
            sample_count: observed.len(),
            recent_ttft_ms: latest.as_ref().and_then(|sample| sample.ttft_ms),
            freshness: latest
                .as_ref()
                .map_or(EvidenceFreshness::Unknown, |sample| sample.freshness),
            confidence: observed.len().min(u8::MAX as usize) as u8,
            latest,
            average_ttft_ms,
            average_output_tps_milli,
        }
    }

    pub fn summaries(&self) -> impl Iterator<Item = (&ModelKey, PerformanceSummary)> {
        self.samples.keys().map(|key| (key, self.summary(key)))
    }
}

fn average(values: impl Iterator<Item = u64>) -> Option<u64> {
    let mut total = 0u128;
    let mut count = 0u128;
    for value in values {
        total = total.checked_add(u128::from(value))?;
        count += 1;
    }
    u64::try_from(total / count).ok()
}
