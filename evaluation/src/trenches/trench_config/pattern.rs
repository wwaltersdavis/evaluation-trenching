#[derive(Debug, Clone, Copy)]
pub enum PatternName {
    Continuous,
    ParallelArray,
    StandardGrid,
    TestPits,
    Herringbone,
    CentreLine,
}

impl PatternName {
    pub fn as_str(&self) -> &str {
        match self {
            PatternName::Continuous => "Continuous",
            PatternName::ParallelArray => "ParallelArray",
            PatternName::StandardGrid => "StandardGrid",
            PatternName::TestPits => "TestPits",
            PatternName::Herringbone => "Herringbone",
            PatternName::CentreLine => "CentreLine",
        }
    }
}
