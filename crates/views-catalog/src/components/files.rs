// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Files the reader chooses through the host.

use super::layout_text::{
    DESCRIPTION, DISABLED, ERROR, LABEL, ON_CHANGE, OPTIONAL, READ_ONLY, REQUIRED, p,
};
use crate::{Category as C, Children, Component, Type::*};

pub const FILE_INPUT: Component = Component {
    tag: "FileInput",
    category: C::Input,
    role: "button",
    children: Children::None,
    parent: None,
    doc: "Asks the host for files, or takes dropped ones; stores `{name, size, type, asset}`, never a path.",
    props: &[
        p(
            "bind",
            Bind("record, or list with multiple"),
            "The file; with `multiple`, a list.",
        ),
        LABEL,
        DESCRIPTION,
        p("accept", Text, "Types taken: .pdf, text/csv, image/*."),
        p("maxSize", Number, "Largest file, in bytes."),
        p("multiple", Bool, "Up to 20 files."),
        REQUIRED,
        OPTIONAL,
        ERROR,
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<FileInput bind={local.report} label=\"Attach the report\" accept=\".pdf,.csv\" maxSize={5000000} />",
};
