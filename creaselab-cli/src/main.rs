#![forbid(unsafe_code)]

use creaselab_core::{Error, a4_experiment};

fn main() -> Result<(), Error> {
    let sheets = a4_experiment()?;
    println!("Landscape A4 (297 × 210 mm), 80 g/m², 70 mm rear corners");
    println!("Sheet         Projected (mm²)  Material (mm²)  Mass (g)  Centre of mass (mm)");
    for (label, sheet) in ["A Original", "B Cut", "C Folded"].into_iter().zip(sheets) {
        let centre = sheet.mass.centre();
        println!(
            "{label:<12}  {:>15.0}  {:>14.0}  {:>8.4}  ({:.4}, {:.4})",
            sheet.projected_mm2,
            sheet.material_mm2,
            sheet.mass.grams(),
            centre.x,
            centre.y
        );
    }
    Ok(())
}
