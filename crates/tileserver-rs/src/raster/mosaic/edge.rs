//! Sub-pixel edge repair for mosaicked (multi-asset) rasters.
//!
//! # Why this module exists
//!
//! STAC supercell products (e.g. Impact Observatory LULC) carry one COG per
//! UTM/MGRS cell. Each cell's valid data ends on its own grid edge — a
//! meridian that is *slanted* relative to the Web-Mercator tile lattice and
//! reverses slant at a zone boundary. When two neighbouring cells are warped
//! into the same 256×256 tile, each marks the fractional-pixel coverage at
//! its footprint edge as nodata. Their two edges land on nearly the same
//! output column with opposite sub-pixel phase, so the union leaves a
//! 1–2 px transparent slot that neither asset fills.
//!
//! Measured (2026-11-27, z7/z9/z11 at 49.5°N across the 12°E UTM 32/33
//! boundary): the slot's *ground* width shrinks 16× with zoom (≈2380 m at z7
//! → ≈150 m at z11) while its *pixel* width stays flat at ~3 px. That pins
//! the defect to the rendering/pixel domain, not to genuinely missing ground
//! — a data gap would hold constant in metres and grow in pixels.
//!
//! Compositing itself is innocent: an isolation test showed the composite is
//! the exact pixel union of the single-asset renders (0 px discrepancy).
//!
//! # Two passes, both on the composite
//!
//! 1. [`dilate_uncovered_into`] — run *once* on the finalised composite.
//!    Restores one pixel of an uncovered edge from an opaque 4-neighbour, so
//!    the slivers the neighbours really cover are contributed and the slot is
//!    closed at its source. This is the real fix.
//! 2. [`close_holes_1px`] — then a 1-px morphological close, catching a
//!    residual where the slot is slightly more than two pixels wide. It
//!    cannot smear anything wider than one pixel.
//!
//! Both copy an existing neighbour's value verbatim, so a categorical class id
//! is never blended into a non-existent id (unlike bilinear, which would invent
//! intermediate values between two classes).
//!
//! # Why on the composite, and not per asset
//!
//! The repair must never write where any asset has real data. Under
//! `pixel_selection = "first"` a copied edge pixel would otherwise beat a
//! neighbour's real pixel in an overlap zone, which the maintainer identified
//! on review.
//!
//! The first fix answered that by dilating each decoded asset against the
//! union opacity of *every* asset, which required decoding and retaining all
//! layers before compositing. That made memory grow with the asset count
//! (~34 MiB → ~100 MiB at 64 assets) and cost ~50% more time, because `first`
//! could no longer stop early.
//!
//! The composite's own opacity mask **is** the union mask: a pixel is opaque
//! exactly when some asset painted it. So running the repair after compositing
//! gives the same guarantee for free — every masked pixel is uncovered ground
//! by definition — while the mosaic can still stream one layer at a time.
//!
//! Case 2 is **not** fixed, and cannot be fixed from the mask alone. A 1-px
//! inter-asset seam slot and a 1-px interior nodata streak present the same
//! three booleans; the difference is provenance — GDAL warp footprint mask
//! versus value-based nodata — and a decoded [`RasterImage`] no longer carries
//! it. For a full-coverage supercell product (the IO LULC demo: even ocean is
//! class 1, i.e. real data) this is near-hypothetical. For a source with
//! genuine interior voids the 1-px erosion stands; such a source should rely
//! on [`close_holes_1px`] alone, which cannot grow anything.

use crate::raster::RasterImage;

/// Snapshot which pixels were opaque on entry.
///
/// Both repair passes consult this snapshot instead of the live mask, so a
/// pixel filled by the pass cannot act as a neighbour and cascade the fill
/// further inward than one pixel.
#[cfg_attr(not(feature = "stac"), allow(dead_code))]
fn snapshot_opaque(mask: ndarray::ArrayView2<'_, bool>) -> Vec<bool> {
    mask.iter().map(|m| !m).collect()
}

