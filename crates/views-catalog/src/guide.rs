// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The authoring guide: plain text a model is given so it knows what it may write.

use std::fmt::Write as _;

use crate::{
    COMPONENTS, Category, Children, Component, GATES, Tier, UNIVERSAL, VERSION, classes::PATTERNS,
    icons, tokens,
};

/// Build the guide. `examples` are complete views (name, source) appended at the end.
pub fn authoring_guide(examples: &[(&str, &str)]) -> String {
    authoring_guide_in(examples, Tier::Base)
}

/// The guide for a view checked against `tier`: the base guide with the components the tier
/// adds after the others (see [`tier_guide`]).
pub fn authoring_guide_in(examples: &[(&str, &str)], tier: Tier) -> String {
    let mut g = String::new();
    let _ = writeln!(g, "ISONOMIC VIEWS: AUTHORING GUIDE (catalog {VERSION})");
    let _ = writeln!(g, "Generated from the catalog. Do not edit by hand.\n");
    g.push_str(RULES);
    g.push_str("\nCOMPONENTS\n");
    for cat in [
        Category::Layout,
        Category::Text,
        Category::Input,
        Category::Display,
        Category::Control,
    ] {
        let _ = writeln!(g, "\n## {}", cat.name());
        for c in COMPONENTS.iter().filter(|c| c.category == cat) {
            entry(&mut g, c);
        }
    }
    g.push_str(&tier_guide(tier));
    let _ = writeln!(g, "\nEvery element also accepts:");
    for p in UNIVERSAL {
        let _ = writeln!(g, "  {:<12} {}", p.name, p.doc);
    }
    g.push_str("\nFUNCTIONS (use inside { })\n");
    for (_, sig, doc) in views_expr::FUNCTIONS {
        let _ = writeln!(g, "  {sig:<40} {doc}");
    }
    g.push_str("\nACTIONS (event props such as onClick and onChange; separate several with ;)\n");
    for (_, sig, doc) in views_runtime_actions() {
        let _ = writeln!(g, "  {sig:<40} {doc}");
    }
    g.push_str("\nCLASS UTILITIES (the class prop; token values only, nothing in brackets)\n");
    for (pat, doc) in PATTERNS {
        let _ = writeln!(g, "  {pat:<44} {doc}");
    }
    let _ = writeln!(g, "\nTONES   {}", tokens::TONES.join(" "));
    let _ = writeln!(g, "PALETTE {}", tokens::PALETTE.join(" "));
    let _ = writeln!(g, "HEIGHTS xs sm md lg xl");
    let _ = writeln!(g, "ICONS   {}", icons::COMMON_ICONS.join(" "));
    let _ = writeln!(
        g,
        "        These are the common ones. All {} names of the icon set are accepted \
         (lower case, words joined by hyphens, such as chart-line or trash-can); a wrong name \
         comes back with the nearest names.",
        icons::icons().len()
    );
    g.push_str(LIMITS);
    g.push_str("\nDIAGNOSTIC CODES (what check returns; fix the first of each and check again)\n");
    let max = views_ir::MAX_PER_CODE;
    for (code, meaning) in views_ir::CODES {
        let _ = writeln!(g, "  {:<22} {meaning}", format!("`{code}`"));
    }
    let _ = writeln!(
        g,
        "  Past {max} of one code, a mistake made many times is listed once, ending \"(and N \
         more like it)\"; if still more, the first {} are listed and one more says \"and N \
         more like these\".",
        max - 1
    );
    if !examples.is_empty() {
        g.push_str("\nEXAMPLES\n");
        for (name, src) in examples {
            let _ = writeln!(g, "\n### {name}\n{}", src.trim_end());
        }
    }
    g
}

fn views_runtime_actions() -> &'static [(&'static str, &'static str, &'static str)] {
    views_runtime::ACTIONS
}

pub(crate) const RULES: &str = r#"WRITING A VIEW
A view is markup. Tags are components, attributes are props.
- The root is <View version="0.1">. Everything else goes inside it.
- name="text" is a literal. name={expression} is computed. A bare name means true.
- Text children may mix literal text and {expressions}: <Text>Total: {currency(local.sum)}</Text>.
  Write {'{'} and {'}'} for literal braces; &lt; &gt; &amp; also work.
