#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudyPeriod {
    pub name: String,
    pub start_time: NaiveTime,
    pub duration: Duration,
    pub color: [f64; 3], // RGB values 0.0-1.0
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Timetable {
    pub periods: Vec<StudyPeriod>,
}

impl Timetable {
    pub fn add_period(&mut self, period: StudyPeriod) {
        self.periods.push(period);
        self.sort_periods();
    }
    
    pub fn total_study_time(&self) -> Duration {
        self.periods.iter()
            .map(|p| p.duration)
            .sum()
    }
    
    pub fn save_to_file(&self, path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
}
