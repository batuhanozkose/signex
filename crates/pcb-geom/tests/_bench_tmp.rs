use pcb_geom::{PointNm, euclidean_mst, ratsnest};
use signex_types::pcb::{Footprint, Pad, PadShape, PadType, PcbBoard, Point};
use std::hint::black_box;
use std::time::Instant;
use uuid::Uuid;

fn make_board_grid(cols: usize, rows: usize) -> PcbBoard {
    let mut pads = Vec::with_capacity(cols * rows);
    let mut id = 1u128;
    for r in 0..rows {
        for c in 0..cols {
            let mut pad = Pad::new(
                Uuid::from_u128(id),
                format!("{id}"),
                Point::new(c as f64 * 2.54, r as f64 * 2.54),
                Point::new(0.8, 0.8),
                PadShape::Circle,
                PadType::Smd,
                vec!["TopCopper".into()],
            );
            pad.net = Some((1, "GND".into()));
            pads.push(pad);
            id += 1;
        }
    }
    let fp = Footprint {
        uuid: Uuid::from_u128(0xdead_beef),
        reference: "U1".into(),
        value: "BGA".into(),
        layer: "TopCopper".into(),
        position: Point::new(0.0, 0.0),
        rotation: 0.0,
        pads,
        drawings: Vec::new(),
        keepouts: Vec::new(),
        cutouts: Vec::new(),
        pockets: Vec::new(),
        courtyard: None,
        body: None,
        height_mm: None,
        locked: false,
        library_ref: None,
        library_part: None,
        properties: Vec::new(),
    };
    let mut board = PcbBoard::default();
    board.footprints.push(fp);
    board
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