- Inside <Text>, <Heading> and <Link>, style part of a sentence with the inline tags <Strong>,
  <Em>, <Underline>, <Strike>, <Mono> and <Link>. They nest and may hold {expressions}:
  <Text>Pay <Strong>{currency(local.due)}</Strong> by <Link to="doc:terms">the due date</Link>.</Text>
  They also work inside <Callout>, <List> (each item's text), a <Table>'s <Column>
  and a <Card>'s <Title>; <Button>, <Badge> and a <Stat>'s <Label> take all but <Link>.
  A prop is always plain text: title="a <Strong>b</Strong>" shows the characters.
  Line breaks and runs of spaces in text count as one space.
- <Code> content is literal: braces and tags inside it are shown as written.
- Expressions are JavaScript-like: + - * / % == != < <= > >= && || ! ?: ?? . [] calls,
  [lists], {records}, and functions such as x => x.price for map, filter and friends.
  They are pure: they compute values and change nothing.
- State has three scopes:
    local   per viewer, not saved. Start it with <View local={{ tab: "a" }}>.
    shared  saved with the view and identical for everyone who sees it. <View shared={{ count: 0 }}>.
    data    read-only data the host provides, e.g. data.sales. It may be empty if not granted.
  The read-only host scope says how the reader sees the view: host.locale ("de-CH"),
  host.language, host.dark, host.timeZone, host.textScale and host.reducedMotion.
  number, currency, percent, compact, formatDate, formatDateTime, relativeTime and plural
  already write in the reader's language and zone.
- query(name, args, into) and call(name, args) ask the host, which may take a moment. The
  actions after one run when the answer is there; if it fails they do not run. Show both
  states with request.NAME: <If when={request.orders.pending}><Spinner /></If> and
  <If when={request.orders.error}><Callout tone="danger">{request.orders.error}</Callout></If>.
- bind={local.x} or bind={shared.x} connects an input to state both ways. Inside <For>,
  bind={item.done} edits that item in its stored list.
- <For each={sortBy(local.rows, r => r.rank)} as="r" key={r.id}>: key keeps a row's state
  (typed text, a choice, an open section) with its item when a sorted or filtered list
  changes order. Without it a row's state stays at its place.
- Fields (TextField, TextArea, NumberInput, Select, DatePicker, TimePicker, MonthPicker,
  TagInput, ColorPicker, CodeInput) take description="help text",
  required (a mark after the label) and error={formula that gives the text}; null or ""
  means nothing is wrong. RadioGroup, Rating and SegmentedControl take the same three;
  Checkbox and Switch too, where required means it must be on.
- Pick one of a few options with <RadioGroup bind={local.plan} options={[{label: "Monthly",
  value: "m", description: "Cancel any time."}]} />; a row of stars with <Rating bind={local.stars} />.
  TextField type="password" hides what is typed, type="email" asks for an address,
  type="url" for a web address, type="tel" for a phone number, and type="search" leads with a
  search icon and a clear button.
- <Select multiple bind={local.days} options={[...]} /> picks several: the bound value is a
  list of the chosen values, and event in onChange is that list. For a long list use
  <Combobox bind={local.city} options={[...]} />: its dropdown has a search box. It takes
  multiple too, and empty="No match." for a search that finds nothing.
- <DatePicker range bind={local.days} /> picks a first and a last day and stores
  {start, end}; min="2027-03-01" and max bound the days. <TimePicker bind={local.at}
  step={15} /> stores text like "09:30" (declare a time to start from).
  <DatePicker time bind={local.send} /> picks a day and a time of day and stores text like
  "2027-03-14T09:30"; <MonthPicker bind={local.month} /> stores text like "2027-03". Both
  compare with < and >. Show them with formatDate(local.send, "MMM d"),
  formatTime(local.send, "h:mm a") and formatDate(local.month, "MMMM yyyy").
  <TagInput bind={local.labels} /> stores the list of short texts the reader types.
  <ColorPicker bind={local.color} colors={["blue", "green", "red"]} /> stores a palette
  name, ready for any color prop. <CodeInput bind={local.code} length={6}
  onComplete={...} /> takes a one-time code as text of digits; a Form wants all of them.
- Put fields in a <Form onSubmit={...}> with a <Button type="submit">. The form checks its
  fields before it submits: required, minLength={2} and maxLength={80} on text, min and max
  on a NumberInput, and an address in type="email". A field that breaks a rule says so under
  it after the first try, so no flag in state is needed. Write any other rule as a formula:
  error={local.end < local.start ? "Ends before it starts." : null} also stops the submit.
  <Button type="reset"> puts fields bound to local state back to their declared values.
  <Field label="Size" error={...}> puts a label, help and error around a group of
  controls that make one value; its error stops a Form's submit too.
  Inside a Form, formulas read form.valid, form.dirty and form.errors (the lines of the
  fields that would stop a submit): <Button type="submit" disabled={!form.dirty}>.
  Outside a Form nothing is checked; use isEmail(text) in an error formula there. A Dialog
  or Popover inside a Form is not part of it: give a dialog its own Form.
- Event props (onClick, onChange, onSubmit) take actions: onClick={set(local.n, local.n + 1); toggle(local.open)}.
  In onChange and onSubmit the value is `event`. onSubmit runs on Enter in a TextField or
  NumberInput, and on Ctrl+Enter or Cmd+Enter in a TextArea.
- <View onKey={...} keys={["ctrl+k", "escape"]}> runs when the reader presses one of those
  keys; `event` is the key's name. Write modifiers ctrl, alt, shift and meta before the key,
  joined by +; a character that is no letter is written as Shift makes it type, "?" or
  "ctrl+?", never "shift+/". With alt write the key, "alt+/", not what Option types ("÷").
  Without keys every key but one that types runs it. onFocus and onBlur on a
  TextField, TextArea or NumberInput get its value as `event`. onHover on a Card, Row, Col
  or Button gets true when the pointer comes over it and false when it leaves; it follows the
  onLoad rule below.
- today() is the reader's date and now() is seconds since 1970; both come from the host and
  are null without its clock. Show them with formatDate(today()) and formatTime(now(), "h:mm a");
  duration(seconds) gives 4:05. A value that uses them is fresh in every frame, and a
  <Timer every={1} onTick={...} /> makes frames happen: use one for a clock, a countdown or
  to query again. Timer actions follow the onLoad rule below.
- <View onLoad={query("orders", local.rows)}> runs once when the view is first shown. Nobody
  has pressed anything then, so call() and open() do not run there unless a confirm() comes
  before them.
- Use only catalog components, props, tones, palette colors, icons and class utilities.
  Colors, sizes, radii and durations come from tokens; raw values like #ff0000 or p-[13px] are rejected.
- There is no network, no file access and no script. Images and data come only from the host;
  a view cannot name a URL.
- <For each={...}> repeats over a list. range(n) repeats a count; keys(r) and values(r) walk a
  record's fields. A record, a number or a text in each repeats nothing and is reported.
- Several screens: let the reader pick with <Tabs>, or keep the screen in state and show it
  with a chain: <If when={local.page == "list"}>...</If><Else when={local.page == "edit"}>
  ...</Else><Else>...</Else>, with buttons such as onClick={set(local.page, "edit")}. Keep
  what a screen's fields hold in bound state, so it is still there when the reader comes back.
- A Table draws at most the list limit of rows and says so under it; page longer data with
  pageSize, or show it in a grid the host draws, through a <Slot>.
- Keep views small and readable. Prefer Card, Stat, Table and Chart over hand-built layouts.
"#;

pub(crate) const LIMITS: &str = r#"
LIMITS (a view that exceeds them is cut, not rejected)
  2000 nodes, 32 levels of nesting, 256 KB of source, 16 KB per text, 500 list items,
  100000 steps per expression, 10000 elements and 50 ms of rendering per frame.
"#;

/// What a tier adds to the guide: nothing for the base tier; for the conversation tier, its
/// agent components and the rule that no view draws a gate. A host that gives the short guide
/// appends this to it.
pub fn tier_guide(tier: Tier) -> String {
    let added = crate::added(tier);
    if added.is_empty() {
        return String::new();
    }
    let mut g = String::new();
    let _ = writeln!(
        g,
        "\n## {} tier: agent components (only in a view written here)",
        tier.name()
    );
    for c in added {
        entry(&mut g, c);
    }
    let _ = writeln!(
        g,
        "\nNo view draws a gate: nothing that approves, permits or confirms for the reader \
         ({}, or any tag about approval, permission or consent). If an action needs consent, \
         the app asks. Something to keep or work on over several turns is a view; a one-off \
         answer is words.",
        GATES.join(", ")
    );
    g
}

/// One component's entry: its line, its props and its example.
fn entry(g: &mut String, c: &Component) {
    let kids = match c.children {
        Children::None => "no children".to_string(),
        Children::Text => "text children".to_string(),
        Children::Inline => "text and inline tags".to_string(),
        Children::Styled => "text and inline tags except Link".to_string(),
        Children::Any => "any children".to_string(),
        Children::Only(t) => format!("children: {}", t.join(", ")),
    };
    let inside = c
        .parent
        .map(|p| format!(", only inside <{p}>"))
        .unwrap_or_default();
    let _ = writeln!(
        g,
        "\n<{}>  {}  [role {}; {kids}{inside}]",
        c.tag, c.doc, c.role
    );
    for p in c.props {
        let req = if p.required { " (required)" } else { "" };
        let lit = if p.literal_only { " literal only." } else { "" };
        let _ = writeln!(
            g,
            "  {:<12} {}{req}. {}{lit}",
            p.name,
            p.ty.describe(),
            p.doc
        );
    }
    let _ = writeln!(g, "  e.g. {}", c.example);
}
