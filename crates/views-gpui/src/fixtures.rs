// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sample data the screenshot and playground hosts grant, so data-bound views show content.

use ui::{AnyElement, App, IntoElement, ParentElement, Styled, Window, component::v_flex, div};
use views_expr::Value;
use views_runtime::{FixtureHost, SlotRequest};

use crate::{SlotContent, style};

/// Slot content for screenshots and the playground: a short block of text where the host
/// would draw its own editor.
pub struct SampleSlots;

impl SlotContent for SampleSlots {
    fn element(&mut self, req: &SlotRequest, _: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let t = style::tokens(cx);
        let body = match req.name.as_str() {
            "notes" => {
                "Agreed to ship the beta on Friday. Ada owns the release notes; Grace checks the migration."
            }
            _ => "Content drawn by the host.",
        };
        Some(
            v_flex()
                .w_full()
                .gap_1()
                .px_3()
                .py_2()
                .rounded(t.radius)
                .bg(t.muted)
                .child(
                    div()
                        .text_xs()
                        .text_color(t.muted_foreground)
                        .child("Drawn by the host"),
                )
                .child(div().child(body))
                .into_any_element(),
        )
    }
}

/// A sample picture as SVG text: a flat scene in two tones with a sun. The repository holds
/// no binary files, so the sample images are generated.
fn scene(sky: &str, land: &str, sun: &str, w: u32, h: u32) -> Vec<u8> {
    let (hw, hh) = (w / 2, h / 2);
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">
<rect width="{w}" height="{h}" fill="{sky}"/>
<circle cx="{}" cy="{}" r="{}" fill="{sun}"/>
<path d="M0 {h} L0 {} L{} {} L{hw} {} L{} {} L{w} {} L{w} {h} Z" fill="{land}"/>
</svg>"#,
        w * 7 / 10,
        h * 3 / 10,
        h / 8,
        h * 7 / 10,
        w / 4,
        hh,
        h * 3 / 4,
        w * 3 / 4,
        h * 11 / 20,
        h * 4 / 5,
    )
    .into_bytes()
}

/// The time the sample host gives: 2026-11-14 09:41:30 in UTC. Screenshots must not change
/// with the day they are taken.
pub const SAMPLE_TIME: f64 = 1_794_649_290.0;

pub fn host() -> FixtureHost {
    let j = |s: &str| Value::from_json(&serde_json::from_str(s).unwrap_or_default());
    FixtureHost::default()
        .with_time(SAMPLE_TIME, 0)
        .with_slot("notes")
        .with_image("lighthouse", scene("#cfe3f5", "#2f5d50", "#f6c453", 1600, 900))
        .with_image("harbour", scene("#f3d9c4", "#3b4a6b", "#e8734a", 1200, 900))
        .with_image("dunes", scene("#e9e2f5", "#b7791f", "#fff3c4", 900, 900))
        .with_image("forest", scene("#d7efe0", "#1f4d3a", "#f2f2f2", 900, 1200))
        .with_image("portrait-ada", scene("#f5d0d0", "#7a2e3a", "#ffffff", 400, 400))
        .with_image("not-a-picture", &b"these bytes are not an image"[..])
        .with_data("sales", j(r#"{"total": 184200, "growth": 0.124, "months": [
            {"month": "Jan", "revenue": 12400, "orders": 310}, {"month": "Feb", "revenue": 13900, "orders": 342},
            {"month": "Mar", "revenue": 15100, "orders": 371}, {"month": "Apr", "revenue": 14200, "orders": 355},
            {"month": "May", "revenue": 16800, "orders": 402}, {"month": "Jun", "revenue": 18300, "orders": 437}],
            "regions": [{"region": "North", "share": 38}, {"region": "South", "share": 24}, {"region": "East", "share": 21}, {"region": "West", "share": 17}]}"#))
        .with_data("team", j(r#"[
            {"name": "Ada Lovelace", "role": "Engineering", "status": "active", "tickets": 12},
            {"name": "Grace Hopper", "role": "Platform", "status": "away", "tickets": 7},
            {"name": "Alan Turing", "role": "Research", "status": "active", "tickets": 9},
            {"name": "Katherine Johnson", "role": "Analytics", "status": "active", "tickets": 4}]"#))
        .with_data("weather", j(r#"{"city": "Buffalo", "temp": 41, "condition": "Cloudy", "week": [
            {"day": "Mon", "high": 44}, {"day": "Tue", "high": 47}, {"day": "Wed", "high": 39},
            {"day": "Thu", "high": 36}, {"day": "Fri", "high": 42}]}"#))
        .with_result("search_orders", j(r#"[{"id": "A-1001", "customer": "Northwind", "total": 1240, "status": "paid"},
            {"id": "A-1002", "customer": "Contoso", "total": 860, "status": "open"}]"#))
        .with_result("open_tickets", j(r#"[{"id": "T-204", "subject": "Invoice shows the wrong tax", "owner": "Ada", "age": 3},
            {"id": "T-207", "subject": "Export stops at 500 rows", "owner": "Grace", "age": 2},
            {"id": "T-211", "subject": "Password reset mail is late", "owner": "Alan", "age": 1}]"#))
}
