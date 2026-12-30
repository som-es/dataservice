use image::GrayImage;

const MAX_RENDER_SIDE_PX: f64 = 7000.0;

pub fn render_page_gray(page: &poppler::Page, dpi: f64) -> crate::Result<GrayImage> {
    let (width_pt, height_pt) = page.size();
    let mut scale = dpi / 72.0;
    let longest_side_px = width_pt.max(height_pt) * scale;
    if longest_side_px > MAX_RENDER_SIDE_PX {
        scale *= MAX_RENDER_SIDE_PX / longest_side_px;
    }
    let width = (width_pt * scale).ceil().max(1.0) as i32;
    let height = (height_pt * scale).ceil().max(1.0) as i32;

    let surface = cairo::ImageSurface::create(cairo::Format::Rgb24, width, height)?;
    {
        let ctx = cairo::Context::new(&surface)?;
        ctx.set_source_rgb(1.0, 1.0, 1.0);
        ctx.paint()?;
        ctx.scale(scale, scale);
        page.render(&ctx);
    }
    surface.flush();

    let stride = surface.stride() as usize;
    let mut gray = GrayImage::new(width as u32, height as u32);
    surface.with_data(|data| {
        for (y, row) in data.chunks(stride).take(height as usize).enumerate() {
            for x in 0..width as usize {
                let px = u32::from_ne_bytes([
                    row[x * 4],
                    row[x * 4 + 1],
                    row[x * 4 + 2],
                    row[x * 4 + 3],
                ]);
                let r = (px >> 16) & 0xff;
                let g = (px >> 8) & 0xff;
                let b = px & 0xff;
                let luma = (r * 299 + g * 587 + b * 114) / 1000;
                gray.put_pixel(x as u32, y as u32, image::Luma([luma as u8]));
            }
        }
    })?;
    Ok(gray)
}
