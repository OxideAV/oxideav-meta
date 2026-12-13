//! Check feature selection, bundle membership and the actual factories
//! together. A sibling in the build script's list alone proves none of them.

use oxideav_core::{CodecId, RuntimeContext};

#[test]
fn codec_features_match_the_runtime_registry() {
    let mut ctx = RuntimeContext::new();
    oxideav_meta::register_all(&mut ctx);

    // Feature, enabled, codec id, encoder available. Each listed codec
    // has a decoder. A single Indeo feature installs two different IDs.
    let audio = [
        ("cook", cfg!(feature = "cook"), "cook", false),
        ("dts", cfg!(feature = "dts"), "dts", true),
        ("midi", cfg!(feature = "midi"), "midi", false),
        ("wavpack", cfg!(feature = "wavpack"), "wavpack", true),
    ];
    let video = [
        ("evc", cfg!(feature = "evc"), "evc", true),
        ("indeo", cfg!(feature = "indeo"), "indeo3", false),
        ("indeo", cfg!(feature = "indeo"), "indeo5", false),
        ("lagarith", cfg!(feature = "lagarith"), "lagarith", true),
        ("vc2", cfg!(feature = "vc2"), "vc2", true),
    ];
    for (category, preset, codecs) in [
        ("audio-codec", cfg!(feature = "audio"), &audio[..]),
        ("video-codec", cfg!(feature = "video"), &video[..]),
    ] {
        if cfg!(any(feature = "all", feature = "pure-rust")) {
            assert!(preset, "missing {category} bundle");
        }
        for &(feature, enabled, codec, encode) in codecs {
            assert!(!preset || enabled, "{category} bundle skipped {feature}");
            assert_eq!(oxideav_meta::category_of(feature), Some(category));
            assert_eq!(
                oxideav_meta::ENABLED_SIBLINGS
                    .iter()
                    .any(|&(_, short)| short == feature),
                enabled,
                "{feature} feature"
            );
            let id = CodecId::new(codec);
            assert_eq!(ctx.codecs.has_decoder(&id), enabled, "{codec} decoder");
            assert_eq!(
                ctx.codecs.has_encoder(&id),
                enabled && encode,
                "{codec} encoder"
            );
        }
    }
    // aptX has identifiers only. The other two Indeo generations have
    // no implementation in the sibling.
    for codec in ["aptx", "indeo2", "indeo4"] {
        let id = CodecId::new(codec);
        assert!(!ctx.codecs.has_decoder(&id), "{codec} decoder");
        assert!(!ctx.codecs.has_encoder(&id), "{codec} encoder");
    }
}
