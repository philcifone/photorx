//! Looks side by side: each raw developed as shot by the first look
//! (`LOOK_1`), by `LOOK_3` ("half") and by the stronger candidate it was set
//! halfway to, as 16-bit PPMs. A next default look can be compared here.
//!
//! cargo run --release -p rx-raw --example looks -- OUT_FOLDER LONG_SIDE RAW...

use std::io::Write;

use rx_raw::{Develop, LOOK_1, Look, Picture, Sensor, Shape};

/// Name, contrast, depth of black, how far shadows hold their color, and
/// whether a little Detail EQ runs after.
const CANDIDATES: &[(&str, f64, f64, f32, bool)] = &[
    ("now", 0.35, 0.0, 0.0, false),
    ("half", 0.425, 0.0125, 1.0, false),
    ("b", 0.50, 0.025, 1.0, false),
];

/// About a third of what matching a strong darktable edit took.
const DETAIL: &str = "0:130/64:134/128:135/192:137/255:137";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let out = args.next().ok_or("an output folder")?;
    let long: usize = args.next().ok_or("a long side")?.parse()?;
    for raw in args {
        let sensor = Sensor::decode(&std::fs::read(&raw)?)?;
        let stem = std::path::Path::new(&raw)
            .file_stem()
            .ok_or("a file name")?
            .to_string_lossy()
            .into_owned();
        for &(name, contrast, depth, hold, detail) in CANDIDATES {
            let look = Look {
                shape: Shape {
                    contrast,
                    depth,
                    ..LOOK_1.shape
                },
                hold,
                ..LOOK_1
            };
            let mut p = sensor.render_look(&Develop::DEFAULT, Some(long), look);
            if detail {
                let given = [("detail".to_string(), DETAIL.to_string())].into();
                rx_develop::prepare("detaileq", &given)?.apply(
                    &mut p.samples,
                    p.width,
                    p.height,
                    p.width.max(p.height) as f64 / sensor.width().max(sensor.height()) as f64,
                );
            }
            write(&p, &format!("{out}/{stem}_{name}.ppm"))?;
        }
    }
    Ok(())
}

/// A 16-bit binary PPM.
fn write(p: &Picture, path: &str) -> std::io::Result<()> {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    write!(f, "P6\n{} {}\n65535\n", p.width, p.height)?;
    for v in &p.samples {
        f.write_all(&v.to_be_bytes())?;
    }
    f.flush()
}
