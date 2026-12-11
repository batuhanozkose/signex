use pcb_geom::{PointNm, euclidean_mst, ratsnest};
use signex_types::pcb::{Footprint, Pad, PadNet, PadShape, PadType, PcbBoard, Point};
use std::hint::black_box;
use std::time::Instant;
use uuid::Uuid;

fn make_board_grid(cols: usize, rows: usize) -> PcbBoard {
    let mut pads = Vec::with_capacity(cols * rows);
    let mut id = 1u128;
    for r in 0..rows {
        for c in 0..cols {
            let pad = Pad {
                uuid: Uuid::from_u128(id),
                number: id.to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Circle,
                position: Point::new(c as f64 * 2.54, r as f64 * 2.54),
                size: Point::new(0.8, 0.8),
                drill: None,
                layers: vec!["TopCopper".into()],
                net: Some(PadNet {
                    number: 1,
                    name: "GND".into(),
                }),
                roundrect_ratio: 0.0,
                trapezoid_delta: Default::default(),
                custom_outline: Vec::new(),
                rotation: 0.0,
                layer_sizes: None,
                removed_rings: Vec::new(),
                net_locked: false,
                thermal: Default::default(),
                mask: Default::default(),
                unknown: Default::default(),
                unknown_columns: Default::default(),
            };
            pads.push(pad);
            id += 1;
        }
    }
    let fp = Footprint {
        uuid: Uuid::from_u128(0xdead_beef),
        reference: "U1".into(),
        value: "BGA".into(),
        footprint_id: String::new(),
        position: Point::new(0.0, 0.0),
        rotation: 0.0,
        layer: "TopCopper".into(),
        locked: false,
        cutouts: Vec::new(),
        schematic_link: None,
        library_ref: None,
        component: Default::default(),
        pads,
        graphics: Vec::new(),
        properties: Vec::new(),
        unknown: Default::default(),
        unknown_columns: Default::default(),
    };
    PcbBoard {
        sketch: None,
        stackup: None,
        rooms: Vec::new(),
        options: Default::default(),
        uuid: Uuid::nil(),
        version: 1,
        generator: String::new(),
        thickness: 1.6,
        outline: Vec::new(),
        layers: Vec::new(),
        setup: None,
        nets: Vec::new(),
        footprints: vec![fp],
        segments: Vec::new(),
        vias: Vec::new(),
        zones: Vec::new(),
        graphics: Vec::new(),
        texts: Vec::new(),
        free: Default::default(),
        unknown: Default::default(),
    }
}

#[test]
fn bench_ratsnest_and_mst() {
    for (name, cols, rows) in [
        ("ratsnest_500_pads", 25, 20),
        ("ratsnest_1500_pads", 50, 30),
        ("ratsnest_2500_pads", 50, 50),
    ] {
        let board = make_board_grid(cols, rows);
        let lines = ratsnest(black_box(&board));
        assert_eq!(lines.len(), cols * rows - 1);
        let iters = if cols * rows <= 500 { 10 } else { 3 };
        let t0 = Instant::now();
        for _ in 0..iters {
            let r = ratsnest(black_box(&board));
            black_box(r);
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / (iters as f64);
        println!("BENCH pcb_geom::{name}: {us:.1} us ({} lines)", lines.len());
    }

    for n in [1000usize, 3000usize] {
        let pts: Vec<PointNm> = (0..n)
            .map(|i| {
                let x = ((i * 7919) % 100_000) as i64 * 1000;
                let y = ((i * 104729) % 100_000) as i64 * 1000;
                PointNm::new(x, y)
            })
            .collect();
        let edges = euclidean_mst(black_box(&pts));
        assert_eq!(edges.len(), n - 1);
        let iters = 3;
        let t0 = Instant::now();
        for _ in 0..iters {
            let r = euclidean_mst(black_box(&pts));
            black_box(r);
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / (iters as f64);
        println!("BENCH pcb_geom::euclidean_mst_{n}: {us:.1} us");
    }
}
