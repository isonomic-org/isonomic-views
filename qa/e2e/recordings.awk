# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Cross-check the runner's independent counts before encoding any case.
BEGIN { FS = "\t" }
{ sub(/\r$/, "") }
FILENAME == ARGV[1] {
    if ($1 == "selected") {
        if (++plans != 1 || NF != 2 || $2 !~ /^[0-9]+$/) exit 1
        selected = $2
    }
    if ($1 == "attempted") {
        if (NF != 3 || $2 in steps || $3 !~ /^[1-9][0-9]*$/) exit 1
        steps[$2] = $3
        attempts++
    }
    next
}
FNR == 1 {
    if ($0 != "case\tresult\tissue\tnote") exit 1
    header = 1
    next
}
{
    if (NF != 4 || seen[$1]++) exit 1
    if ($2 == "ignored") next
    if (!($1 in steps) || $2 !~ /^(ok|known|FAILED)$/) exit 1
    print $1 "\t" steps[$1]
    rows++
}
END {
    if (!header || !plans || attempts+0 != selected || rows+0 != selected) exit 1
}
