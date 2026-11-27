use qrcode::{Color, EcLevel, QrCode};

/// Renders a crisp, resolution-independent inline SVG QR code with a quiet zone.
/// Designed so the QR stays black-on-white even when the desktop UI switches to Dark Mode.
pub fn render_qr_svg(data: &str) -> Result<String, String> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M)
        .map_err(|e| format!("Gagal membuat QR Code: {e}"))?;
    let width = code.width();
    let quiet = 4usize;
    let total = width + quiet * 2;

    let mut path = String::with_capacity(width * width * 8);
    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == Color::Dark {
                let px = x + quiet;
                let py = y + quiet;
                path.push_str(&format!("M{px},{py}h1v1h-1z"));
            }
        }
    }

    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total} {total}\" shape-rendering=\"crispEdges\" role=\"img\" aria-label=\"Kode QR Sesi CBT\"><rect width=\"{total}\" height=\"{total}\" fill=\"#FFFFFF\"/><path d=\"{path}\" fill=\"#111827\"/></svg>"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_svg_qr() {
        let svg = render_qr_svg("https://docs.google.com/forms/d/e/test/viewform").unwrap();
        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("fill=\"#FFFFFF\""));
        assert!(svg.contains("fill=\"#111827\""));
        assert!(svg.ends_with("</svg>"));
    }
}
