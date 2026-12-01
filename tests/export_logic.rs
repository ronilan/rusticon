use rusticon::features::export::build_svg;

#[test]
fn build_svg_emits_rects_and_crumbicon_metadata() {
    let data = vec![Some(1), None];
    let palette = vec![None; 8];

    let svg = build_svg(&data, &palette, 1, 2, 32);

    assert!(svg.contains("<svg"));
    assert!(svg.contains("width=\"64\""));
    assert!(svg.contains("height=\"32\""));
    // The transparent cell is rendered with fill="none".
    assert!(svg.contains("fill=\"none\""));
    assert!(svg.contains("crumbicon-data:1:void"));
    assert!(svg.contains("crumbicon-palette:"));
    assert!(svg.contains("</svg>"));
}

#[test]
fn build_svg_round_trips_the_palette() {
    let mut palette = vec![None; 8];
    palette[0] = Some(9);
    palette[1] = Some(200);

    let svg = build_svg(&[Some(0)], &palette, 1, 1, 16);

    assert!(svg.contains("crumbicon-palette:9:200:void:void:void:void:void:void"));
}