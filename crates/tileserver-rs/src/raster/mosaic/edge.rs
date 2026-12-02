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
//! the exact pixel union of the single-asset renders (0 px discrepancy), so
//! the repair belongs at the per-asset edge and as a post-composite net.
//!
//! # Two guards, in order
//!
//! 1. [`dilate_masked_edges`] — run on *each* decoded asset before it is fed
//!    to the mosaic method. Restores one pixel of the fractional edge from an
//!    opaque inward neighbour, so each neighbour contributes the sliver it
//!    actually covers. This is the real fix.
//! 2. [`close_holes_1px`] — run *once* on the finalised composite. Fills a
//!    masked pixel that has opaque pixels on *both* sides of an axis (a 1-px
//!    morphological close). This catches any residual where the slot straddles
//!    slightly more than one column, and by construction cannot smear
//!    anything wider than one pixel.
//!
//! Both copy an existing neighbour's value verbatim, so a categorical class id
//! is never blended into a non-existent id (unlike bilinear, which would invent
//! intermediate values between two classes).
//!
//! # Dilation is composite-aware — which fixes exactly ONE of the two cases
//!
//! Dilating every masked edge unconditionally changes real data in two ways,
//! and the maintainer identified both on review:
//!
//! 1. **Overlap zones.** Under `pixel_selection = "first"`, asset A's copied
//!    edge pixel could win over asset B's *real* pixel at the same place.
//! 2. **Real nodata inside one asset.** Cloud holes, coastlines and real data
//!    edges shrink by one pixel.
//!
//! [`dilate_masked_edges`] now takes the union opacity of every asset in the
//! mosaic and fills a pixel only where *no* asset has real data. Case 1 is
//! therefore impossible by construction: a pixel covered by any layer is never
//! invented into, so a copied value can never replace real data.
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

/// OR every layer's validity mask into one "some asset has real data here".
///
/// This is the composite-aware input to [`dilate_masked_edges`]: a pixel that
/// any layer covers is off-limits to per-asset edge growth. Layers whose mask
/// does not match `(height, width)` contribute nothing, so a shape mismatch
/// degrades to "uncovered" instead of panicking inside a tile render.
#[cfg_attr(not(feature = "stac"), allow(dead_code))]
pub(crate) fn union_opaque_mask(
    layers: &[&RasterImage],
    height: usize,
    width: usize,
) -> ndarray::Array2<bool> {
    let mut union = ndarray::Array2::<bool>::from_elem((height, width), false);
    for layer in layers {
        let mask = layer.mask();
        if mask.dim() != (height, width) {
            continue;
        }
        for (covered, &masked) in union.iter_mut().zip(mask.iter()) {
            if !masked {
                *covered = true;
            }
        }
    }
    union
}

