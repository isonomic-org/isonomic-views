// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Components drawn over the window instead of in the flow of the view.

use super::layout_text::{SIZE3, p};
use crate::{Category as C, Children, Component, Prop, Type::*};

const VARIANT: Prop = p(
    "variant",
    Enum(&["primary", "secondary", "outline", "ghost", "danger"]),
    "Look of the button (default secondary).",
);
const ALIGN: Prop = p(
    "align",
    Enum(&["start", "end"]),
    "Which edge of the button it lines up with (default start).",
);

pub const DIALOG: Component = Component {
    tag: "Dialog",
    category: C::Layout,
    role: "dialog",
    children: Children::Any,
    parent: None,
    doc: "A modal dialog over the window, open while its bound value is true. It takes no \
          room in the view. Closing it sets the value to false. Put it beside the content \
          that opens it, not inside another Dialog.",
    props: &[
        p(
            "bind",
            Bind("boolean"),
            "Whether the dialog is open; set it to open and close the dialog.",
        )
        .required(),
        p("title", Text, "Heading of the dialog."),
        p("description", Text, "Muted line under the title."),
        p("size", SIZE3, "Width. Default md."),
        p(
            "dismissible",
            Bool,
            "Whether the reader can close it with its close button, Escape or a press \
             outside. Default true.",
        ),
        p(
            "onClose",
            Action,
            "Runs after the reader closes the dialog.",
        ),
    ],
    example: "<Dialog bind={local.adding} title=\"Add a row\"><TextField bind={local.name} label=\"Name\" /><Button onClick={set(local.adding, false)}>Done</Button></Dialog>",
};

pub const DIALOG_FOOTER: Component = Component {
    tag: "DialogFooter",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: Some("Dialog"),
    doc: "The foot of a Dialog: its children (most often its buttons) stay at the bottom, \
          lined up at the end, while the content above them scrolls.",
    props: &[],
    example: "<DialogFooter><Button variant=\"ghost\" onClick={set(local.adding, false)}>Cancel</Button><Button variant=\"primary\" onClick={set(local.adding, false)}>Add</Button></DialogFooter>",
};

pub const POPOVER: Component = Component {
    tag: "Popover",
    category: C::Layout,
    role: "dialog",
    children: Children::Any,
    parent: None,
    doc: "A button that opens a small panel of content beside itself. A press outside or \
          Escape closes it. Use it for a few fields or details; use Dialog when the reader \
          must answer before going on.",
    props: &[
        p("label", Text, "Text of the button.").required(),
        p("icon", Icon, "Leading icon of the button."),
        VARIANT,
        p("size", SIZE3, "Size of the button."),
        p("disabled", Bool, "Whether the button is disabled."),
        p("width", SIZE3, "Width of the panel. Default md."),
        ALIGN,
        p(
            "bind",
            Bind("boolean"),
            "Whether the panel is open. Optional: bind it to open or close the panel from \
             an action.",
        ),
    ],
    example: "<Popover label=\"Filters\" icon=\"filter\"><Checkbox bind={local.open} label=\"Open only\" /></Popover>",
};

pub const MENU: Component = Component {
    tag: "Menu",
    category: C::Input,
    role: "menu",
    children: Children::Only(&[
        "MenuItem",
        "MenuRadio",
        "MenuGroup",
        "Menu",
        "Divider",
        "If",
        "Else",
        "For",
    ]),
    parent: None,
    doc: "A button that opens a menu of actions. Choosing an item runs its actions and \
          closes the menu. A Divider between items draws a line; a MenuGroup gathers items \
          under a heading. A Menu inside a Menu is a submenu: a row with its label that opens its own items (at most 3 menus deep).",
    props: &[
        p("label", Text, "Text of the button.").required(),
        p("icon", Icon, "Leading icon of the button."),
        VARIANT,
        p("size", SIZE3, "Size of the button."),
        p("disabled", Bool, "Whether the button is disabled."),
        ALIGN,
    ],
    example: "<Menu label=\"Actions\"><MenuItem label=\"Rename\" onClick={set(local.renaming, true)} /><Divider /><MenuItem label=\"Delete\" tone=\"danger\" onClick={confirm(\"Delete it?\"); call(\"delete\")} /></Menu>",
};

pub const MENU_ITEM: Component = Component {
    tag: "MenuItem",
    category: C::Input,
    role: "menuitem",
    children: Children::None,
    parent: Some("Menu"),
    doc: "One action in a Menu. It may stand inside If or For in the Menu.",
    props: &[
        p("label", Text, "Text of the item.").required(),
        p("icon", Icon, "Leading icon."),
        p(
            "tone",
            Enum(&["default", "danger"]),
            "danger marks an action that destroys something.",
        ),
        p("checked", Bool, "Show a check mark beside the item."),
        p("disabled", Bool, "Whether the item can be chosen."),
        p(
            "shortcut",
            Text,
            "A key hint drawn at the end of the item, written as onKey keys are (ctrl+s, \
             meta+shift+z). A hint only: bind the key with onKey on the View.",
        ),
        p("onClick", Action, "Actions to run when the item is chosen."),
    ],
    example: "<MenuItem label=\"Rename\" icon=\"edit\" onClick={set(local.renaming, true)} />",
};

pub const MENU_RADIO: Component = Component {
    tag: "MenuRadio",
    category: C::Input,
    role: "group",
    children: Children::None,
    parent: Some("Menu"),
    doc: "A set of items in a Menu of which one is chosen: one item per option, the bound \
          one checked. Choosing an item writes its value and closes the menu.",
    props: &[
        p("bind", Bind("any"), "The chosen value.").required(),
        p(
            "options",
            List,
            "The choices: texts, or records with label and value.",
        )
        .required(),
        p("disabled", Bool, "Whether its items can be chosen."),
        p(
            "onChange",
            Action,
            "Runs after the reader chooses another item; event is the new value.",
        ),
    ],
    example: "<MenuRadio bind={local.sort} options={[\"Name\", \"Date\", \"Size\"]} />",
};

pub const MENU_GROUP: Component = Component {
    tag: "MenuGroup",
    category: C::Input,
    role: "group",
    children: Children::Only(&[
        "MenuItem",
        "MenuRadio",
        "Menu",
        "Divider",
        "If",
        "Else",
        "For",
    ]),
    parent: Some("Menu"),
    doc: "Items of a Menu or ContextMenu gathered under a heading: the label is drawn above \
          them, cannot be chosen, and names the group for assistive technology.",
    props: &[p("label", Text, "The heading of the group.").required()],
    example: "<MenuGroup label=\"Sort by\"><MenuRadio bind={local.sort} options={[\"Name\", \"Date\"]} /></MenuGroup>",
};

pub const CONTEXT_MENU: Component = Component {
    tag: "ContextMenu",
    category: C::Input,
    role: "menu",
    children: Children::Any,
    parent: None,
    doc: "Content with a menu that opens at the pointer when the reader presses it with the \
          right button. Its MenuItem, MenuRadio, MenuGroup, Menu (a submenu) and Divider \
          children are the menu; every other child is the content. The menu has no visible button, so \
          offer the same actions another way too.",
    props: &[],
    example: "<ContextMenu><Text>Report.pdf</Text><MenuItem label=\"Rename\" onClick={set(local.renaming, true)} /><MenuItem label=\"Delete\" tone=\"danger\" onClick={call(\"delete\")} /></ContextMenu>",
};
