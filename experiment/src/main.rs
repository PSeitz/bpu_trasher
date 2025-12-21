use perf_event::events::Hardware;
use perf_event::{Builder, Counter};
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
        ones += (randomval & 1) as u64;
        remaining -= 1;
    }
    ones as f64 / howmany as f64
}

fn write_svg(
    path: &str,
    sizes_data: &[(u64, Vec<(u64, f64)>)],
    max_iter: u64,
) -> std::io::Result<()> {
    let width = 1000.0;
    let height = 700.0;
    let margin_left = 80.0;
    let margin_right = 160.0;
    let margin_top = 60.0;
    let margin_bottom = 80.0;
    let plot_width = width - margin_left - margin_right;
    let plot_height = height - margin_top - margin_bottom;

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
    let y_min = 0.0;

    let log_min = (1.0f64).log10();
    let log_max = (max_iter as f64).log10();

    let map_x = |iter: u64| -> f64 {
        let lx = (iter as f64).log10();
        margin_left + (lx - log_min) / (log_max - log_min) * plot_width
    };
    let map_y =
        |value: f64| -> f64 { margin_top + (y_max - value) / (y_max - y_min) * plot_height };

    let mut out = BufWriter::new(File::create(path)?);
    writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">",
        width, height
    )?;
    writeln!(out, "<rect width=\"100%\" height=\"100%\" fill=\"white\"/>")?;

    // Axes
    let x0 = margin_left;
    let y0 = margin_top + plot_height;
    writeln!(
        out,
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#333\" stroke-width=\"1\"/>",
        x0,
        y0,
        margin_left + plot_width,
        y0
    )?;
    writeln!(
        out,
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#333\" stroke-width=\"1\"/>",
        x0, y0, x0, margin_top
    )?;

    // X ticks (powers of two).
    let x_ticks = [1u64, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024];
    for &tick in &x_ticks {
        let x = map_x(tick);
        writeln!(
            out,
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#333\"/>",
            x,
            y0,
            x,
            y0 + 6.0
        )?;
        writeln!(
            out,
            "<text x=\"{}\" y=\"{}\" font-size=\"12\" text-anchor=\"middle\" fill=\"#333\">{}</text>",
            x,
            y0 + 22.0,
            tick
        )?;
    }

    // Y ticks.
    let y_ticks = 5;
    for i in 0..=y_ticks {
        let v = y_min + (y_max - y_min) * (i as f64) / (y_ticks as f64);
        let y = map_y(v);
        writeln!(
            out,
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#ddd\"/>",
            x0,
            y,
            margin_left + plot_width,
            y
        )?;
        writeln!(
            out,
            "<text x=\"{}\" y=\"{}\" font-size=\"12\" text-anchor=\"end\" fill=\"#333\">{:.3}</text>",
            x0 - 8.0,
            y + 4.0,
            v
        )?;
    }

    // Axis labels.
    writeln!(
        out,
        "<text x=\"{}\" y=\"{}\" font-size=\"14\" text-anchor=\"middle\" fill=\"#333\">Iterations (log10 scale)</text>",
        margin_left + plot_width / 2.0,
        height - 20.0
    )?;
    writeln!(
        out,
        "<text x=\"{}\" y=\"{}\" font-size=\"14\" text-anchor=\"middle\" fill=\"#333\" transform=\"rotate(-90 {} {})\">branch_misses_per_value</text>",
        20.0,
        margin_top + plot_height / 2.0,
        20.0,
        margin_top + plot_height / 2.0
    )?;

    let colors = [
        "#1b9e77", "#d95f02", "#7570b3", "#e7298a", "#66a61e", "#e6ab02", "#a6761d", "#666666",
        "#1f78b4", "#b2df8a", "#fb9a99",
    ];

    // Lines + right-side labels.
    let label_gap = 14.0;
    let label_min_y = margin_top + 4.0;
    let label_max_y = margin_top + plot_height - 4.0;
    let label_line_x = margin_left + plot_width + 6.0;
    let label_text_x = label_line_x + 6.0;
    let mut labels: Vec<(usize, u64, f64, f64, f64)> = Vec::new();
    for (idx, (size, series)) in sizes_data.iter().enumerate() {
        let color = colors[idx % colors.len()];
        let mut path = String::new();
        for (j, &(iter, value)) in series.iter().enumerate() {
            let x = map_x(iter);
            let y = map_y(value);
            if j == 0 {
                path.push_str(&format!("M{:.2},{:.2}", x, y));
            } else {
                path.push_str(&format!(" L{:.2},{:.2}", x, y));
            }
        }
        writeln!(
            out,
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"/>",
            path, color
        )?;
        if let Some(&(last_iter, last_value)) = series.last() {
            let x_end = map_x(last_iter);
            let y_end = map_y(last_value);
            labels.push((idx, *size, x_end, y_end, y_end));
        }
    }

    labels.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal));
    if !labels.is_empty() {
        for i in 1..labels.len() {
            if labels[i].4 < labels[i - 1].4 + label_gap {
                labels[i].4 = labels[i - 1].4 + label_gap;
            }
        }
        if let Some(last) = labels.last_mut() {
            if last.4 > label_max_y {
                last.4 = label_max_y;
                for i in (0..labels.len() - 1).rev() {
                    if labels[i].4 > labels[i + 1].4 - label_gap {
                        labels[i].4 = labels[i + 1].4 - label_gap;
                    }
                }
            }
        }
        if let Some(first) = labels.first_mut() {
            if first.4 < label_min_y {
                first.4 = label_min_y;
                for i in 1..labels.len() {
                    if labels[i].4 < labels[i - 1].4 + label_gap {
                        labels[i].4 = labels[i - 1].4 + label_gap;
                    }
                }
            }
        }
    }

    for (idx, size, x_end, y_end, y_label) in labels {
        let color = colors[idx % colors.len()];
        let _ = (x_end, y_end);
        writeln!(
            out,
            "<circle cx=\"{}\" cy=\"{}\" r=\"2.5\" fill=\"{}\"/>",
            label_line_x, y_label, color
        )?;
        writeln!(
            out,
            "<text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"{}\">size {}</text>",
            label_text_x,
            y_label + 4.0,
            color,
            size
        )?;
    }

    writeln!(out, "</svg>")?;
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
