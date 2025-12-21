use perf_event::events::Hardware;
use perf_event::{Builder, Counter};
use plotters::prelude::*;
use plotters::series::LineSeries;
use std::fs::File;
use std::hint::black_box;
use std::io::{BufWriter, Write};

// Randomizer: same mixing constants as the C++ version.
#[inline]
fn rng(mut h: u64) -> u64 {
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    h
}

#[inline(never)]
fn cond_sum_random(mut howmany: u64, out: &mut [u64]) {
    let mut idx = 0usize;
    while howmany != 0 {
        let randomval = rng(howmany);
        if (randomval & 1) == 1 {
            out[idx] = randomval;
            idx += 1;
        }
        howmany -= 1;
    }
}

struct BranchMissCounter {
    counter: Counter,
}

impl BranchMissCounter {
    fn new() -> Self {
        let counter = Builder::new()
            .kind(Hardware::BRANCH_MISSES)
            .build()
            .expect("create branch misses counter");
        Self { counter }
    }

    fn reset(&mut self) {
        self.counter.reset().expect("reset branch misses");
    }

    fn enable(&mut self) {
        self.counter.enable().expect("enable branch misses");
    }

    fn disable(&mut self) {
        self.counter.disable().expect("disable branch misses");
    }

    fn read(&mut self) -> u64 {
        self.counter.read().expect("read branch misses")
    }
}

fn measure_branch_misses<F>(counter: &mut BranchMissCounter, f: F) -> u64
where
    F: FnOnce(),
{
    counter.reset();
    counter.enable();
    f();
    counter.disable();
    counter.read()
}

fn branch_ratio(howmany: u64) -> f64 {
    if howmany == 0 {
        return 0.0;
    }
    let mut ones = 0u64;
    let mut remaining = howmany;
    while remaining != 0 {
        let randomval = rng(remaining);
        ones += randomval & 1;
        remaining -= 1;
    }
    ones as f64 / howmany as f64
}

fn write_svg(
    path: &str,
    sizes_data: &[(u64, Vec<(u64, f64)>)],
    max_iter: u64,
) -> std::io::Result<()> {
    let mut y_max = 0.0;
    for (_, series) in sizes_data {
        for &(_, y) in series {
            if y > y_max {
                y_max = y;
            }
        }
    }
    if y_max == 0.0 {
        y_max = 1.0;
    } else {
        y_max *= 1.05;
    }
    let root = SVGBackend::new(path, (1000, 700)).into_drawing_area();
    root.fill(&WHITE).map_err(std::io::Error::other)?;
    let max_log2 = (max_iter as f64).log2();
    let x_max = max_log2 + 0.7;
    let mut chart = ChartBuilder::on(&root)
        .margin(10)
        .x_label_area_size(45)
        .y_label_area_size(70)
        .build_cartesian_2d(0f64..x_max, 0f64..y_max)
        .map_err(std::io::Error::other)?;
    chart
        .configure_mesh()
        .x_desc("Iterations (log2 scale)")
        .y_desc("branch_misses_per_value")
        .x_labels(max_log2.ceil() as usize + 1)
        .x_label_formatter(&|x| format!("{}", (2f64).powf(*x).round() as u64))
        .disable_y_mesh()
        .x_max_light_lines(0)
        .draw()
        .map_err(std::io::Error::other)?;

    let mut labels: Vec<(u64, f64, PaletteColor<Palette99>)> = Vec::new();
    for (idx, (size, series)) in sizes_data.iter().enumerate() {
        let color = Palette99::pick(idx);
        let data = series
            .iter()
            .map(|(iter, value)| ((*(iter) as f64).log2(), *value));
        chart
            .draw_series(LineSeries::new(data, &color))
            .map_err(std::io::Error::other)?
            .label(format!("size {}", size));
        if let Some(&(last_iter, last_value)) = series.last() {
            let _ = last_iter;
            labels.push((*size, last_value, color));
        }
    }

    if !labels.is_empty() {
        labels.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let plot_height = chart.plotting_area().dim_in_pixel().1 as f64;
        let gap_px = 18.0;
        let gap_data = if plot_height > 0.0 {
            gap_px / plot_height * y_max
        } else {
            0.0
        };
        let range = y_max;
        let required = gap_data * (labels.len().saturating_sub(1) as f64);
        if range > 0.0 && required > range {
            let step = range / (labels.len().saturating_sub(1) as f64).max(1.0);
            for (i, label) in labels.iter_mut().enumerate() {
                label.1 = step * (i as f64);
            }
        } else {
            for i in 1..labels.len() {
                if labels[i].1 < labels[i - 1].1 + gap_data {
                    labels[i].1 = labels[i - 1].1 + gap_data;
                }
            }
            if labels.last().unwrap().1 > y_max {
                let last_idx = labels.len() - 1;
                labels[last_idx].1 = y_max;
                for i in (0..last_idx).rev() {
                    if labels[i].1 > labels[i + 1].1 - gap_data {
                        labels[i].1 = labels[i + 1].1 - gap_data;
                    }
                }
            }
            if labels.first().unwrap().1 < 0.0 {
                labels[0].1 = 0.0;
                for i in 1..labels.len() {
                    if labels[i].1 < labels[i - 1].1 + gap_data {
                        labels[i].1 = labels[i - 1].1 + gap_data;
                    }
                }
            }
        }
    }

    for (size, label_y, color) in labels {
        let label_x = max_log2 + 0.15;
        chart
            .draw_series(std::iter::once(Text::new(
                format!("size {}", size),
                (label_x, label_y),
                ("sans-serif", 12).into_font().color(&color),
            )))
            .map_err(std::io::Error::other)?;
    }

    Ok(())
}

