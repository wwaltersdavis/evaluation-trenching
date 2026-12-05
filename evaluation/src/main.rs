mod intersects;
mod io;
mod run;
mod sites;
mod statistics;
mod trenches;

use anyhow::Result;
use statistics::Percentage;
use trenches::{
    layout::PlacementSettings,
    trench_config::{Distribution, TrenchConfig},
};

fn main() -> Result<()> {
    let selected_layer: Option<&str> = None;
    let placement_settings = PlacementSettings::default();

    let coverage_percentages = [1.0, 2.0, 3.0, 4.0, 5.0, 10.0, 15.0, 20.0];

    for coverage in coverage_percentages {
        let continuous =
            TrenchConfig::continuous(2.0, Distribution::Coverage(Percentage::from(coverage)));

        let parallel_array = TrenchConfig::parallel_array(
            2.0,
            30.0,
            Distribution::Coverage(Percentage::from(coverage)),
        );

        let standard_grid = TrenchConfig::standard_grid(
            2.0,
            30.0,
            Distribution::Coverage(Percentage::from(coverage)),
        );

        let test_pits =
            TrenchConfig::test_pits(1.0, Distribution::Coverage(Percentage::from(coverage)));

        for config in [continuous, parallel_array, standard_grid, test_pits].iter() {
            run::all_loes(config, selected_layer, &placement_settings)?;
        }
    }
    Ok(())
}
