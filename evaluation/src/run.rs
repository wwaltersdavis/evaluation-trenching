use crate::{
    intersects, io,
    statistics::{write_layout_stats_to_csv, write_to_csv, LayoutStatsRow, StatsMap},
    trenches::layout,
    trenches::trench_config::TrenchConfig,
};
use anyhow::Result;
use rayon::prelude::*;
use std::time::Instant;

pub fn all_loes(
    config: &TrenchConfig,
    selected_layer: Option<&str>,
    placement_settings: &layout::PlacementSettings,
) -> Result<()> {
    println!("\nRunning {:?} on all LOEs", config.pattern_name);
    let test_locations = io::read_all_test_location_data(selected_layer)?;

    let now = Instant::now();

    let mut total_trench_creation_time = 0;
    let mut total_testing_time = 0;

    let mut all_stats_map: StatsMap = StatsMap::new();
    let mut layout_stats_rows: Vec<LayoutStatsRow> = Vec::new();

    for test_location in &test_locations {
        let trenches_time = Instant::now();
        let trench_layouts = layout::create_layouts(config, test_location, placement_settings);
        total_trench_creation_time += trenches_time.elapsed().as_millis();

        let testing_time = Instant::now();

        match trench_layouts {
            Some(trench_layouts) => {
                let layout_results: Vec<(layout::TrenchLayout, StatsMap)> = trench_layouts
                    .into_par_iter()
                    .map(|trench_layout| {
                        let stats_map = intersects::test_features_for_layout(
                            &test_location.features,
                            &trench_layout,
                            test_location.site_name.as_str(),
                            test_location.loe_id.as_str(),
                        );
                        (trench_layout, stats_map)
                    })
                    .collect();

                all_stats_map.add_from_maps(
                    &layout_results
                        .iter()
                        .map(|(_, stats_map)| stats_map.clone())
                        .collect(),
                );

                for (layout, stats_map) in layout_results {
                    layout_stats_rows.push(LayoutStatsRow::f(
                        test_location,
                        config,
                        &config.distribution,
                        placement_settings.layouts_per_loe,
                        &layout,
                        stats_map
                            .overall_stats()
                            .expect("No overall stats found for layout"),
                    ));
                }
            }
            None => {
                println!("No trenches created for LOE");
                continue;
            }
        }

        total_testing_time += testing_time.elapsed().as_millis();
    }

    println!(
        "Creating trenches took: {:?}s",
        total_trench_creation_time as f64 / 1000.0
    );
    println!(
        "Testing trenches took: {:?}s",
        total_testing_time as f64 / 1000.0
    );

    println!("{}", all_stats_map.overall_stats_message());

    let output_path = format!(
        "../data/results_{:?}_{}.csv",
        config.pattern_name,
        config.distribution.to_file_string()
    );

    write_to_csv(
        output_path.as_str(),
        config,
        &config.distribution,
        all_stats_map,
    )?;

    let layout_output_path = format!(
        "../data/results_{:?}_{}_layouts.csv",
        config.pattern_name,
        config.distribution.to_file_string()
    );
    write_layout_stats_to_csv(layout_output_path.as_str(), &layout_stats_rows)?;

    println!("Saved CSV: {}", output_path);
    println!("Testing took: {:?}", now.elapsed());
    Ok(())
}