fn run_sizes_experiment(
    sizes: &[u64],
    max_iter: u64,
    csv_path: &str,
    svg_path: &str,
    trash_bpu: bool,
) -> std::io::Result<()> {
    let mut csv = BufWriter::new(File::create(csv_path)?);
    writeln!(csv, "size,iter,branch_misses_per_value")?;

    let mut all_series: Vec<(u64, Vec<(u64, f64)>)> = Vec::new();
    let mut counter = BranchMissCounter::new();

    for &size in sizes {
        if trash_bpu {
            bpu_trasher::trash_bpu_with_iterations(1024);
        }
        let mut buffer = vec![0u64; size as usize];
        let mut series: Vec<(u64, f64)> = Vec::with_capacity(max_iter as usize);
        for iter in 1..=max_iter {
            if trash_bpu {
                bpu_trasher::trash_bpu_with_iterations(64);
            }
            let misses = measure_branch_misses(&mut counter, || {
                cond_sum_random(size, &mut buffer);
            });
            black_box(buffer.as_ptr());
            let per_value = misses as f64 / size as f64;
            writeln!(csv, "{},{},{}", size, iter, per_value)?;
            series.push((iter, per_value));
        }
        all_series.push((size, series));
    }

    write_svg(svg_path, &all_series, max_iter)?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    let all_sizes = [
        10_000, 20_000, 30_000, 40_000, 50_000, 60_000, 70_000, 80_000, 90_000, 100_000,
    ];
    let mut sizes: Vec<u64> = all_sizes
        .iter()
        .copied()
        .filter(|&size| branch_ratio(size) >= 0.45)
        .collect();
    if sizes.is_empty() {
        return Err(std::io::Error::other(
            "no sizes meet >= 45% random branch ratio",
        ));
    }
    if sizes.len() != all_sizes.len() {
        sizes.sort_unstable();
        eprintln!("filtered sizes for >=45% random branches: {:?}", sizes);
    }
    let max_iter = 4096;

    run_sizes_experiment(
        &sizes,
        max_iter,
        "results_sizes_bpu_trasher.csv",
        "results_sizes_bpu_trasher.svg",
        true,
    )?;
    run_sizes_experiment(
        &sizes,
        max_iter,
        "results_sizes.csv",
        "results_sizes.svg",
        false,
    )?;
    Ok(())
}
