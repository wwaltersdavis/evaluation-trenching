use geo::MultiPolygon;

#[derive(Debug, Clone)]
pub struct ArchFeature {
    pub multipolygon: MultiPolygon<f64>,
    pub period: String,
    pub feature_type: String,
    pub monument: String,
    pub area: f64,
}

impl ArchFeature {
    pub fn iter_categories(&self) -> impl Iterator<Item = (&str, &str)> {
        vec![
            ("All", "All"), // Every feature belongs to the "All" category
            ("Period", self.period.as_str()),
            ("Type", self.feature_type.as_str()),
            ("Monument", self.monument.as_str()),
        ]
        .into_iter()
    }
}
