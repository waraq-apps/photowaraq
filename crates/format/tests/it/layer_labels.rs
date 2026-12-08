use photowaraq_color::{ColorMode, SampleType};
use photowaraq_doc::{Document, LabelColor, Layer, Size};

#[test]
fn layer_labels_pwaraq_roundtrip_all_colors_and_depths() {
    for depth in SampleType::ALL {
        let mut doc = Document::new("Labels", Size::new(2, 2), ColorMode::Rgb, depth);
        for color in LabelColor::ALL {
            let mut child = Layer::raster("Child", doc.pixel_format());
            child.label = color;
            let mut group = Layer::group(color.label(), vec![child]);
            group.label = color;
            doc.layers.push(group);
        }
        let bytes = photowaraq_format::save_to_bytes(&doc, &Default::default()).unwrap();
        assert_eq!(photowaraq_format::load_from_bytes(&bytes).unwrap(), doc, "{depth:?}");
        assert!(photowaraq_format::load_from_bytes(&bytes[..bytes.len() / 2]).is_err());
    }
}
