use creaselab_core::{Error, glider::Design};

fn main() -> Result<(), Error> {
    println!("Landscape A4, 80 g/m². Centre from leading root (right, aft).");
    for sweep_mm in [0.0, 95.0] {
        let design = Design {
            sweep_mm,
            ..Design::default()
        };
        let glider = design.build()?;
        let centre = glider.mass.centre();
        println!(
            "Span {} mm, root {} mm, tip {} mm, sweep {} mm",
            design.span_mm, design.root_chord_mm, design.tip_chord_mm, design.sweep_mm
        );
        println!(
            "  Wing {:.0} mm², material {:.0} mm², mass {:.5} g, centre ({:.4}, {:.4}) mm",
            glider.projected_mm2,
            glider.material_mm2,
            glider.mass.grams(),
            centre.x,
            centre.y
        );
        println!(
            "  Retained {:.2}%, waste {:.0} mm² ({:.5} g)",
            glider.utilisation * 100.0,
            glider.waste_mm2,
            glider.waste_grams
        );
    }
    Ok(())
}
