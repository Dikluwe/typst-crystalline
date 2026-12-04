#!/usr/bin/env python3
"""Catalog of the diagnostic texts emitted by L1, against the pinned vanilla.

Phase 1 of the domain-contracts plan
(00_nucleo/diagnostics/domain-contracts-l1-plan-2026-12-01.pt-BR.md).

For every non-test Rust file of 01_core/src, the tool finds the calls that build
diagnostics, reads the message arguments with balanced parentheses and Rust
string syntax, and classifies each message:

  reference   the text exists in the vanilla sources (literal or format template)
  cast        a cast message the vanilla generates (`expected T, U, or V[, found W]`)
  invented    a literal or template found in neither
  dynamic     the message is not a literal or a format template (cannot be judged)

Usage: message_catalog.py [--json OUT] [--sample N --seed S] [--gate]

  --gate  exit 1 when any non-test L1 file passes a string literal or a
          `format!` template as a diagnostic message or hint (ADR-0133 section 4),
          the syntax layer included, or when non-test L3/L4 code passes one to
          `Message::external` (text of the compiler's own needs a key; `External`
          is for text from outside the compiler), or when text travels outside
          the `Message` channel (final batch D: `FileError::Other(<literal>)`,
          `exit_argument_error(<literal>)`, `write_stderr("error: ...")` and
          `#[error("...")]` in any non-test file of L1-L4). CI runs it through
          lab/tools/ci/check_message_keys.py.
"""

import argparse
import json
import os
import random
import re
import sys

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
L1 = os.path.join(REPO, "01_core", "src")
# L3 and L4 build diagnostics too (export, pipeline, CLI); their own text is
# keyed like L1's (ADR-0133 section 5). `External` stays for text that comes
# from outside the compiler.
OUTER = [
    os.path.join(REPO, "02_shell", "src"),
    os.path.join(REPO, "03_infra", "src"),
    os.path.join(REPO, "04_wiring", "src"),
]
EXTERNAL_RE = re.compile(r"\bMessage::external\s*\(")
VANILLA = os.path.join(REPO, "lab", "typst-original", "crates")

# User-facing text that travels outside the `Message` channel (final batch D):
# the text of an error, warning or hint passed to one of these as a literal or
# a `format!` template needs a key. `write_stderr` only counts when the text
# is an `error:`/`warning:` line (blank lines and progress lines are not
# messages); `#[error("...")]` is a `thiserror` display text.
SURFACE_CALLS = [
    (re.compile(r"\bFileError::Other\s*\("), "FileError::Other", False),
    (re.compile(r"\bexit_argument_error\s*\("), "exit_argument_error", False),
    (re.compile(r"\bwrite_stderr\s*\("), "write_stderr", True),
]
THISERROR_RE = re.compile(r"#\[error\(\s*\"")
REPORT_LINE_RE = re.compile(r"^\s*(error|warning):")

# Calls that build diagnostics and which arguments carry message text.
# `None` means: every argument that is a literal or a format template.
CALLS = {
    "SourceDiagnostic::error": [1],
    "SourceDiagnostic::warning": [1],
    "with_hint": [0],
    "warn_note": [1, 2],
    "warn_note2": [1, 2, 3],
    "warn_at": None,
    "err": None,
    "fail": None,
    # The syntax layer (lexer, parser, syntax tree) builds its errors as
    # `SyntaxError` values and hints; ADR-0133 keys them like any diagnostic.
    # `expected(thing)` and `expected_at(m, thing)` are not listed: `thing` is a
    # type-name argument of the key `ExpectedThing`, not a message.
    "SyntaxError::new": [0],
    "SyntaxError::with_kind": [0],
    "convert_to_error": [0],
    "wrap_error": [1],
    "hint": [0],
    "error": [0],
    "error_with_kind": [0],
}
CALL_RE = re.compile(
    r"(SourceDiagnostic::(?:error|warning)|SyntaxError::(?:new|with_kind)"
    r"|\.with_hint|\.warn_note2?|\.warn_at|\.convert_to_error|\.wrap_error"
    r"|\.hint|\.error_with_kind|\.error|\berr|\bfail)\s*\("
)
FORMAT_RE = re.compile(r"^(?:format|eco_format|ecow::eco_format)!\s*\(")
TYPE_NAMES = {
    "none", "auto", "boolean", "integer", "float", "decimal", "length", "angle",
    "ratio", "relative length", "fraction", "color", "gradient", "tiling",
    "symbol", "version", "bytes", "label", "datetime", "duration", "content",
    "string", "regex", "array", "dictionary", "function", "arguments", "type",
    "module", "selector", "location", "counter", "state", "stroke", "alignment",
    "direction", "path", "plugin", "relative", "styles",
}


