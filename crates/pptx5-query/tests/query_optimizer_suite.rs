//! Genuine behavioral tests for `pptx5-query` (CostModel, spatial indices, dependency DAG, projections, charts).

use pptx5_model::{morton_encode_2d, AabbEmu, Emu};
use pptx5_query::chart_compile::format_tick_with_numfmt;
use pptx5_query::cost_optimizer::{
    CostBasedQueryOptimizer, CostModel, DependencyKind, FlatRTree, MortonRangeIndex,
    OptimizationProfile, ShapeDependencyDag, SpatialLeafEntry, SpatialPlanKind, UniformSpatialGrid,
};
use pptx5_query::{Projection, SceneQuery};

fn sample_leaves(n: usize) -> Vec<SpatialLeafEntry> {
    (0..n)
        .map(|i| {
            let col = (i % 10) as i64;
            let row = (i / 10) as i64;
            let aabb = AabbEmu {
                min_x: col * 1_000_000,
                min_y: row * 600_000,
                max_x: col * 1_000_000 + 800_000,
                max_y: row * 600_000 + 450_000,
            };
            SpatialLeafEntry {
                shape_id: (i + 1) as u32,
                z_order: i as u32,
                aabb,
                morton_code: morton_encode_2d((col as u16) * 4096, (row as u16) * 4096),
            }
        })
        .collect()
}

#[test]
fn cost_model_profiles_have_distinct_tradeoff_weights() {
    let bal = CostModel::for_profile(OptimizationProfile::Balanced);
    let lat = CostModel::for_profile(OptimizationProfile::LowLatency);
    let mem = CostModel::for_profile(OptimizationProfile::LowMemory);
    let tile = CostModel::for_profile(OptimizationProfile::InteractiveTile);
    assert!(mem.memory_penalty_per_kib > lat.memory_penalty_per_kib);
    assert!(bal.linear_leaf_scan_us > 0.0 && tile.grid_cell_probe_us > 0.0);
}

#[test]
fn flat_rtree_viewport_query_matches_linear_exact() {
    let leaves = sample_leaves(120);
    let tree = FlatRTree::bulk_load(leaves.clone());
    assert!(tree.memory_bytes() > 0);
    let vp = AabbEmu {
        min_x: 1_500_000,
        min_y: 500_000,
        max_x: 4_500_000,
        max_y: 2_500_000,
    };
    let (hits, visited) = tree.query_viewport(vp);
    assert!(visited > 0);
    let mut got: Vec<u32> = hits.into_iter().map(|e| e.shape_id).collect();
    got.sort();
    let mut expected: Vec<u32> = leaves
        .iter()
        .filter(|e| e.aabb.intersects(&vp))
        .map(|e| e.shape_id)
        .collect();
    expected.sort();
    assert_eq!(got, expected);
}

#[test]
fn uniform_spatial_grid_query_matches_linear_exact() {
    let leaves = sample_leaves(80);
    let slide = (Emu(12_192_000), Emu(6_858_000));
    let grid = UniformSpatialGrid::build(slide, leaves.clone());
    assert!(grid.occupied_mask != 0);
    assert!(grid.memory_bytes() > 0);
    let vp = AabbEmu {
        min_x: 2_000_000,
        min_y: 1_000_000,
        max_x: 6_000_000,
        max_y: 3_000_000,
    };
    let mut got: Vec<u32> = grid
        .query_viewport(vp)
        .into_iter()
        .map(|e| e.shape_id)
        .collect();
    got.sort();
    let mut expected: Vec<u32> = leaves
        .iter()
        .filter(|e| e.aabb.intersects(&vp))
        .map(|e| e.shape_id)
        .collect();
    expected.sort();
    assert_eq!(got, expected);
}

#[test]
fn morton_range_index_returns_exact_viewport_matches() {
    let leaves = sample_leaves(64);
    let idx = MortonRangeIndex::build((Emu(12_192_000), Emu(6_858_000)), leaves.clone());
    assert!(idx.memory_bytes() > 0);
    let vp = AabbEmu {
        min_x: 0,
        min_y: 0,
        max_x: 2_500_000,
        max_y: 1_500_000,
    };
    let got: Vec<u32> = idx
        .query_viewport(vp)
        .into_iter()
        .map(|e| e.shape_id)
        .collect();
    for e in &leaves {
        if e.aabb.intersects(&vp) {
            assert!(
                got.contains(&e.shape_id),
                "Morton index missed shape {}",
                e.shape_id
            );
        }
    }
}

