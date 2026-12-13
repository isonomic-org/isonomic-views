// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the catalog and the validator say about a `Slot` ratio, and the authoring guide's
//! word that media is drawn by the host in a `Slot`.

use views_catalog::{authoring_guide, check, component};
use views_ir::{Diagnostic, Severity};

fn diags(src: &str) -> Vec<Diagnostic> {
    check(src).diagnostics
}

fn view(body: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ n: \"notes\", h: \"lg\", t: \"Notes\" }}}}>{body}</View>"
    )
}

/// Given a slot with `ratio="16/9"`, when the view is checked, then it is clean;
/// `ratio="5/4"` is `bad-value` listing the ratios `Image` takes; `ratio` with `height` is a
/// warning that one of them is ignored.
#[test]
fn slot_takes_the_image_ratios() {
    let ok = view("<Slot name=\"intro-video\" ratio=\"16/9\" />");
    assert!(diags(&ok).is_empty(), "{:?}", diags(&ok));
    let bad = diags(&view("<Slot name=\"intro-video\" ratio=\"5/4\" />"));
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert_eq!(bad[0].code, "bad-value");
    let image = component("Image").expect("image");
    let slot = component("Slot").expect("slot");
    assert_eq!(
        slot.prop("ratio").map(|p| p.ty),
        image.prop("ratio").map(|p| p.ty)
    );
    let both = diags(&view(
        "<Slot name=\"intro-video\" ratio=\"16/9\" height=\"md\" />",
    ));
    assert!(
        both.iter()
            .any(|d| d.severity == Severity::Warning && d.code == "ignored-prop"),
        "{both:?}"
    );
    let image = diags(&view(
        "<Image asset=\"cover\" alt=\"Cover\" ratio=\"4/3\" height=\"md\" />",
    ));
    assert_eq!(image.len(), 1, "{image:?}");
    assert_eq!(image[0].code, "ignored-prop");
}

/// Given the generated authoring guide, when a model looks under `<Slot>` for
/// how to show a video or a map, then the entry names video, audio, maps and embedded
/// documents and shows a media example.
#[test]
fn the_guide_says_media_is_a_slot() {
    let guide = authoring_guide(&[]);
    let at = guide.find("\n<Slot>").expect("a Slot entry");
    let entry = &guide[at..];
    let entry = &entry[..entry[1..].find("\n<").map_or(entry.len(), |e| e + 1)];
    for word in ["video", "audio", "map", "embed"] {
        assert!(entry.to_lowercase().contains(word), "{word}: {entry}");
    }
    let slot = component("Slot").expect("slot");
    let example = check(&format!("<View version=\"0.1\">{}</View>", slot.example));
    assert!(example.ok, "{:?}", example.diagnostics);
}

/// Given the slot's catalog entry, when it is read, then its role is `group`
/// and its doc says that the host decides, which the guide prints.
#[test]
fn the_slot_entry_says_the_host_decides() {
    let slot = component("Slot").expect("slot");
    assert_eq!(slot.role, "group");
    assert!(slot.doc.contains("host"));
    assert!(authoring_guide(&[]).contains(slot.doc));
}
