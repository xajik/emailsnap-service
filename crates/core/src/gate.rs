//! Attachment gate. Allowlist only: PDF, PNG, JPEG, WebP, TIFF. The file type is decided from the
//! bytes, never from the filename or declared MIME type. There is no antivirus engine here; the
//! defence is "only known-benign container formats, structurally validated, never executed".

use lopdf::{Document, Object};
use std::io::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Pdf,
    Png,
    Jpeg,
    Webp,
    Tiff,
}

impl Kind {
    pub fn mime(self) -> &'static str {
        match self {
            Kind::Pdf => "application/pdf",
            Kind::Png => "image/png",
            Kind::Jpeg => "image/jpeg",
            Kind::Webp => "image/webp",
            Kind::Tiff => "image/tiff",
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Kind::Pdf => "pdf",
            Kind::Png => "png",
            Kind::Jpeg => "jpg",
            Kind::Webp => "webp",
            Kind::Tiff => "tif",
        }
    }
    pub fn is_image(self) -> bool {
        self != Kind::Pdf
    }
}

#[derive(Debug, Clone)]
pub struct Limits {
    pub max_file_bytes: usize,
    pub max_pixels: u64,
    pub max_side: u32,
    pub max_pdf_pages: usize,
    pub max_pdf_objects: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_file_bytes: 5 * 1024 * 1024,
            max_pixels: 50_000_000,
            max_side: 12_000,
            max_pdf_pages: 10,
            max_pdf_objects: 200_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reject {
    Empty,
    TooLarge,
    UnsupportedType,
    TypeMismatch,
    ImageCorrupt,
    ImageTooLarge,
    PdfCorrupt,
    PdfEncrypted,
    PdfTooComplex,
    PdfTooManyPages,
    /// PDF contains active content (scripts, launch actions, embedded files, ...).
    PdfActiveContent(&'static str),
}

impl Reject {
    /// Fixed, attacker-independent text that is safe to put in a reply.
    pub fn user_message(&self) -> &'static str {
        match self {
            Reject::Empty => "the file is empty",
            Reject::TooLarge => "the file is larger than the 5 MB limit",
            Reject::UnsupportedType => {
                "this file type is not supported (use PDF, PNG, JPEG, WebP or TIFF)"
            }
            Reject::TypeMismatch => "the file content does not match its declared type",
            Reject::ImageCorrupt => "the image could not be read",
            Reject::ImageTooLarge => "the image dimensions are too large",
            Reject::PdfCorrupt => "the PDF could not be read",
            Reject::PdfEncrypted => "password-protected PDFs are not supported",
            Reject::PdfTooComplex => "the PDF is too complex",
            Reject::PdfTooManyPages => "the PDF has more than 10 pages",
            Reject::PdfActiveContent(_) => {
                "the PDF contains active content (scripts or embedded files) and was not processed"
            }
        }
    }
}

/// Decide the file type from magic bytes.
pub fn sniff(b: &[u8]) -> Option<Kind> {
    if b.starts_with(b"%PDF-") {
        Some(Kind::Pdf)
    } else if b.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some(Kind::Png)
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(Kind::Jpeg)
    } else if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some(Kind::Webp)
    } else if b.starts_with(&[b'I', b'I', 0x2A, 0x00]) || b.starts_with(&[b'M', b'M', 0x00, 0x2A]) {
        Some(Kind::Tiff)
    } else {
        None
    }
}

fn declared_matches(kind: Kind, declared: Option<&str>) -> bool {
    let Some(d) = declared else { return true };
    let d = d.trim().to_ascii_lowercase();
    if d.is_empty() || d == "application/octet-stream" || d == "binary/octet-stream" {
        return true;
    }
    match kind {
        Kind::Pdf => d == "application/pdf" || d == "application/x-pdf",
        Kind::Png => d == "image/png",
        Kind::Jpeg => d == "image/jpeg" || d == "image/jpg" || d == "image/pjpeg",
        Kind::Webp => d == "image/webp",
        Kind::Tiff => d == "image/tiff" || d == "image/tif",
    }
}

