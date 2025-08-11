
// src/data/study_period.rs - StudyPeriod data structure
use chrono::{Duration, NaiveTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyPeriod {
    pub name: String,
    pub start_time: NaiveTime,
    pub duration: Duration,
    pub color: [f64; 3], // RGB values 0.0-1.0
}

impl StudyPeriod {
    pub fn new(name: String, start_time: NaiveTime, duration: Duration) -> Self {
        Self {
            name,
            start_time,
            duration,
            color: [0.5, 0.5, 1.0], // Default blue color
        }
    }

    pub fn end_time(&self) -> NaiveTime {
        self.start_time + self.duration
    }

    pub fn duration_minutes(&self) -> i64 {
        self.duration.num_minutes()
    }
}