def strip_tests(text):
    """Drop `#[cfg(test)]` items: the module or function that follows."""
    out = []
    i = 0
    while True:
        j = text.find("#[cfg(test)]", i)
        if j < 0:
            out.append(text[i:])
            break
        out.append(text[i:j])
        k = text.find("{", j)
        semi = text.find(";", j)
        # An attribute on an enum variant or a match arm ends at its comma.
        comma = text.find(",", j)
        if 0 <= comma and (k < 0 or comma < k) and (semi < 0 or comma < semi):
            i = comma + 1
            continue
        if k < 0 or (0 <= semi < k):
            i = semi + 1 if semi >= 0 else len(text)
            continue
        end = match_brace(text, k)
        i = end + 1
    return "".join(out)


def skip_string(text, i):
    """Index after the string or char literal starting at `i`, or None."""
    if text.startswith("r#", i) or text.startswith('r"', i):
        j = i + 1
        hashes = 0
        while text[j] == "#":
            hashes += 1
            j += 1
        if text[j] != '"':
            return None
        close = '"' + "#" * hashes
        end = text.find(close, j + 1)
        return end + len(close)
    if text[i] == '"' or text.startswith('b"', i):
        j = i + (2 if text[i] == "b" else 1)
        while j < len(text):
            if text[j] == "\\":
                j += 2
                continue
            if text[j] == '"':
                return j + 1
            j += 1
        return len(text)
    if text[i] == "'":
        m = re.match(r"'(\\.|[^\\'])'|'\\u\{[0-9a-fA-F]+\}'", text[i:])
        if m:
            return i + m.end()
    return None


def match_brace(text, i, open_c="{", close_c="}"):
    depth = 0
    j = i
    while j < len(text):
        c = text[j]
        if c in "\"'rb":
            end = skip_string(text, j)
            if end:
                j = end
                continue
        if text.startswith("//", j):
            j = text.find("\n", j)
            if j < 0:
                return len(text)
            continue
        if c == open_c:
            depth += 1
        elif c == close_c:
            depth -= 1
            if depth == 0:
                return j
        j += 1
    return len(text)


def split_args(text, start):
    """Arguments of the call whose `(` is at `start`; returns (args, end)."""
    args = []
    depth = 0
    cur = start + 1
    j = start
    while j < len(text):
        c = text[j]
        if c in "\"'rb":
            end = skip_string(text, j)
            if end:
                j = end
                continue
        if text.startswith("//", j):
            j = text.find("\n", j)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                args.append(text[cur:j].strip())
                return [a for a in args if a], j
        elif c == "," and depth == 1:
            args.append(text[cur:j].strip())
            cur = j + 1
        j += 1
    return args, len(text)


def unescape(body, raw):
    if raw:
        return body
    body = re.sub(r"\\\n\s*", "", body)  # line continuation
    out = []
    i = 0
    while i < len(body):
        c = body[i]
        if c == "\\" and i + 1 < len(body):
            n = body[i + 1]
            if n == "n":
                out.append("\n")
            elif n == "t":
                out.append("\t")
            elif n == "u":
                m = re.match(r"\\u\{([0-9a-fA-F]+)\}", body[i:])
                if m:
                    out.append(chr(int(m.group(1), 16)))
                    i += m.end()
                    continue
            else:
                out.append(n)
            i += 2
            continue
        out.append(c)
        i += 1
    return "".join(out)


