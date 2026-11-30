//! The word dictionaries of ICU4X's compiled data as an ICU4X data blob.

use std::io::Write;

use icu_provider::dynutil::UpcastDataPayload;
use icu_provider::export::{DataExporter, ExportMarker, FlushMetadata};
use icu_provider::prelude::*;
use icu_provider_blob::export::BlobExporter;
use icu_segmenter::provider::{Baked, SegmenterDictionaryAutoV2, SegmenterDictionaryExtendedV2};

/// The dictionaries of the marker `SegmenterDictionaryAutoV2` that the word segmenter loads:
/// Chinese and Japanese.
const AUTO: &[&DataMarkerAttributes] = &[DataMarkerAttributes::from_str_or_panic("cjdict")];

/// The dictionaries of the marker `SegmenterDictionaryExtendedV2` that the word segmenter
/// loads: Burmese, Khmer, Lao and Thai.
const EXTENDED: &[&DataMarkerAttributes] = &[
    DataMarkerAttributes::from_str_or_panic("burmesedict"),
    DataMarkerAttributes::from_str_or_panic("khmerdict"),
    DataMarkerAttributes::from_str_or_panic("laodict"),
    DataMarkerAttributes::from_str_or_panic("thaidict"),
];

/// Writes the blob of the dictionaries to `sink`.
pub(crate) fn write<'w>(sink: impl Write + Sync + 'w) -> Result<(), DataError> {
    let mut exporter = BlobExporter::new_with_sink(Box::new(sink));
    put::<SegmenterDictionaryAutoV2>(&exporter, AUTO)?;
    put::<SegmenterDictionaryExtendedV2>(&exporter, EXTENDED)?;
    exporter.close()?;
    Ok(())
}

/// Puts the data of marker `M` with each of `attributes` from the compiled data.
fn put<M>(
    exporter: &BlobExporter<'_>,
    attributes: &[&DataMarkerAttributes],
) -> Result<(), DataError>
where
    M: DataMarker,
    Baked: DataProvider<M>,
    ExportMarker: UpcastDataPayload<M>,
{
    for &attributes in attributes {
        let id = DataIdentifierBorrowed::for_marker_attributes(attributes);
        let response = DataProvider::<M>::load(
            &Baked,
            DataRequest {
                id,
                ..DataRequest::default()
            },
        )?;
        exporter.put_payload(M::INFO, id, &ExportMarker::upcast(response.payload))?;
    }
    exporter.flush(M::INFO, FlushMetadata::default())
}

#[cfg(test)]
mod tests {
    use f_office_docs::Words;
    use icu_provider_blob::BlobDataProvider;
    use icu_segmenter::WordSegmenter;
    use icu_segmenter::options::WordBreakInvariantOptions;

    use super::write;

    /// A phrase of each script of the dictionaries: Thai, Lao, Khmer, Burmese, Japanese and
    /// Chinese.
    const PHRASES: [&str; 6] = [
        "\u{e17}\u{e38}\u{e01}\u{e2a}\u{e2d}\u{e07}\u{e2a}\u{e31}\u{e1b}\u{e14}\u{e32}\u{e2b}\u{e4c}",
        "\u{e9e}\u{eb2}\u{eaa}\u{eb2}\u{ea5}\u{eb2}\u{ea7}\u{ec0}\u{e9b}\u{eb1}\u{e99}\u{e9e}\u{eb2}\u{eaa}\u{eb2}",
        "\u{1797}\u{17b6}\u{179f}\u{17b6}\u{1781}\u{17d2}\u{1798}\u{17c2}\u{179a}\u{1782}\u{17ba}\u{1787}\u{17b6}\u{1797}\u{17b6}\u{179f}\u{17b6}",
        "\u{1019}\u{103c}\u{1014}\u{103a}\u{1019}\u{102c}\u{1018}\u{102c}\u{101e}\u{102c}\u{1005}\u{1000}\u{102c}\u{1038}",
        "\u{6771}\u{4eac}\u{90fd}\u{306b}\u{4f4f}\u{3093}\u{3067}\u{3044}\u{307e}\u{3059}",
        "\u{6211}\u{4eec}\u{4eca}\u{5929}\u{53bb}\u{516c}\u{56ed}",
    ];

    fn breaks(segmenter: &WordSegmenter, text: &str) -> Vec<usize> {
        segmenter.as_borrowed().segment_str(text).collect()
    }

    fn blob() -> Vec<u8> {
        let mut blob = Vec::new();
        write(&mut blob).unwrap();
        blob
    }

    #[test]
    fn splits_each_script_as_the_compiled_dictionaries_do() {
        let options = WordBreakInvariantOptions::default();
        let provider = BlobDataProvider::try_new_from_blob(blob().into_boxed_slice()).unwrap();
        let mut loaded = WordSegmenter::new_for_non_complex_scripts(options).static_to_owned();
        loaded
            .load_dictionary_with_buffer_provider(&provider)
            .unwrap();
        let compiled = WordSegmenter::new_dictionary(options).static_to_owned();
        let rules = WordSegmenter::new_for_non_complex_scripts(options).static_to_owned();
        for phrase in PHRASES {
            let words = breaks(&loaded, phrase);
            assert_eq!(words, breaks(&compiled, phrase), "{phrase}");
            assert_ne!(words, breaks(&rules, phrase), "{phrase}");
        }
    }

    #[test]
    fn gives_the_viewer_its_dictionaries() {
        let words = Words::with_dictionaries(blob()).unwrap();
        assert!(words.has_dictionaries());
    }
}
