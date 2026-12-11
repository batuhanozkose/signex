use signex_sketch::geom::{Point2, ear_clip};
use std::hint::black_box;
use std::time::Instant;

fn make_gear(teeth: usize) -> Vec<Point2> {
    let n = teeth * 4;
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let angle = (i as f64) * std::f64::consts::TAU / (n as f64);
        let r = if (i % 4) < 2 { 100.0 } else { 80.0 };
        pts.push(Point2::new(r * angle.cos(), r * angle.sin()));
    }
    pts
}

fn make_convex_circle(n: usize) -> Vec<Point2> {
    (0..n)
        .map(|i| {
            let a = (i as f64) * std::f64::consts::TAU / (n as f64);
            Point2::new(50.0 * a.cos(), 50.0 * a.sin())
        })
        .collect()
}

fn make_spiral_comb(n: usize) -> Vec<Point2> {
    let mut pts = Vec::with_capacity(n * 2 + 2);
    pts.push(Point2::new(0.0, 0.0));
    pts.push(Point2::new((n as f64) * 2.0, 0.0));
    for i in (0..n).rev() {
        let x = (i as f64) * 2.0;
        pts.push(Point2::new(x + 1.0, 10.0));
        pts.push(Point2::new(x, 2.0));
    }
    pts
}

#[test]
fn bench_ear_clip() {
    for (name, poly) in [
        ("convex_1000", make_convex_circle(1000)),
        ("convex_4000", make_convex_circle(4000)),
        ("gear_1000", make_gear(250)),
        ("gear_2000", make_gear(500)),
        ("gear_4000", make_gear(1000)),
        ("comb_2002", make_spiral_comb(1000)),
    ] {
        let tris = ear_clip(black_box(&poly));
        assert_eq!(tris.len(), poly.len() - 2, "{name} failed");
        let iters = if poly.len() <= 1000 { 10 } else { 3 };
        let t0 = Instant::now();
        for _ in 0..iters {
            let r = ear_clip(black_box(&poly));
            black_box(r);
        }
        let us = t0.elapsed().as_secs_f64() * 1e6 / (iters as f64);
        println!("BENCH triangulate::{name}: {us:.1} us ({} tris)", tris.len());
    }
}
