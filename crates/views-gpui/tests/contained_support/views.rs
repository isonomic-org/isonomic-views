// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The views `contained.rs` opens.

pub const SRC: &str = r#"<View version="0.1" local={{ p: false, d: false, pick: "a", many: [], one: null, picked: "", inner: "x", dsel: "a", keys: 0 }} onKey={set(local.keys, local.keys + 1)}>
  <Col gap="2">
    <Row justify="between">
      <Menu label="Actions">
        <MenuItem label="First action of the menu" onClick={set(local.picked, "first")} />
        <MenuItem label="Second action of the menu" onClick={set(local.picked, "second")} />
        <MenuItem label="Third action of the menu" onClick={set(local.picked, "third")} />
      </Menu>
      <Tooltip text="A tooltip whose words run on for a good while past the edge"><Button>Info</Button></Tooltip>
    </Row>
    <Select bind={local.pick} options={["a", "b", "c", "d", "e", "f", "g", "h"]} />
    <Row justify="end">
      <Popover label="Details" bind={local.p}>
        <Text>A popover body with a few words in it.</Text>
        <Select bind={local.inner} options={["x", "y", "z"]} />
      </Popover>
    </Row>
    <Row gap="2">
      <Button onClick={confirm("Delete the draft?")}>Ask</Button>
      <Button onClick={notify("Saved the draft to the shared folder")}>Tell</Button>
    </Row>
    <Select multiple bind={local.many} options={["one", "two", "three", "four"]} />
    <Combobox bind={local.one} options={["north", "south", "east", "west"]} />
    <Dialog bind={local.d} title="A dialog">
      <Text>Its body.</Text>
      <Select bind={local.dsel} options={["a", "b", "c"]} />
    </Dialog>
  </Col>
</View>"#;

pub const FIELDS: &str = r#"<View version="0.1" local={{ name: "", d: null, dt: null, t: "" }}>
  <Col gap="2">
    <TextField bind={local.name} />
    <DatePicker bind={local.d} />
    <DatePicker bind={local.dt} time />
    <TimePicker bind={local.t} />
  </Col>
</View>"#;

pub const CHART: &str = r#"<View version="0.1" local={{ rows: [{m: "Jan", v: 3}, {m: "Feb", v: 5}, {m: "Mar", v: 4}] }}>
  <Col gap="2">
    <Chart type="bar" label="Sales" data={local.rows} x="m" y={["v"]} height="sm" />
    <For each={range(0, 30)} as="i"><Text>Line {i}</Text></For>
  </Col>
</View>"#;

pub const MOVING: &str = r#"<View version="0.1" local={{ p: false, more: false }}>
  <Col gap="2">
    <If when={local.more}><Text>One more line</Text><Text>And another</Text><Text>And a third</Text></If>
    <Popover label="Details" bind={local.p}><Text>A popover body.</Text></Popover>
  </Col>
</View>"#;

pub const NESTED: &str = r#"<View version="0.1" local={{ d1: false, d2: false, s: "a" }}>
  <Dialog bind={local.d1} title="Outer">
    <Select bind={local.s} options={["a", "b"]} />
  </Dialog>
  <Dialog bind={local.d2} title="Inner"><Text>On top.</Text></Dialog>
</View>"#;

pub const TALL: &str = r#"<View version="0.1" local={{ d: false }}>
  <Dialog bind={local.d} title="A long dialog">
    <For each={range(0, 40)} as="i"><Text>Line {i} of the dialog</Text></For>
  </Dialog>
</View>"#;

pub const WORDS: &str = r#"<View version="0.1" local={{ name: "some words in a field" }}>
  <Col gap="2">
    <TextField bind={local.name} />
    <Text>Plain words a reader could select by holding a finger on them</Text>
  </Col>
</View>"#;

pub const TAPS: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Button onClick={set(local.n, local.n + 1)}>Tap</Button>
</View>"#;