/// Fill pixels that are still uncovered in a FINALISED composite.
///
/// For every masked pixel, if any of its four orthogonal neighbours is opaque,
/// copy that neighbour's band values in and clear the mask. Neighbour lookup
/// uses a snapshot of the *original* mask, so the fill is exactly one pixel
/// deep and cannot cascade inward.
///
/// # Why this runs on the composite, not on each asset
///
/// The composite's own opacity mask **is** the union mask: after the mosaic
/// method has run, a pixel is opaque exactly when some asset painted it. So
/// "fill only ground no asset covers" is automatic here — the masked pixels
/// are precisely the uncovered ones. That makes a separate pre-computed union
/// redundant, and lets the mosaic stream one layer at a time (constant memory,
/// early exit under `first`) instead of decoding and retaining every layer
/// first.
///
/// The guarantee the maintainer asked for therefore still holds by
/// construction: this pass only ever writes to pixels no asset covered, so a
/// copied value can never replace another neighbour's real data.
///
/// Returns the number of pixels repaired (useful for tests and tracing).
///
/// # Scope
///
/// Applied to the STAC mosaic path only, never to a single-COG source: a lone
/// COG that ends at a real coastline has no neighbour to meet, so extending it
/// would only add a halo with no seam to close.
#[cfg_attr(not(feature = "stac"), allow(dead_code))]
pub(crate) fn dilate_uncovered_into(img: &mut RasterImage) -> usize {
    let (bands, height, width) = img.data().dim();
    let (mut data, mut mask) = img.views_mut();

    // Snapshot opacity so the fill cannot cascade more than one pixel.
    let was_opaque = snapshot_opaque(mask.view());

    let mut repaired = 0usize;
    for y in 0..height {
        for x in 0..width {
            if was_opaque[y * width + x] {
                continue;
            }
            // Prefer a vertical source, then horizontal: seam slivers run
            // along either axis and either neighbour is equally valid.
            let src = if y > 0 && was_opaque[(y - 1) * width + x] {
                Some((y - 1, x))
            } else if y + 1 < height && was_opaque[(y + 1) * width + x] {
                Some((y + 1, x))
            } else if x > 0 && was_opaque[y * width + x - 1] {
                Some((y, x - 1))
            } else if x + 1 < width && was_opaque[y * width + x + 1] {
                Some((y, x + 1))
            } else {
                None
            };
            let Some((sy, sx)) = src else { continue };
            for b in 0..bands {
                data[[b, y, x]] = data[[b, sy, sx]];
            }
            mask[[y, x]] = false;
            repaired += 1;
        }
    }
    repaired
}

