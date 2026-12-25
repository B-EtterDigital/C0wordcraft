//! What of a photo goes into the PDF: its picture and its colour profile.
//!
//! A JPEG goes into a PDF as the bytes it is. With them went everything the camera and other
//! programs wrote into the file: the place, the camera's number, the photographer's name and a
//! small picture of the whole photo, which shows what a crop on the page hides.

const START: [u8; 2] = [0xFF, 0xD8];
const END: [u8; 2] = [0xFF, 0xD9];
const START_OF_SCAN: u8 = 0xDA;

/// `jpeg` with only the segments its picture needs: the JFIF header without its thumbnail, the ICC
/// profile, Adobe's colour transform, the tables and the scans. What stands after the end of the
/// picture (a phone's second picture) is left out. `None` when the segments can't be walked.
pub(crate) fn picture_only(jpeg: &[u8]) -> Option<Vec<u8>> {
    let mut out = jpeg.get(..2).filter(|start| *start == START)?.to_vec();
    let mut at = 2;
    loop {
        // Fill bytes may stand before a marker.
        while jpeg.get(at..at + 2)? == [0xFF, 0xFF] {
            at += 1;
        }
        let [0xFF, marker] = *jpeg.get(at..at + 2)? else { return None };
        if marker == END[1] {
            out.extend(END);
            return Some(out);
        }
        let length = usize::from(u16::from_be_bytes([*jpeg.get(at + 2)?, *jpeg.get(at + 3)?]));
        let segment = jpeg.get(at..at.checked_add(2)?.checked_add(length.max(2))?)?;
        let data = segment.get(4..)?;
        match marker {
            0xE0 => {
                if let Some(header) = data.strip_prefix(b"JFIF\0").and_then(|d| d.get(..7)) {
                    // Version, unit and density; then a thumbnail of 0 × 0.
                    out.extend([0xFF, 0xE0, 0, 16]);
                    out.extend(b"JFIF\0");
                    out.extend(header);
                    out.extend([0, 0]);
                }
            }
            0xE2 if data.starts_with(ICC) => out.extend(segment),
            0xEE if data.starts_with(b"Adobe") => out.extend(segment),
            0xE1..=0xEF | 0xFE => {}
            _ => out.extend(segment),
        }
        at += segment.len();
        if marker == START_OF_SCAN {
            let end = scan_end(jpeg, at);
            out.extend(jpeg.get(at..end)?);
            at = end;
            if at >= jpeg.len() {
                // Cut off: the picture shows as far as it goes, as before.
                return Some(out);
            }
        }
    }
}

const ICC: &[u8] = b"ICC_PROFILE\0";

/// `jpeg` (freshly encoded, so without a profile) with the ICC profile segments of `source`.
pub(crate) fn with_profile_of(jpeg: Vec<u8>, source: &[u8]) -> Vec<u8> {
    let mut profile = Vec::new();
    let mut at = 2;
    while let Some([0xFF, marker, high, low]) = source.get(at..at + 4) {
        if *marker == START_OF_SCAN {
            break;
        }
        let end = at + 2 + usize::from(u16::from_be_bytes([*high, *low])).max(2);
        let Some(segment) = source.get(at..end) else { break };
        if *marker == 0xE2 && segment.get(4..).is_some_and(|data| data.starts_with(ICC)) {
            profile.extend_from_slice(segment);
        }
        at = end;
    }
    match jpeg.split_at_checked(2) {
        Some((start, rest)) if !profile.is_empty() => [start, &profile, rest].concat(),
        _ => jpeg,
    }
}

