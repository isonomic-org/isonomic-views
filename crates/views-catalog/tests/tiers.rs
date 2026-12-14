// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The conversation tier admits the agent components; no tier admits a gate.

use views_catalog::{
    COMPONENTS, CONVERSATION, GATES, Tier, added, admits, authoring_guide, authoring_guide_in,
    check, check_in, is_gate, tier_guide, validate_artifact_in, validate_in,
};
use views_ir::{Artifact, Doc, Limits};

fn view(body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ plan: null, picked: null }}}}>{body}</View>")
}

fn codes(src: &str, tier: Tier) -> Vec<String> {
    check_in(src, tier)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

#[test]
fn every_agent_example_is_clean_in_a_conversation_and_refused_elsewhere() {
    for c in CONVERSATION {
        let src = view(c.example);
        let r = check_in(&src, Tier::Conversation);
        assert!(r.ok, "{}: {:?}", c.tag, r.diagnostics);
        let base = check(&src);
        assert!(!base.ok, "{} passes the base tier", c.tag);
        let outside: Vec<_> = base
            .diagnostics
            .iter()
            .filter(|d| d.code == "outside-tier")
            .collect();
        assert_eq!(outside.len(), 1, "{}: {:?}", c.tag, base.diagnostics);
        assert!(outside[0].message.contains(c.tag));
        assert!(outside[0].node.is_some());
    }
}

#[test]
fn the_tiers_admit_what_they_say() {
    for c in COMPONENTS {
        assert!(admits(Tier::Base, c.tag), "{}", c.tag);
        assert!(admits(Tier::Conversation, c.tag), "{}", c.tag);
    }
    for c in CONVERSATION {
        assert!(!admits(Tier::Base, c.tag), "{}", c.tag);
        assert!(admits(Tier::Conversation, c.tag), "{}", c.tag);
        assert!(!is_gate(c.tag), "{}", c.tag);
        assert!(
            COMPONENTS.iter().all(|b| b.tag != c.tag),
            "{} is in both",
            c.tag
        );
    }
    assert!(added(Tier::Base).is_empty());
    assert_eq!(added(Tier::Conversation).len(), CONVERSATION.len());
    assert_eq!(Tier::default(), Tier::Base);
    assert_eq!(Tier::Conversation.name(), "conversation");
}

#[test]
fn no_tier_admits_a_gate() {
    let more = [
        "ApprovePurchase",
        "ConsentForm",
        "PermissionDialog",
        "approvalcard",
    ];
    for tag in GATES.iter().copied().chain(more) {
        assert!(is_gate(tag), "{tag}");
        for tier in [Tier::Base, Tier::Conversation] {
            assert!(!admits(tier, tag), "{tag} in {tier:?}");
            let src = view(&format!("<{tag} title=\"Pay now\" />"));
            let r = check_in(&src, tier);
            assert!(!r.ok, "{tag}");
            let gate: Vec<_> = r
                .diagnostics
                .iter()
                .filter(|d| d.code == "gate-component")
                .collect();
            assert_eq!(gate.len(), 1, "{tag}: {:?}", r.diagnostics);
            assert!(gate[0].hint.is_some());
            assert!(
                r.diagnostics.iter().all(|d| d.code != "unknown-component"),
                "{tag}: {:?}",
                r.diagnostics
            );
        }
    }
    for tag in ["Button", "Card", "Dialog", "Text", "StepTrail"] {
        assert!(!is_gate(tag), "{tag}");
    }
}

#[test]
fn a_gate_inside_an_agent_component_tree_is_still_refused() {
    let src = view(r#"<Card><StepTrail steps={["One"]} /><Col><ApprovalCard /></Col></Card>"#);
    let c = codes(&src, Tier::Conversation);
    assert!(c.contains(&"gate-component".to_string()), "{c:?}");
    assert!(!c.contains(&"outside-tier".to_string()), "{c:?}");
}

#[test]
fn agent_props_are_checked_like_any_others() {
    let src = view(r#"<StepTrail stepz={["One"]} />"#);
    let c = codes(&src, Tier::Conversation);
    assert!(c.contains(&"unknown-prop".to_string()), "{c:?}");
    assert!(c.contains(&"missing-prop".to_string()), "{c:?}");
    let src = view(r#"<ResultCarousel title="x" items={[]} compact="maybe" />"#);
    assert!(!check_in(&src, Tier::Conversation).ok);
    let src = view(r#"<RecommendationCard options={[]}>child</RecommendationCard>"#);
    assert!(!check_in(&src, Tier::Conversation).ok);
}

#[test]
fn the_streaming_and_artifact_checks_follow_the_tier() {
    let src = view(r#"<StepTrail steps={["One", "Two"]} />"#);
    let doc = Doc::parse(&src, &Limits::default());
    assert!(validate_in(&doc, Tier::Conversation).is_empty());
    assert!(
        validate_in(&doc, Tier::Base)
            .iter()
            .any(|d| d.code == "outside-tier")
    );
    // A prefix still being written holds its diagnostics back in either tier.
    let mut a = Artifact::create("", Limits::default());
    a.append(&src[..src.len() - 12]);
    assert!(
        validate_artifact_in(&a, Tier::Conversation)
            .iter()
            .all(|d| d.code != "outside-tier")
    );
    let whole = Artifact::create(&src, Limits::default());
    assert!(validate_artifact_in(&whole, Tier::Conversation).is_empty());
    assert!(!validate_artifact_in(&whole, Tier::Base).is_empty());
}

#[test]
fn the_conversation_guide_adds_the_agent_components_and_the_gate_rule() {
    let base = authoring_guide(&[]);
    assert_eq!(base, authoring_guide_in(&[], Tier::Base));
    assert!(tier_guide(Tier::Base).is_empty());
    let talk = authoring_guide_in(&[], Tier::Conversation);
    let added = tier_guide(Tier::Conversation);
    assert!(talk.contains(&added));
    assert_eq!(talk.len(), base.len() + added.len());
    for c in CONVERSATION {
        assert!(!base.contains(&format!("\n<{}>", c.tag)), "{}", c.tag);
        assert!(added.contains(&format!("\n<{}>", c.tag)), "{}", c.tag);
        assert!(added.contains(c.example), "{}", c.tag);
    }
    for g in GATES {
        assert!(added.contains(g), "{g}");
    }
    assert!(added.contains("the app asks"));
}
