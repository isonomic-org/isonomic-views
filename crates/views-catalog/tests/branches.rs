// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on `If` and `Else` chains.

use views_catalog::check;

fn codes(body: &str) -> Vec<String> {
    let src = format!(r#"<View version="0.1" local={{{{ n: 0 }}}}>{body}</View>"#);
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

#[test]
fn an_else_follows_an_if_or_an_else_if() {
    for ok in [
        r#"<If when={local.n == 0}><Text>None</Text></If><Else><Text>Some</Text></Else>"#,
        "<If when={local.n == 0}><Text>None</Text></If>\n  <Else when={local.n == 1}><Text>One</Text></Else>\n  <Else><Text>Many</Text></Else>",
        r#"<Card><If when={local.n > 0}><Text>Some</Text></If><Else>None yet</Else></Card>"#,
        r#"<Menu label="More"><If when={local.n > 0}><MenuItem label="Clear" /></If><Else><MenuItem label="Add" /></Else></Menu>"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    for bad in [
        r#"<Else><Text>Alone</Text></Else>"#,
        r#"<If when={local.n == 0}><Text>None</Text></If><Divider /><Else><Text>Some</Text></Else>"#,
        r#"<If when={true}><Text>A</Text></If><Else><Text>B</Text></Else><Else><Text>C</Text></Else>"#,
        r#"<Col><If when={true}><Text>A</Text></If></Col><Else><Text>B</Text></Else>"#,
    ] {
        assert!(
            codes(bad).contains(&"else-without-if".to_string()),
            "{bad}: {:?}",
            codes(bad)
        );
    }
}
