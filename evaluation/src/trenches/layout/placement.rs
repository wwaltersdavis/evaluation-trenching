use crate::{
    sites::TestLocation,
    trenches::trench_config::{Degree, Structure, TrenchConfig},
    Args,
};

use geo::{AffineTransform, Point};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha12Rng;

#[derive(Debug, Copy, Clone)]
pub struct Placement {
    pub angle: Degree,
    pub x_phase: f64,
    pub y_phase: f64,
    pub seed: u64,
}

impl Placement {
    pub fn get_transform(&self, centroid: Point, spacing: f64) -> AffineTransform {
        AffineTransform::translate(self.x_phase * spacing, self.y_phase * spacing)
            .rotated(self.angle.0, centroid)
    }
}

#[derive(Debug, Copy, Clone)]
pub struct PlacementSettings {
    pub layouts_per_loe: usize,
    pub base_seed: u64,
}

impl Default for PlacementSettings {
    fn default() -> Self {
        Self {
            layouts_per_loe: 180,
            base_seed: 10,
        }
    }
}

impl PlacementSettings {
    pub fn from_args(args: &Args) -> Self {
        let mut settings = Self::default();
        if let Some(seed) = args.seed {
            settings.base_seed = seed;
        }
        if let Some(layouts_per_loe) = args.layouts_per_loe {
            settings.layouts_per_loe = layouts_per_loe;
        }
        println!(
            "Using placement settings: layouts_per_loe={}, base_seed={}",
            settings.layouts_per_loe, settings.base_seed
        );
        settings
    }
}

impl PlacementSettings {
    pub fn get_placements(
        self,
        trench_config: &TrenchConfig,
        test_location: &TestLocation,
    ) -> Vec<Placement> {
        let derived_seed = self.derive_loe_seed(test_location);
        let mut rng = ChaCha12Rng::seed_from_u64(derived_seed);
        let maximum_angle = trench_config.structure.get_rotational_symmetry() as f64;

        (0..self.layouts_per_loe)
            .map(|_| Placement {
                angle: Degree(rng.random_range(0.0..maximum_angle)),
                x_phase: rng.random_range(-1.0..1.0),
                y_phase: match trench_config.structure {
                    Structure::Parallel(_) => 0.0,
                    Structure::Array(_, _) => rng.random_range(-1.0..1.0),
                },
                seed: derived_seed,
            })
            .collect()
    }

    fn derive_loe_seed(&self, test_location: &TestLocation) -> u64 {
        let mut derived_seed = self.base_seed;
        for byte in test_location
            .site_name
            .bytes()
            .chain(test_location.loe_id.bytes())
        {
            derived_seed = derived_seed.wrapping_mul(31).wrapping_add(byte as u64);
        }
        derived_seed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geo::AffineOps;

    #[test]
    fn test_placement_transform() {
        let placement = Placement {
            angle: Degree(90.0),
            x_phase: 2.0,
            y_phase: -1.0,
            seed: 0,
        };
        let centroid = Point::new(0.0, 0.0);
        let spacing = 2.0;
        let point = Point::new(1.0, 1.0);

        let transform = placement.get_transform(centroid, spacing);
        let transformed_point = point.affine_transform(&transform);

        // Check that the transformed point is approximately (1.0, 5.0)
        // Use this as hitting floating point compariosn issue with
        // left: 1.0000000000000004
        // right: 1.0
        let eps = 1e-9;
        assert!((transformed_point.x() - 1.0).abs() < eps);
        assert!((transformed_point.y() - 5.0).abs() < eps);
    }
}
