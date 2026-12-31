// The queue passes image/pwg-raster through unchanged. Its PDF filter uses
// the widest stock's margins for custom sizes, which overlap on 15 mm tape.
use futures::{executor::block_on, io::AsyncWriteExt};
use print_raster::{
    model::cups::*,
    writer::{cups::CupsRasterWriterV2BE, RasterPageWriter, RasterWriter},
};
use std::pin::Pin;

const ROW: usize = 120;

fn header(mm: u32) -> CupsPageHeaderV2 {
    let points = |n: u32| (n as f64 * 72. / 25.4).round() as u32;
    let mut h = CupsPageHeaderV2::from(CupsPageHeaderV1 {
        media_class: "PwgRaster".into(),
        media_color: String::new(),
        media_type: String::new(),
        output_type: String::new(),
        advance_distance: 0,
        advance_media: CupsAdvance::Never,
        collate: false,
        cut_media: CupsCut::Never,
        duplex: false,
        resolution: CupsResolution {
            cross_feed: 203,
            feed: 203,
        },
        imaging_bbox: CupsImagingBoundingBox {
            left: 0,
            bottom: 0,
            right: points(15),
            top: points(mm),
        },
        insert_sheet: false,
        jog: CupsJog::Never,
        leading_edge: CupsLeadingEdge::Top,
        margins: CupsMargins { left: 0, bottom: 0 },
        manual_feed: false,
        media_position: 0,
        media_weight: 0,
        mirror_print: false,
        negative_print: false,
        num_copies: 1,
        orientation: CupsOrientation::Portrait,
        output_face_up: false,
        page_size: CupsPageSize {
            width: points(15),
            height: points(mm),
        },
        separations: false,
        tray_switch: false,
        tumble: false,
        width: ROW as u32,
        height: mm * 8,
        cups_media_type: 0,
        bits_per_color: 8,
        bits_per_pixel: 8,
        bytes_per_line: ROW as u32,
        color_order: CupsColorOrder::Chunky,
        color_space: CupsColorSpace::sGray,
        cups_compression: 0,
        cups_row_count: 0,
        cups_row_feed: 0,
        cups_row_step: 0,
    });
    h.num_colors = 1;
    h.vendor_u32[..7].copy_from_slice(&[1, 1, 1, 0, 0, ROW as u32, mm * 8]);
    h.vendor_u32[7] = 0xffffff;
    h.page_size_name = format!("custom_15x{mm}mm_15x{mm}mm");
    h
}

pub fn encode(pixels: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mm = crate::geometry::length_mm(pixels)?;
    let result: Result<_, Box<dyn std::error::Error>> = block_on(async {
        let mut bytes = Vec::new();
        let writer = CupsRasterWriterV2BE::new(Pin::new(&mut bytes)).await?;
        let mut page = writer.next_page(&header(mm as u32)).await?;
        let mut line = [255; ROW];
        for row in pixels.as_chunks::<96>().0 {
            line[12..108].copy_from_slice(row);
            page.content_mut().write_all(&line).await?;
        }
        page.finish().await?;
        Ok((bytes, mm))
    });
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::AsyncReadExt;
    use print_raster::reader::{
        cups::unified::CupsRasterUnifiedReader, RasterPageReader, RasterReader,
    };
    #[test]
    fn driver_reads_variable_lengths() {
        for mm in [10, 23, 50, 120] {
            let mut input = vec![255; 96 * mm * 8];
            input[0] = 0;
            *input.last_mut().unwrap() = 0;
            let (bytes, length) = encode(&input).unwrap();
            assert_eq!(length, mm);
            assert!(bytes.starts_with(b"RaS2PwgRaster\0"));
            if mm == 23 {
                if let Some(path) = std::env::var_os("E16_TEST_PWG") {
                    std::fs::write(path, &bytes).unwrap();
                }
            }
            block_on(async {
                let mut src = bytes.as_slice();
                let reader = CupsRasterUnifiedReader::new(Pin::new(&mut src))
                    .await
                    .unwrap();
                let mut page = reader.next_page().await.unwrap().unwrap();
                assert_eq!(page.header().v1.height, (8 * mm) as u32);
                assert_eq!(page.header().v1.width, 120);
                let mut output = Vec::new();
                page.content_mut().read_to_end(&mut output).await.unwrap();
                assert_eq!(output.len(), 120 * 8 * mm);
                for (line, expected) in output
                    .as_chunks::<120>()
                    .0
                    .iter()
                    .zip(input.as_chunks::<96>().0)
                {
                    assert_eq!(&line[12..108], expected);
                    assert_eq!(&line[..12], &[255; 12]);
                    assert_eq!(&line[108..], &[255; 12]);
                }
                assert!(page.next_page().await.unwrap().is_none());
            });
        }
    }
}