pub fn check(bytes: &[u8], declared_mime: Option<&str>, limits: &Limits) -> Result<Kind, Reject> {
    if bytes.is_empty() {
        return Err(Reject::Empty);
    }
    if bytes.len() > limits.max_file_bytes {
        return Err(Reject::TooLarge);
    }
    let kind = sniff(bytes).ok_or(Reject::UnsupportedType)?;
    if !declared_matches(kind, declared_mime) {
        return Err(Reject::TypeMismatch);
    }
    if kind.is_image() {
        check_image(bytes, limits)?;
    } else {
        check_pdf(bytes, limits)?;
    }
    Ok(kind)
}

fn check_image(bytes: &[u8], limits: &Limits) -> Result<(), Reject> {
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| Reject::ImageCorrupt)?;
    let (w, h) = reader.into_dimensions().map_err(|_| Reject::ImageCorrupt)?;
    if w == 0 || h == 0 {
        return Err(Reject::ImageCorrupt);
    }
    if w > limits.max_side || h > limits.max_side || (w as u64) * (h as u64) > limits.max_pixels {
        return Err(Reject::ImageTooLarge);
    }
    Ok(())
}

/// PDF name keys / values that indicate active or hidden content.
///
/// `/OpenAction` and `/AA` are deliberately not listed: Word, LaTeX and many scanners emit a plain
/// `/OpenAction [page /Fit]` destination. Any *dangerous* action they hold (JavaScript, Launch,
/// SubmitForm, ImportData, GoToR...) is still caught by the names below.
const DENY: &[(&str, &str)] = &[
    ("JavaScript", "javascript"),
    ("JS", "javascript"),
    ("Launch", "launch"),
    ("EmbeddedFile", "embedded-file"),
    ("EmbeddedFiles", "embedded-file"),
    ("RichMedia", "rich-media"),
    ("XFA", "xfa-forms"),
    ("SubmitForm", "submit-form"),
    ("ImportData", "import-data"),
    ("GoToR", "remote-goto"),
    ("GoToE", "embedded-goto"),
    ("Movie", "movie"),
    ("Sound", "sound"),
    ("3D", "3d"),
];

fn denied(name: &[u8]) -> Option<&'static str> {
    DENY.iter()
        .find(|(n, _)| n.as_bytes() == name)
        .map(|(_, why)| *why)
}

/// Decode `#xx` escapes in a raw PDF name so `/J#61vaScript` is seen as `/JavaScript`.
fn decode_name(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'#' && i + 2 < raw.len() {
            let h = std::str::from_utf8(&raw[i + 1..i + 3])
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok());
            if let Some(b) = h {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    out
}

/// Defence in depth: scan the raw bytes for denied names (catches uncompressed content even if
/// the structural parse misses it).
fn raw_scan(bytes: &[u8]) -> Option<&'static str> {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && !b" \t\r\n\x0c\0()<>[]{}/%".contains(&bytes[j]) {
                j += 1;
            }
            if j > start && j - start <= 64 {
                if let Some(why) = denied(&decode_name(&bytes[start..j])) {
                    return Some(why);
                }
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    None
}

fn scan_object(o: &Object, depth: usize) -> Option<&'static str> {
    if depth > 64 {
        return Some("deeply-nested");
    }
    match o {
        Object::Name(n) => denied(n),
        Object::Array(a) => a.iter().find_map(|x| scan_object(x, depth + 1)),
        Object::Dictionary(d) => d
            .iter()
            .find_map(|(k, v)| denied(k).or_else(|| scan_object(v, depth + 1))),
        Object::Stream(s) => s
            .dict
            .iter()
            .find_map(|(k, v)| denied(k).or_else(|| scan_object(v, depth + 1))),
        _ => None,
    }
}

fn check_pdf(bytes: &[u8], limits: &Limits) -> Result<(), Reject> {
    if let Some(why) = raw_scan(bytes) {
        return Err(Reject::PdfActiveContent(why));
    }
    let doc = Document::load_mem(bytes).map_err(|_| Reject::PdfCorrupt)?;
    if doc.is_encrypted() || doc.trailer.has(b"Encrypt") {
        return Err(Reject::PdfEncrypted);
    }
    if doc.get_pages().len() > limits.max_pdf_pages {
        return Err(Reject::PdfTooManyPages);
    }
    if doc.objects.len() > limits.max_pdf_objects {
        return Err(Reject::PdfTooComplex);
    }
    if doc.get_pages().is_empty() {
        return Err(Reject::PdfCorrupt);
    }
    if let Some(why) = doc
        .trailer
        .iter()
        .find_map(|(k, v)| denied(k).or_else(|| scan_object(v, 0)))
    {
        return Err(Reject::PdfActiveContent(why));
    }
    for obj in doc.objects.values() {
        if let Some(why) = scan_object(obj, 0) {
            return Err(Reject::PdfActiveContent(why));
        }
    }
    Ok(())
}