def literal_value(expr):
    """The text of a string literal expression, possibly `.into()` etc."""
    expr = expr.strip()
    expr = re.sub(r"\.(?:into|to_string|to_owned)\(\)$", "", expr)
    m = re.match(r'^(?:String::from|EcoString::from)\((.*)\)$', expr, re.S)
    if m:
        expr = m.group(1).strip()
    m = re.match(r'^r(#*)"(.*)"\1$', expr, re.S)
    if m:
        return unescape(m.group(2), True)
    m = re.match(r'^"((?:[^"\\]|\\.)*)"$', expr, re.S)
    if m:
        return unescape(m.group(1), False)
    return None


def message_of(expr):
    """('literal'|'template', text) or ('dynamic', expr)."""
    lit = literal_value(expr)
    if lit is not None:
        return "literal", lit
    e = expr.strip()
    e = re.sub(r"\.(?:into|to_string|to_owned)\(\)$", "", e)
    if FORMAT_RE.match(e):
        start = e.index("(")
        args, _ = split_args(e, start)
        if args:
            lit = literal_value(args[0])
            if lit is not None:
                return "template", lit
    return "dynamic", expr


def normalize(text):
    """Placeholders become \\x00; whitespace collapses."""
    text = text.replace("{{", "\x01").replace("}}", "\x02")
    text = re.sub(r"\{[^{}]*\}", "\x00", text)
    text = text.replace("\x01", "{").replace("\x02", "}")
    return re.sub(r"\s+", " ", text).strip()


def vanilla_catalog():
    """Every string literal of the vanilla crates' sources, normalized."""
    texts = set()
    for root, dirs, files in os.walk(VANILLA):
        dirs[:] = [d for d in dirs if d not in ("tests", "benches", "target")]
        for f in files:
            if not f.endswith(".rs"):
                continue
            src = strip_tests(open(os.path.join(root, f), errors="ignore").read())
            i = 0
            while i < len(src):
                c = src[i]
                if c in "\"r":
                    end = skip_string(src, i)
                    if end:
                        lit = literal_value(src[i:end])
                        if lit:
                            t = normalize(lit)
                            if re.search(r"[a-z]{2}", t):
                                texts.add(t)
                        i = end
                        continue
                if src.startswith("//", i):
                    nl = src.find("\n", i)
                    i = len(src) if nl < 0 else nl
                    continue
                i += 1
    return texts


def specific(template):
    """A template with holes counts only when its fixed text says something:
    at least 10 letters outside the holes. `expected {}` or `{} and {}` would
    otherwise accept almost any message; casts are judged by `cast_message`."""
    fixed = template.replace("\x00", "")
    return len(re.findall(r"[A-Za-z]", fixed)) >= 10


def matcher(catalog):
    exact = set(catalog)
    with_holes = []
    for v in catalog:
        if "\x00" in v and specific(v):
            parts = [re.escape(p) for p in v.split("\x00")]
            with_holes.append(re.compile("^" + "(.*)".join(parts) + "$"))

    def known(text):
        if text in exact:
            return True
        # The vanilla builds `expected …` from cast metadata: those texts are
        # judged by `cast_message`, never by the open `expected {}` templates.
        if text.startswith("expected "):
            return False
        probe = text.replace("\x00", "X")
        return any(rx.match(probe) for rx in with_holes)

    return known


CAST_RE = re.compile(r"^expected (.+?)(?:, found \x00)?$")


def cast_message(text):
    m = CAST_RE.match(text)
    if not m:
        return False
    items = re.split(r", or |, | or ", m.group(1))
    def ok(item):
        item = item.strip()
        return (item in TYPE_NAMES or item == "\x00"
                or re.fullmatch(r'"[^"]*"|`[^`]*`', item) is not None)
    return all(ok(item) for item in items if item)


