use markdown::{message, to_mdast_with_undefined_references, ParseOptions};
use pretty_assertions::assert_eq;

/// Each undefined reference's label, and the columns its text starts and ends at.
fn undefined(
    value: &str,
    options: &ParseOptions,
) -> Result<Vec<(String, usize, usize)>, message::Message> {
    let (_, references) = to_mdast_with_undefined_references(value, options)?;
    Ok(references
        .into_iter()
        .map(|reference| {
            (
                reference.label,
                reference.position.start.column,
                reference.position.end.column,
            )
        })
        .collect())
}

#[test]
fn compmd_undefined_references() -> Result<(), message::Message> {
    let gfm = ParseOptions::gfm();

    assert_eq!(
        undefined("[the tides][tides] [tables][] [knots] ![a map][Map]", &gfm)?,
        vec![
            ("tides".into(), 13, 18),
            ("tables".into(), 21, 27),
            ("knots".into(), 32, 37),
            ("Map".into(), 48, 51),
        ],
        "should list full, collapsed, shortcut and image references, each once, by their label as written"
    );

    assert_eq!(
        undefined(
            "[the tides][tides] [tables][] [knots]\n\n[tides]: a\n[tables]: b\n[knots]: c",
            &gfm
        )?,
        vec![],
        "should list none whose label is defined, after it too"
    );

    let outside = ParseOptions {
        definitions: vec!["tides".into()],
        ..ParseOptions::gfm()
    };
    assert_eq!(
        undefined("[the tides][tides]", &outside)?,
        vec![],
        "should see a label defined outside as defined"
    );

    assert_eq!(
        undefined("[a](b) [^note] a\\[b\\] `[c]`", &gfm)?,
        vec![],
        "should list no resource, footnote call, escaped brackets or code"
    );

    assert_eq!(
        undefined("[the tides][tides]\n\n[the tides]: a", &gfm)?,
        vec![("tides".into(), 13, 18)],
        "should check a full reference's own label, not its text"
    );

    assert_eq!(
        undefined("> - [knots]", &gfm)?,
        vec![("knots".into(), 6, 11)],
        "should list them in containers"
    );

    assert_eq!(
        undefined("[[knots]] [a\\[b][]", &gfm)?,
        vec![("knots".into(), 3, 8), ("a\\[b".into(), 12, 16)],
        "should list no label with an unescaped bracket, which nothing can define"
    );

    Ok(())
}
