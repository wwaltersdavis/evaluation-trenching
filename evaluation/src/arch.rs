use geo::{MultiPolygon, Polygon};
use std::collections::HashSet;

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

#[derive(Debug)]
pub struct TestLocation {
    pub site_name: String,
    pub limit_of_excavation: Polygon,
    pub features: Vec<ArchFeature>,
}

impl TestLocation {
    pub fn unique_categories(&self) -> HashSet<(&str, &str)> {
        let mut unique_categories = HashSet::new();
        for feature in &self.features {
            for category in feature.iter_categories() {
                unique_categories.insert(category);
            }
        }
        unique_categories
    }
}
