use crate::statistics::Percentage;

#[derive(Debug, Clone, Copy)]
pub enum Distribution {
    Spacing(f64),         // meters
    Coverage(Percentage), // percentage coverage
}

impl Distribution {
    pub fn to_file_string(&self) -> String {
        match self {
            Distribution::Spacing(value) => format!("spacing_{}m", value).to_string(),
            Distribution::Coverage(value) => format!("coverage_{}pct", value.0).to_string(),
        }
    }

    pub fn nominal_coverage_percent(&self) -> Option<Percentage> {
        match self {
            Distribution::Coverage(value) => Some(*value),
            Distribution::Spacing(_) => None,
        }
    }
}