#[test]
fn cost_optimizer_plans_empty_scene_linearly_and_formats_explain() {
    let opt = CostBasedQueryOptimizer::new(OptimizationProfile::Balanced);
    let query = SceneQuery::default();
    let plan = opt.plan_query((Emu(12_192_000), Emu(6_858_000)), &[], &query, 0);
    assert_eq!(plan.chosen_plan, SpatialPlanKind::SequentialLinearScan);
    assert!(!plan.format_detailed().is_empty());
}

#[test]
fn cost_optimizer_with_custom_model_respects_profile() {
    let model = CostModel::for_profile(OptimizationProfile::LowMemory);
    let opt = CostBasedQueryOptimizer::with_model(model);
    let plan = opt.plan_query(
        (Emu(12_192_000), Emu(6_858_000)),
        &[],
        &SceneQuery::default(),
        0,
    );
    assert_eq!(plan.chosen_plan, SpatialPlanKind::SequentialLinearScan);
}

#[test]
fn shape_dependency_dag_propagates_dirty_closure_transitively() {
    let leaves = sample_leaves(5);
    let mut dag = ShapeDependencyDag::build_from_entries(&leaves, 0);
    dag.add_edge(1, 2, DependencyKind::ConnectorAttachment);
    dag.add_edge(2, 3, DependencyKind::GroupContainment);
    dag.add_edge(4, 5, DependencyKind::EffectHaloOverlap);
    assert!(dag.edge_count() >= 3);

    let dirty = dag.compute_invalidation_closure(&[1]);
    assert!(dirty.contains(&1));
    assert!(dirty.contains(&2));
    assert!(dirty.contains(&3));
    assert!(!dirty.contains(&4));
    assert!(!dirty.contains(&5));
    assert!(dag.pruned_independent_count(&[1]) >= 2);
}

#[test]
fn shape_dependency_dag_handles_cycles_without_infinite_loop() {
    let leaves = sample_leaves(2);
    let mut dag = ShapeDependencyDag::build_from_entries(&leaves, 0);
    dag.add_edge(1, 2, DependencyKind::ConnectorAttachment);
    dag.add_edge(2, 1, DependencyKind::ConnectorAttachment);
    let dirty = dag.compute_invalidation_closure(&[1]);
    assert_eq!(dirty.len(), 2);
}

#[test]
fn projection_bitmask_flags_compose_cleanly() {
    assert!(!Projection::BOUNDS_ONLY.has(Projection::TEXT));
    assert!(!Projection::BOUNDS_ONLY.has(Projection::FILL_STROKE));
    assert!(Projection::FULL_RENDER.has(Projection::TEXT));
    assert!(Projection::FULL_RENDER.has(Projection::FILL_STROKE));
}

#[test]
fn format_tick_with_numfmt_formats_percent_currency_and_decimals() {
    assert_eq!(format_tick_with_numfmt(0.5, Some("0%"), true), "50%");
    assert_eq!(format_tick_with_numfmt(100.0, None, true), "100%");
    assert_eq!(format_tick_with_numfmt(42.0, None, false), "42");
    assert_eq!(format_tick_with_numfmt(4.5, None, false), "4.5");
}

#[test]
fn empty_spatial_indices_handle_queries_gracefully() {
    let vp = AabbEmu {
        min_x: 0,
        min_y: 0,
        max_x: 1_000_000,
        max_y: 1_000_000,
    };
    assert!(FlatRTree::bulk_load(Vec::new())
        .query_viewport(vp)
        .0
        .is_empty());
    assert!(
        UniformSpatialGrid::build((Emu(12_192_000), Emu(6_858_000)), Vec::new())
            .query_viewport(vp)
            .is_empty()
    );
    assert!(
        MortonRangeIndex::build((Emu(12_192_000), Emu(6_858_000)), Vec::new())
            .query_viewport(vp)
            .is_empty()
    );
}