def scan_l1(base=L1):
    found = []
    for root, dirs, files in os.walk(base):
        dirs[:] = [d for d in dirs if d != "tests"]
        for f in files:
            if not f.endswith(".rs") or f.endswith("tests.rs") or f == "tests.rs":
                continue
            path = os.path.join(root, f)
            with open(path) as handle:
                src = strip_tests(handle.read())
            for m in CALL_RE.finditer(src):
                name = m.group(1).lstrip(".")
                name = "err" if name == "err" else name
                key = name if name in CALLS else name
                args, _ = split_args(src, m.end() - 1)
                wanted = CALLS.get(key)
                indices = wanted if wanted is not None else range(len(args))
                line = src.count("\n", 0, m.start()) + 1
                for idx in indices:
                    if idx >= len(args):
                        continue
                    kind, text = message_of(args[idx])
                    if wanted is None and kind == "dynamic":
                        continue
                    # An empty literal is the "no hint" convention, not a message.
                    if kind != "dynamic" and not text.strip():
                        continue
                    found.append({
                        "owner": os.path.relpath(path, base),
                        "line": line,
                        "call": key,
                        "kind": kind,
                        "text": text if kind == "dynamic" else normalize(text),
                    })
    return found


def scan_external(bases):
    """Non-test sites of L3/L4 that pass a literal or a `format!` template to
    `Message::external`: the compiler's own text, which needs a key. A call with
    a variable is not flagged; the reviewer judges it."""
    found = []
    for base in bases:
        for root, dirs, files in os.walk(base):
            dirs[:] = [d for d in dirs if d != "tests"]
            for f in files:
                if not f.endswith(".rs") or f.endswith("tests.rs"):
                    continue
                path = os.path.join(root, f)
                with open(path) as handle:
                    src = strip_tests(handle.read())
                for m in EXTERNAL_RE.finditer(src):
                    args, _ = split_args(src, m.end() - 1)
                    if not args:
                        continue
                    kind, text = message_of(args[0])
                    if kind == "dynamic" or not text.strip():
                        continue
                    found.append({
                        "owner": os.path.relpath(path, REPO),
                        "line": src.count("\n", 0, m.start()) + 1,
                        "call": "Message::external",
                        "kind": kind,
                        "text": normalize(text),
                    })
    return found


def scan_surfaces(bases):
    """Non-test sites outside the `Message` channel that carry the compiler's
    own text: `FileError::Other(<literal>)`, `exit_argument_error(<literal>)`,
    `write_stderr("error: ...")` and `#[error("...")]`."""
    found = []
    for base in bases:
        for root, dirs, files in os.walk(base):
            dirs[:] = [d for d in dirs if d != "tests"]
            for f in files:
                if not f.endswith(".rs") or f.endswith("tests.rs") or f.endswith("_tests.rs"):
                    continue
                path = os.path.join(root, f)
                with open(path) as handle:
                    src = strip_tests(handle.read())
                for m in THISERROR_RE.finditer(src):
                    found.append({
                        "owner": os.path.relpath(path, REPO),
                        "line": src.count("\n", 0, m.start()) + 1,
                        "call": "#[error]",
                        "kind": "literal",
                        "text": "thiserror display text",
                    })
                for regex, name, only_report_lines in SURFACE_CALLS:
                    for m in regex.finditer(src):
                        args, _ = split_args(src, m.end() - 1)
                        if not args:
                            continue
                        expr = args[0].strip()
                        if expr.startswith("&"):
                            expr = expr[1:].strip()
                        kind, text = message_of(expr)
                        if kind == "dynamic" or not text.strip():
                            continue
                        if only_report_lines and not REPORT_LINE_RE.match(text):
                            continue
                        found.append({
                            "owner": os.path.relpath(path, REPO),
                            "line": src.count("\n", 0, m.start()) + 1,
                            "call": name,
                            "kind": kind,
                            "text": normalize(text),
                        })
    return found


PORTUGUESE = re.compile(r"[ãõçáéíóúâêô]|\b(não|recebeu|espera|esperava|requer|exige|deve|inválid|suporta|argumento|nomeado|passo)\b", re.I)