/// Restore one pixel of masked footprint edge from an opaque 4-neighbour.
///
/// For every pixel that was masked on entry, if any of its four orthogonal
/// neighbours was opaque on entry, copy that neighbour's band values in and
/// clear the mask. Neighbour lookup uses a snapshot of the *original* mask so
/// the dilation is exactly one pixel deep and does not cascade inward.
///
/// `covered` is the union opacity of *every* asset in the mosaic (see
/// [`union_opaque_mask`]). A pixel that any asset covers is skipped, so this
/// pass only ever fills ground that is otherwise empty — it can never paint a
/// copied value over another neighbour's real pixel.
///
/// Returns the number of pixels repaired (useful for tests and tracing).
///
/// # Scope
///
/// Applied per asset inside the STAC mosaic path only, never to a single-COG
/// source: a lone COG that ends at a real coastline has no neighbour to meet,
/// so extending it would only add a halo with no seam to close.
#[cfg_attr(not(feature = "stac"), allow(dead_code))]
pub(crate) fn dilate_masked_edges(img: &mut RasterImage, covered: &ndarray::Array2<bool>) -> usize {
    let (bands, height, width) = img.data().dim();
    let (mut data, mut mask) = img.views_mut();

    // Snapshot opacity so dilation cannot cascade more than one pixel.
    let was_opaque = snapshot_opaque(mask.view());

    // A wrong-shaped `covered` is a caller bug; treat it as "nothing covered"
    // rather than indexing out of bounds inside a tile render.
    let covered = (covered.dim() == (height, width)).then_some(covered);

    let mut repaired = 0usize;
    for y in 0..height {
        for x in 0..width {
            if was_opaque[y * width + x] {
                continue;
            }
            // Composite-aware guard: another asset already has real data here,
            // so an invented pixel would only compete with it (and under
            // `first`, beat it). Never touch covered ground.
            if covered.is_some_and(|c| c[[y, x]]) {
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

    /// The "no other asset covers anything" mask: dilation with this behaves
    /// exactly like the old unconditional pass. Takes dimensions rather than
    /// `&RasterImage` so the call site can hold the `&mut` borrow.
    fn uncovered(height: usize, width: usize) -> Array2<bool> {
        Array2::<bool>::from_elem((height, width), false)
    }

    fn mask_row(img: &RasterImage, y: usize) -> String {
        (0..img.width())
            .map(|x| if img.mask()[[y, x]] { '.' } else { '#' })
            .collect()
    }

    #[test]
    fn dilate_fills_one_pixel_into_masked_side() {
        // Two opaque columns then a masked run: dilation extends by exactly 1.
        let mut img = from_opacity(&["##......"]);
        let n = dilate_masked_edges(&mut img, &uncovered(1, 8));
        assert_eq!(n, 1, "only the pixel adjacent to opaque is filled");
        assert_eq!(mask_row(&img, 0), "###.....");
        // The copied value comes from the inward neighbour (index 1).
        assert!((img.data()[[0, 0, 2]] - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn dilate_does_not_cascade() {
        // A lone opaque pixel must grow by 1 in each direction, not flood.
        let mut img = from_opacity(&["...", ".#.", "..."]);
        let n = dilate_masked_edges(&mut img, &uncovered(3, 3));
        assert_eq!(n, 4, "four orthogonal neighbours, one pixel deep");
        assert_eq!(mask_row(&img, 0), ".#.");
        assert_eq!(mask_row(&img, 1), "###");
        assert_eq!(mask_row(&img, 2), ".#.");
    }

    #[test]
    fn dilate_leaves_fully_opaque_untouched() {
        let mut img = from_opacity(&["###", "###"]);
        assert_eq!(dilate_masked_edges(&mut img, &uncovered(2, 3)), 0);
        assert_eq!(mask_row(&img, 0), "###");
    }

    #[test]
    fn dilate_leaves_fully_masked_untouched() {
        let mut img = from_opacity(&["...", "..."]);
        assert_eq!(
            dilate_masked_edges(&mut img, &uncovered(2, 3)),
            0,
            "no opaque seed to dilate from"
        );
    }

    #[test]
    fn dilate_skips_pixels_covered_by_another_asset() {
        // The overlap-zone case from review: asset A has a masked edge at
        // column 3, but asset B has REAL data there. A must not invent a pixel
        // into B's ground — under `first` that copied value would win.
        let mut a = from_opacity(&["####...."]);
        let b = from_opacity(&["...#####"]);

        // Union of A and B: columns 0..3 from A, 3..8 from B -> all covered.
        let covered = union_opaque_mask(&[&a, &b], 1, 8);
        assert_eq!(
            covered.iter().filter(|c| **c).count(),
            8,
            "B really covers the slot column"
        );

        let n = dilate_masked_edges(&mut a, &covered);
        assert_eq!(n, 0, "no pixel may be invented where B has real data");
        assert_eq!(mask_row(&a, 0), "####....", "asset A unchanged");
    }

    #[test]
    fn dilate_still_fills_where_no_asset_covers() {
        // The inverse: the same masked edge, but nothing else covers it. The
        // seam repair must still happen, or the fix would have removed it.
        let mut a = from_opacity(&["####...."]);
        let covered = union_opaque_mask(&[&a], 1, 8);
        let n = dilate_masked_edges(&mut a, &covered);
        assert_eq!(n, 1);
        assert_eq!(mask_row(&a, 0), "#####...");
    }

    #[test]
    fn union_opaque_mask_ors_layers_and_ignores_shape_mismatch() {
        let a = from_opacity(&["##.."]);
        let b = from_opacity(&["..#."]);
        let covered = union_opaque_mask(&[&a, &b], 1, 4);
        assert!(covered[[0, 0]] && covered[[0, 1]] && covered[[0, 2]]);
        assert!(!covered[[0, 3]], "nobody covers column 3");

        // A differently-sized layer contributes nothing rather than panicking.
        let odd = from_opacity(&["###"]);
        let covered = union_opaque_mask(&[&odd, &a], 1, 4);
        assert_eq!(mask_covered(&covered), "##..");
    }

    fn mask_covered(covered: &Array2<bool>) -> String {
        covered.iter().map(|c| if *c { '#' } else { '.' }).collect()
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

    #[test]
    fn close_on_the_measured_seam_shape() {
        // The real defect: two assets each ending mid-column with opposite
        // sub-pixel phase, leaving a slot that NEITHER covers. Column 4 is
        // masked in both, so it is genuinely uncovered and either asset may
        // grow into it — that is what makes the seam repair legal here.
        let mut left = from_opacity(&["####....", "####...."]);
        let mut right = from_opacity(&[".....###", ".....###"]);

        let left_covered = union_opaque_mask(&[&right], 2, 8);
        let right_covered = union_opaque_mask(&[&left], 2, 8);
        assert!(!left_covered[[0, 4]] && !right_covered[[0, 4]]);

        let n_left = dilate_masked_edges(&mut left, &left_covered);
        let n_right = dilate_masked_edges(&mut right, &right_covered);
        assert_eq!(n_left, 2, "left grows one pixel into the slot, per row");
        assert_eq!(n_right, 2, "right grows into the same slot, per row");
        // Union: left now covers 0..5, right covers 3..8 -> already opaque
        // everywhere via the mosaic; assert the union has no hole.
        let mut union = left;
        let (data_r, mask_r) = right.into_parts();
        {
            let (mut data_u, mut mask_u) = union.views_mut();
            let (_, h, w) = data_u.dim();
            for y in 0..h {
                for x in 0..w {
                    if mask_u[[y, x]] && !mask_r[[y, x]] {
                        for b in 0..1 {
                            data_u[[b, y, x]] = data_r[[b, y, x]];
                        }
                        mask_u[[y, x]] = false;
                    }
                }
            }
        }
        assert_eq!(mask_row(&union, 0), "########");
        assert_eq!(close_holes_1px(&mut union), 0, "nothing left to close");
    }
}