/// Close one-pixel holes in the finalised composite.
///
/// A masked pixel is filled only when it has opaque pixels on **both** sides
/// along the same axis (left+right, or up+down). This is a morphological
/// close with a 1-px structuring element, so it can never bridge a gap wider
/// than one pixel and therefore cannot smooth away real voids, cloud gaps or
/// coastlines.
///
/// The filled value is copied from the left (or top) opaque neighbour — an
/// existing class id, never an interpolated one.
///
/// Returns the number of pixels filled.
#[cfg_attr(not(feature = "stac"), allow(dead_code))]
pub(crate) fn close_holes_1px(img: &mut RasterImage) -> usize {
    let (bands, height, width) = img.data().dim();
    let (mut data, mut mask) = img.views_mut();

    let was_opaque = snapshot_opaque(mask.view());

    let mut filled = 0usize;
    for y in 0..height {
        for x in 0..width {
            if was_opaque[y * width + x] {
                continue;
            }
            let left = x > 0 && was_opaque[y * width + x - 1];
            let right = x + 1 < width && was_opaque[y * width + x + 1];
            let up = y > 0 && was_opaque[(y - 1) * width + x];
            let down = y + 1 < height && was_opaque[(y + 1) * width + x];

            let src = if left && right {
                Some((y, x - 1))
            } else if up && down {
                Some((y - 1, x))
            } else {
                None
            };
            let Some((sy, sx)) = src else { continue };
            for b in 0..bands {
                data[[b, y, x]] = data[[b, sy, sx]];
            }
            mask[[y, x]] = false;
            filled += 1;
        }
    }
    filled
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::{Array2, Array3};

    /// Build an image from a per-pixel "is opaque" map; opaque pixels carry a
    /// deterministic class value equal to their linear index so copied values
    /// are easy to assert.
    fn from_opacity(rows: &[&str]) -> RasterImage {
        let h = rows.len();
        let w = rows[0].len();
        let mut data = Array3::<f32>::zeros((1, h, w));
        let mut mask = Array2::<bool>::from_elem((h, w), false);
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '.' {
                    mask[[y, x]] = true;
                } else {
                    data[[0, y, x]] = (y * w + x) as f32;
                }
            }
        }
        RasterImage::new(data, mask, None)
    }

    fn mask_row(img: &RasterImage, y: usize) -> String {
        (0..img.width())
            .map(|x| if img.mask()[[y, x]] { '.' } else { '#' })
            .collect()
    }

    #[test]
    fn fill_grows_one_pixel_into_masked_side() {
        // Two opaque columns then a masked run: growth extends by exactly 1.
        let mut img = from_opacity(&["##......"]);
        let n = dilate_uncovered_into(&mut img);
        assert_eq!(n, 1, "only the pixel adjacent to opaque is filled");
        assert_eq!(mask_row(&img, 0), "###.....");
        // The copied value comes from the inward neighbour (index 1).
        assert!((img.data()[[0, 0, 2]] - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn fill_does_not_cascade() {
        // A lone opaque pixel must grow by 1 in each direction, not flood.
        let mut img = from_opacity(&["...", ".#.", "..."]);
        let n = dilate_uncovered_into(&mut img);
        assert_eq!(n, 4, "four orthogonal neighbours, one pixel deep");
        assert_eq!(mask_row(&img, 0), ".#.");
        assert_eq!(mask_row(&img, 1), "###");
        assert_eq!(mask_row(&img, 2), ".#.");
    }

    #[test]
    fn fill_leaves_fully_opaque_untouched() {
        let mut img = from_opacity(&["###", "###"]);
        assert_eq!(dilate_uncovered_into(&mut img), 0);
        assert_eq!(mask_row(&img, 0), "###");
    }

    #[test]
    fn fill_leaves_fully_masked_untouched() {
        let mut img = from_opacity(&["...", "..."]);
        assert_eq!(
            dilate_uncovered_into(&mut img),
            0,
            "no opaque seed to grow from"
        );
    }

    /// The composite-opacity guard, as it now actually works.
    ///
    /// The overlap-zone case from review: asset A has a masked edge at column
    /// 3, and asset B has REAL data there. Under `first`, A is composited
    /// first and B's real pixel lands on top of A's mask — so the *composite*
    /// is opaque at column 3, and the repair pass must leave it alone. That is
    /// why the guard needs no precomputed union: covered ground is simply no
    /// longer masked by the time this runs.
    #[test]
    fn fill_only_touches_pixels_still_uncovered_in_the_composite() {
        // What `first` leaves behind after A then B: A's ground on 0..3, B's
        // on 3..8. Column 3 is covered by B, so it is NOT masked.
        let mut composite = from_opacity(&["#########"]);
        // Sanity: everything is covered, nothing to repair.
        assert_eq!(dilate_uncovered_into(&mut composite), 0);

        // Now the seam shape: nobody covers the middle two columns. Both are
        // adjacent to opaque ground, so both are filled.
        let mut gapped = from_opacity(&["###..###"]);
        let n = dilate_uncovered_into(&mut gapped);
        assert_eq!(n, 2, "one pixel of growth from each side");
        assert_eq!(mask_row(&gapped, 0), "########");
    }

    #[test]
    fn fill_still_fills_where_no_asset_covers() {
        // The inverse: a masked edge nothing else covers. The seam repair must
        // still happen, or the fix would have removed it.
        let mut a = from_opacity(&["####...."]);
        let n = dilate_uncovered_into(&mut a);
        assert_eq!(n, 1);
        assert_eq!(mask_row(&a, 0), "#####...");
    }

    #[test]
    fn close_fills_one_pixel_vertical_slot() {
        // A single masked column between two opaque ones is a 1-px hole.
        let mut img = from_opacity(&["#.#", "#.#", "#.#"]);
        let n = close_holes_1px(&mut img);
        assert_eq!(n, 3);
        assert_eq!(mask_row(&img, 0), "###");
        // Value copied from the left neighbour (index 0), not invented.
        assert!((img.data()[[0, 0, 1]] - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn close_ignores_gap_wider_than_one_pixel() {
        // A two-column void must NOT be closed: it may be a real gap.
        let mut img = from_opacity(&["#..#", "#..#"]);
        assert_eq!(close_holes_1px(&mut img), 0);
        assert_eq!(mask_row(&img, 0), "#..#");
    }

    #[test]
    fn close_fills_single_row_hole() {
        let mut img = from_opacity(&["###", "...", "###"]);
        let n = close_holes_1px(&mut img);
        assert_eq!(n, 3);
        assert_eq!(mask_row(&img, 1), "###");
    }

    #[test]
    fn close_leaves_edges_alone() {
        // A masked pixel touching the tile border has no neighbour on that
        // side, so it must not be filled.
        let mut img = from_opacity(&[".#", ".#"]);
        assert_eq!(close_holes_1px(&mut img), 0);
    }

    /// Composite `top` over `base` the way `PixelSelectionMethod::First` does:
    /// only pixels that are still masked in `base` take `top`'s value.
    fn composite_first(base: &mut RasterImage, top: RasterImage) {
        let (top_data, top_mask) = top.into_parts();
        let (mut data, mut mask) = base.views_mut();
        let (_, h, w) = data.dim();
        for y in 0..h {
            for x in 0..w {
                if mask[[y, x]] && !top_mask[[y, x]] {
                    for b in 0..data.dim().0 {
                        data[[b, y, x]] = top_data[[b, y, x]];
                    }
                    mask[[y, x]] = false;
                }
            }
        }
    }

    #[test]
    fn fills_and_closes_the_measured_seam_shape() {
        // The real defect: two assets each ending mid-column with opposite
        // sub-pixel phase, leaving a slot that NEITHER covers.
        //
        // This exercises the current order — composite first, then one repair
        // pass on the composite — which is why column 4 simply shows up masked
        // in the composite instead of needing a precomputed union.
        // A 3 px slot: the measured defect ranges 1-3 px, and this is the width
        // that needs BOTH passes, which is why it is worth pinning.
        let left = from_opacity(&["###.....", "###....."]);
        let right = from_opacity(&["......##", "......##"]);

        let mut composite = left;
        composite_first(&mut composite, right);
        assert_eq!(
            mask_row(&composite, 0),
            "###...##",
            "the union leaves a 3 px slot neither asset covers"
        );

        // Pass 1 grows one pixel from each side. The middle column is not
        // adjacent to anything opaque, so it survives.
        let filled = dilate_uncovered_into(&mut composite);
        assert_eq!(filled, 4, "one pixel per row from each side");
        assert_eq!(mask_row(&composite, 0), "####.###");

        // Pass 2 seals the remaining 1 px hole. This is the order that makes it
        // work: run the close first and it sees a 3 px gutter with no 1 px hole
        // to find, so nothing would be filled.
        assert_eq!(close_holes_1px(&mut composite), 2);
        assert_eq!(mask_row(&composite, 0), "########");
    }
}