def classify(found, known):
    for item in found:
        if item["kind"] == "dynamic":
            item["class"] = "dynamic"
        elif item["kind"] == "template" and not specific(item["text"]):
            # Mostly holes (`{}, found {}` after a constant): not judgeable.
            item["class"] = "dynamic"
        elif known(item["text"]):
            item["class"] = "reference"
        elif cast_message(item["text"]):
            item["class"] = "cast"
        else:
            item["class"] = "invented"
        item["portuguese"] = bool(PORTUGUESE.search(item["text"])) if item["kind"] != "dynamic" else False
    return found


KEY_LIST = os.path.join(L1, "entities", "source_result.rs")
KEY_USE_RE = re.compile(r"MessageKey::([A-Z]\w*)")


def orphan_keys(key_list=KEY_LIST, bases=None):
    """Keys declared in `message_keys!` that no non-test code of L1-L4 names.
    A key without a producer is dead catalog text."""
    if bases is None:
        bases = [L1] + OUTER
    with open(key_list) as handle:
        block = re.search(r"message_keys!\s*\{(.*?)\n\}", handle.read(), re.S)
    declared = re.findall(r"^\s*([A-Z]\w*),", block.group(1), re.M) if block else []
    used = set()
    for base in bases:
        for root, dirs, files in os.walk(base):
            dirs[:] = [d for d in dirs if d != "tests"]
            for f in files:
                if not f.endswith(".rs") or f.endswith("tests.rs"):
                    continue
                with open(os.path.join(root, f), errors="ignore") as handle:
                    used.update(KEY_USE_RE.findall(strip_tests(handle.read())))
    return [k for k in declared if k not in used]


def gate(base=L1, out=sys.stdout, outer=None):
    """ADR-0133 section 4: 0 when no L1 site passes text as a message and no
    L3/L4 site passes the compiler's own text to `Message::external`, and no
    site outside the `Message` channel carries the compiler's own text
    (`FileError::Other`, `exit_argument_error`, `write_stderr("error: ...")`,
    `#[error("...")]`), else 1.
    `outer` lists the L3/L4 directories (the repository's by default, none when
    `base` is not the repository's L1)."""
    if outer is None:
        outer = OUTER if base == L1 else []
    sites = [f for f in scan_l1(base) if f["kind"] in ("literal", "template")]
    sites += scan_external(outer)
    sites += scan_surfaces([base] + list(outer))
    for f in sites:
        print(f'{f["owner"]}:{f["line"]}\t{f["call"]}\t{f["kind"]}\t{f["text"]!r}', file=out)
    orphans = orphan_keys() if base == L1 else []
    for key in orphans:
        print(f"source_result.rs\tmessage_keys!\torphan\t{key!r}", file=out)
    if sites or orphans:
        print(
            f"message gate: {len(sites)} site(s) pass text instead of a key, "
            f"{len(orphans)} key(s) have no producer",
            file=out,
        )
        return 1
    print("message gate: ok (no literal or template message in L1, L3 or L4)", file=out)
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json")
    ap.add_argument("--sample", type=int, default=0)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--class", dest="cls", default="invented")
    ap.add_argument("--gate", action="store_true")
    a = ap.parse_args()
    if a.gate:
        return gate()
    catalog = vanilla_catalog()
    found = classify(scan_l1(), matcher(catalog))
    if a.json:
        json.dump({"vanilla_texts": len(catalog), "messages": found},
                  open(a.json, "w"), ensure_ascii=False, indent=1)
    if a.sample:
        pool = [f for f in found if f["class"] == a.cls]
        random.seed(a.seed)
        for f in random.sample(pool, min(a.sample, len(pool))):
            print(f'{f["owner"]}:{f["line"]}\t{f["text"]!r}')
        return
    counts = {}
    for f in found:
        counts[f["class"]] = counts.get(f["class"], 0) + 1
    print("vanilla texts", len(catalog))
    print("messages", len(found), counts,
          "portuguese", sum(f["portuguese"] for f in found))
    owners = {f["owner"] for f in found}
    bad = {f["owner"] for f in found if f["class"] == "invented"}
    print("owners", len(owners), "with invented", len(bad))


if __name__ == "__main__":
    sys.exit(main())