/// Where the entropy-coded data from `at` ends: at the next marker that isn't a restart.
fn scan_end(jpeg: &[u8], at: usize) -> usize {
    let rest = jpeg.get(at..).unwrap_or_default();
    rest.windows(2).position(|two| matches!(two, [0xFF, marker] if !matches!(marker, 0 | 0xD0..=0xD7 | 0xFF))).map_or(jpeg.len(), |found| at + found)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn segment(marker: u8, data: &[u8]) -> Vec<u8> {
        [&[0xFF, marker][..], &((data.len() + 2) as u16).to_be_bytes(), data].concat()
    }

    /// A real JPEG with everything a phone writes around it.
    pub(crate) fn phone_photo(w: u32, h: u32) -> Vec<u8> {
        let picture = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 7) as u8, (y * 5) as u8, 90]));
        let plain = wordcraft_geom::picture::encode_jpeg(&picture, w, h, 95).unwrap();
        [
            &plain[..2],
            &segment(0xE1, b"Exif\0\0II*\0PLACE 47.37 N, NUMBER 4711"),
            &segment(0xE1, b"http://ns.adobe.com/xap/1.0/\0<x:xmpmeta>NAME Ada</x:xmpmeta>"),
            &segment(0xED, b"Photoshop 3.0\0CITY Bern"),
            &segment(0xE2, b"MPF\0SECOND"),
            &segment(0xE2, b"ICC_PROFILE\0\x01\x01profile"),
            &segment(0xFE, b"COMMENT"),
            &plain[2..],
            b"\xFF\xD8\xFF\xE1TRAILER\xFF\xD9",
        ]
        .concat()
    }

    fn holds(bytes: &[u8], what: &[u8]) -> bool {
        bytes.windows(what.len()).any(|window| window == what)
    }

    #[test]
    fn a_photo_keeps_its_picture_and_profile_and_nothing_else() {
        let photo = phone_photo(33, 17);
        let clean = picture_only(&photo).unwrap();
        for gone in ["PLACE", "NUMBER", "NAME", "CITY", "SECOND", "COMMENT", "TRAILER", "Exif", "xmpmeta"] {
            assert!(holds(&photo, gone.as_bytes()) && !holds(&clean, gone.as_bytes()), "{gone}");
        }
        assert!(holds(&clean, b"ICC_PROFILE\0\x01\x01profile"));
        let pixels = |jpeg: &[u8]| wordcraft_geom::picture::decode_for_drawing(jpeg, 1 << 20, 100).unwrap().into_rgb8();
        assert_eq!(pixels(&photo), pixels(&clean));
        assert_eq!(picture_only(&clean).as_deref(), Some(&clean[..]), "done once");
    }

    #[test]
    fn progressive_and_cut_off_photos_are_walked_to_their_end() {
        // Two scans with a table between them; the second one never ends.
        let scan = segment(0xDA, &[1, 1, 0, 0, 63, 0]);
        let head = [&START[..], &segment(0xC2, &[8, 0, 8, 0, 8, 1, 1, 0x11, 0])].concat();
        let tail = [&scan[..], &[1, 0xFF, 0, 0xFF, 0xD0, 2], &segment(0xC4, &[0; 17]), &segment(0xE1, b"LATE"), &scan, &[3, 4, 5]].concat();
        let clean = picture_only(&[&head[..], &tail].concat()).unwrap();
        assert!(!holds(&clean, b"LATE"));
        assert_eq!(clean.len(), head.len() + tail.len() - segment(0xE1, b"LATE").len());
        for broken in
            [&b""[..], b"\xFF\xD8", b"\xFF\xD8\xFF", b"\xFF\xD8\xFF\xE1\0", b"\xFF\xD8\xFF\xE1\xFF\xFFshort", b"PNG and more", b"\xFF\xD8nothing"]
        {
            assert_eq!(picture_only(broken), None, "{broken:?}");
        }
    }

    #[test]
    fn a_new_jpeg_takes_the_profile_of_its_source() {
        let photo = phone_photo(8, 8);
        let plain = picture_only(&photo).unwrap();
        let without = [&plain[..2], &plain[2 + segment(0xE2, b"ICC_PROFILE\0\x01\x01profile").len()..]].concat();
        assert!(!holds(&without, ICC) || !holds(&with_profile_of(without.clone(), b"no jpeg"), b"NAME"));
        assert!(holds(&with_profile_of(START.to_vec(), &photo), b"ICC_PROFILE\0\x01\x01profile"));
        assert_eq!(with_profile_of(plain.clone(), b"no jpeg"), plain);
    }
}
