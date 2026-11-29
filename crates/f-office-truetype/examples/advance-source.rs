//! Prints font-unit and hinted phantom-point advances for numeric glyph arguments.

use f_office_truetype::{Font, Hinter};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [file, index, ppem, glyphs @ ..] = args.as_slice() else {
        return Err("usage: advance-source FONT INDEX PPEM GLYPH...".into());
    };
    let bytes: std::sync::Arc<[u8]> = std::fs::read(file)?.into();
    let index = index.parse()?;
    let font = Font::parse_index(&bytes, index)?;
    let mut hinter = Hinter::new(std::sync::Arc::clone(&bytes), index, ppem.parse()?)?;
    println!("glyph\tfont_units\tunits_per_em\tphantom_64\tbilevel_pixels");
    for glyph in glyphs {
        let glyph: u16 = glyph.parse()?;
        println!(
            "{glyph}\t{}\t{}\t{}\t{}",
            font.advance(glyph).ok_or("no glyph")?,
            font.units_per_em(),
            hinter.advance_64(glyph)?,
            hinter.advance(glyph)?
        );
    }
    Ok(())
}
