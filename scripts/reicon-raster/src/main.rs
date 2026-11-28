fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args()
        .nth(1)
        .expect("Pass the Reicon glass asset directory");
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "svg") {
            continue;
        }
        let tree = resvg::usvg::Tree::from_data(&std::fs::read(&path)?, &Default::default())?;
        let size = tree.size().to_int_size();
        let mut pixels = resvg::tiny_skia::Pixmap::new(size.width(), size.height()).unwrap();
        resvg::render(&tree, Default::default(), &mut pixels.as_mut());
        assert!(
            pixels
                .pixels()
                .iter()
                .filter(|pixel| pixel.alpha() > 0)
                .count()
                > 100
        );
        pixels.save_png(path.with_extension("png"))?;
    }
    Ok(())
}