/// Extract embedded text from a digital (non-scanned) PDF, capped at `max_chars`.
pub fn pdf_text(bytes: &[u8], max_chars: usize) -> Option<String> {
    let doc = Document::load_mem(bytes).ok()?;
    let pages: Vec<u32> = doc.get_pages().keys().copied().take(20).collect();
    let text = doc.extract_text_with_limit(&pages, 20 * 1024 * 1024).ok()?;
    let text: String = text.chars().take(max_chars).collect();
    Some(text)
}

/// Pull embedded JPEG (DCTDecode) images out of a scanned PDF so they can be OCR'd. Returns at most
/// `max_images` images, each no larger than `max_each` bytes.
pub fn pdf_jpeg_images(bytes: &[u8], max_images: usize, max_each: usize) -> Vec<Vec<u8>> {
    let Ok(doc) = Document::load_mem(bytes) else {
        return vec![];
    };
    let mut out = Vec::new();
    for obj in doc.objects.values() {
        let Object::Stream(s) = obj else { continue };
        let is_image = matches!(s.dict.get(b"Subtype"), Ok(Object::Name(n)) if n == b"Image");
        let is_dct = match s.dict.get(b"Filter") {
            Ok(Object::Name(n)) => n == b"DCTDecode",
            Ok(Object::Array(a)) => {
                a.len() == 1 && matches!(&a[0], Object::Name(n) if n == b"DCTDecode")
            }
            _ => false,
        };
        if is_image
            && is_dct
            && s.content.len() <= max_each
            && sniff(&s.content) == Some(Kind::Jpeg)
        {
            out.push(s.content.clone());
            if out.len() >= max_images {
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{dictionary, Stream};

    fn make_pdf(extra_catalog: Option<(&str, Object)>, text: &str) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(
            dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" },
        );
        let resources_id =
            doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });
        let content = format!("BT /F1 12 Tf 72 720 Td ({text}) Tj ET");
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages_id, "Contents" => content_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()], "Resources" => resources_id,
        });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => vec![page_id.into()], "Count" => 1,
            }),
        );
        let mut cat = dictionary! { "Type" => "Catalog", "Pages" => pages_id };
        if let Some((k, v)) = extra_catalog {
            cat.set(k, v);
        }
        let catalog_id = doc.add_object(cat);
        doc.trailer.set("Root", catalog_id);
        let mut out = Vec::new();
        doc.save_to(&mut out).unwrap();
        out
    }

    fn tiny_png() -> Vec<u8> {
        let mut out = Vec::new();
        let img = image::RgbImage::from_pixel(4, 4, image::Rgb([200, 10, 10]));
        img.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn default_limits_are_5mb_and_10_pages() {
        let l = Limits::default();
        assert_eq!(l.max_file_bytes, 5 * 1024 * 1024);
        assert_eq!(l.max_pdf_pages, 10);
        let pdf = make_pdf(None, "hi");
        let none = Limits {
            max_pdf_pages: 0,
            ..Limits::default()
        };
        assert_eq!(check(&pdf, None, &none), Err(Reject::PdfTooManyPages));
        let over = vec![b'%'; 5 * 1024 * 1024 + 1];
        assert_eq!(
            check(&over, Some("application/pdf"), &l),
            Err(Reject::TooLarge)
        );
    }

    #[test]
    fn benign_open_action_is_allowed_but_scripted_one_is_not() {
        let dest = Object::Array(vec![Object::Integer(0), Object::Name(b"Fit".to_vec())]);
        let ok = make_pdf(Some(("OpenAction", dest)), "hello");
        assert_eq!(check(&ok, None, &Limits::default()), Ok(Kind::Pdf));
    }

    #[test]
    fn accepts_clean_pdf_and_extracts_text() {
        let pdf = make_pdf(None, "Hello Patient");
        assert_eq!(
            check(&pdf, Some("application/pdf"), &Limits::default()),
            Ok(Kind::Pdf)
        );
        assert!(pdf_text(&pdf, 1000).unwrap().contains("Hello Patient"));
    }

    #[test]
    fn rejects_active_pdf() {
        let js =
            dictionary! { "S" => "JavaScript", "JS" => Object::string_literal("app.alert(1)") };
        let pdf = make_pdf(Some(("OpenAction", Object::Dictionary(js))), "x");
        assert!(matches!(
            check(&pdf, None, &Limits::default()),
            Err(Reject::PdfActiveContent(_))
        ));
    }

    #[test]
    fn rejects_obfuscated_names() {
        let mut pdf = make_pdf(None, "x");
        let hay = b"/Catalog";
        let pos = pdf
            .windows(hay.len())
            .position(|w| w == hay)
            .expect("catalog");
        // inject an obfuscated /JavaScript key right after the catalog type
        let inject = b"/J#61vaScript 1 0 R ";
        pdf.splice(pos + hay.len()..pos + hay.len(), inject.iter().copied());
        assert!(matches!(
            check(&pdf, None, &Limits::default()),
            Err(Reject::PdfActiveContent("javascript"))
        ));
    }

    #[test]
    fn extracts_dct_images() {
        let mut jpeg = Vec::new();
        image::RgbImage::from_pixel(8, 8, image::Rgb([1, 2, 3]))
            .write_to(&mut Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
            .unwrap();
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let img = doc.add_object(Stream::new(
            dictionary! { "Type" => "XObject", "Subtype" => "Image", "Filter" => "DCTDecode", "Width" => 8, "Height" => 8, "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8 },
            jpeg.clone(),
        ));
        let content = doc.add_object(Stream::new(
            dictionary! {},
            b"q 100 0 0 100 0 0 cm /Im0 Do Q".to_vec(),
        ));
        let res = doc.add_object(dictionary! { "XObject" => dictionary! { "Im0" => img } });
        let page = doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages_id, "Contents" => content, "Resources" => res,
            "MediaBox" => vec![0.into(), 0.into(), 100.into(), 100.into()] });
        doc.objects.insert(
            pages_id,
            Object::Dictionary(
                dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 },
            ),
        );
        let cat = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", cat);
        let mut out = Vec::new();
        doc.save_to(&mut out).unwrap();
        assert_eq!(check(&out, None, &Limits::default()), Ok(Kind::Pdf));
        let imgs = pdf_jpeg_images(&out, 5, 1_000_000);
        assert_eq!(imgs, vec![jpeg]);
        assert!(pdf_jpeg_images(&out, 5, 10).is_empty());
    }

    #[test]
    fn rejects_garbage_and_types() {
        assert_eq!(check(b"", None, &Limits::default()), Err(Reject::Empty));
        assert_eq!(
            check(b"MZ\x90\x00 exe", None, &Limits::default()),
            Err(Reject::UnsupportedType)
        );
        assert_eq!(
            check(b"PK\x03\x04zip", None, &Limits::default()),
            Err(Reject::UnsupportedType)
        );
        assert_eq!(
            check(b"<svg onload=alert(1)>", None, &Limits::default()),
            Err(Reject::UnsupportedType)
        );
        assert_eq!(
            check(b"%PDF-1.4 not really", None, &Limits::default()),
            Err(Reject::PdfCorrupt)
        );
    }

    #[test]
    fn images() {
        let png = tiny_png();
        assert_eq!(
            check(&png, Some("image/png"), &Limits::default()),
            Ok(Kind::Png)
        );
        assert_eq!(
            check(&png, Some("application/pdf"), &Limits::default()),
            Err(Reject::TypeMismatch)
        );
        let small = Limits {
            max_pixels: 10,
            ..Limits::default()
        };
        assert_eq!(check(&png, None, &small), Err(Reject::ImageTooLarge));
        let mut trunc = png.clone();
        trunc.truncate(20);
        assert_eq!(
            check(&trunc, None, &Limits::default()),
            Err(Reject::ImageCorrupt)
        );
        let big = Limits {
            max_file_bytes: 10,
            ..Limits::default()
        };
        assert_eq!(check(&png, None, &big), Err(Reject::TooLarge));
    }
}
