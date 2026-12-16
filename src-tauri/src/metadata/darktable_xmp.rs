//! Raw-o-mat: reads what darktable keeps in its own XMP fields.
//!
//! darktable does not write `xmp:Label`. Its colour labels are a list of numbers:
//!
//! ```xml
//! <darktable:colorlabels>
//!  <rdf:Seq>
//!   <rdf:li>0</rdf:li>
//!  </rdf:Seq>
//! </darktable:colorlabels>
//! ```
//!
//! 0 = red, 1 = yellow, 2 = green, 3 = blue, 4 = purple.

const COLORS: [&str; 5] = ["red", "yellow", "green", "blue", "purple"];

/// The colour label of a darktable XMP as Raw-o-mat names it. darktable allows several
/// labels per image, Raw-o-mat one: the first in darktable's order (red first) counts.
pub fn color_label(content: &str) -> Option<&'static str> {
    let start = content.find("<darktable:colorlabels>")?;
    let rest = &content[start..];
    let block = &rest[..rest.find("</darktable:colorlabels>")?];
    block
        .split("<rdf:li>")
        .skip(1)
        .filter_map(|part| part.split('<').next()?.trim().parse::<usize>().ok())
        .filter(|n| *n < COLORS.len())
        .min()
        .map(|n| COLORS[n])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xmp(labels: &str) -> String {
        format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF><rdf:Description xmp:Rating="3"
   darktable:xmp_version="5"><darktable:colorlabels><rdf:Seq>{labels}</rdf:Seq>
   </darktable:colorlabels></rdf:Description></rdf:RDF></x:xmpmeta>"#
        )
    }

    #[test]
    fn every_darktable_colour_has_its_name() {
        for (n, name) in COLORS.iter().enumerate() {
            let content = xmp(&format!("\n <rdf:li>{n}</rdf:li>\n"));
            assert_eq!(color_label(&content), Some(*name));
        }
    }

    #[test]
    fn the_first_of_several_labels_counts() {
        let content = xmp("<rdf:li>3</rdf:li><rdf:li>1</rdf:li>");
        assert_eq!(color_label(&content), Some("yellow"));
    }

    #[test]
    fn no_label_gives_nothing() {
        assert_eq!(color_label(&xmp("")), None);
        assert_eq!(color_label("<rdf:Description xmp:Rating=\"3\"/>"), None);
        assert_eq!(color_label(&xmp("<rdf:li>9</rdf:li>")), None);
    }
}
