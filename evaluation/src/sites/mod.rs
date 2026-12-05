mod archeological_feature;
pub use archeological_feature::ArchFeature;

use geo::Polygon;
use std::collections::HashSet;

#[derive(Debug)]
pub struct TestLocation {
    pub site_name: String,
    pub loe_index: usize,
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
