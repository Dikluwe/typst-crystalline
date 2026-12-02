import io
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'contracts'))
import message_catalog  # noqa: E402


class MessageKeyGateTests(unittest.TestCase):
    def run_gate(self, source: str) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / 'unit.rs').write_text(source)
            out = io.StringIO()
            return message_catalog.gate(tmp, out), out.getvalue()

    def test_keyed_sites_pass(self):
        code, _ = self.run_gate(
            'fn f(p: &mut P) { p.hint(Message::plain(MessageKey::X));'
            ' p.expected("expression"); self.error(Message::plain(MessageKey::Y)); }'
        )
        self.assertEqual(code, 0)

    def test_syntax_sites_with_text_fail(self):
        for site in (
            'p.hint("try this");',
            'self.error(format!("bad {x}"));',
            'node.convert_to_error("bad");',
            'SyntaxError::new("bad");',
            'SyntaxError::with_kind("bad", kind);',
            'p.wrap_error(m, "bad");',
            'p.warn_at(m, e, "bad");',
        ):
            with self.subTest(site=site):
                code, out = self.run_gate('fn f() { %s }' % site)
                self.assertEqual(code, 1, out)

    def test_diagnostic_sites_with_text_fail(self):
        code, _ = self.run_gate('fn f() { SourceDiagnostic::error(span, "bad"); }')
        self.assertEqual(code, 1)

    def test_test_code_is_ignored(self):
        code, _ = self.run_gate('#[cfg(test)]\nmod tests { fn f() { SyntaxError::new("bad"); } }\n')
        self.assertEqual(code, 0)

    def run_outer(self, source: str) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as l1, tempfile.TemporaryDirectory() as outer:
            (Path(outer) / 'unit.rs').write_text(source)
            out = io.StringIO()
            return message_catalog.gate(l1, out, [outer]), out.getvalue()

    def test_external_with_text_fails_in_outer_layers(self):
        for site in (
            'Message::external("assets are not supported")',
            'Message::external(format!("bad {x}"))',
            'Message::external(\n    "split over lines",\n)',
        ):
            with self.subTest(site=site):
                code, out = self.run_outer('fn f() { let m = %s; }' % site)
                self.assertEqual(code, 1, out)

    def test_external_with_a_variable_passes_in_outer_layers(self):
        code, out = self.run_outer(
            'fn f(e: E) { Message::external(e.to_string()); Message::external(text); }'
        )
        self.assertEqual(code, 0, out)

    def test_external_in_outer_test_code_is_ignored(self):
        code, out = self.run_outer(
            '#[cfg(test)]\nmod tests { fn f() { Message::external("bad"); } }\n'
        )
        self.assertEqual(code, 0, out)

    def test_text_outside_the_message_channel_fails(self):
        for site in (
            'fn f() { FileError::Other("file gone".into()); }',
            'fn f() { FileError::Other(format!("lock {x}")); }',
            'fn f() { exit_argument_error("error: bad\n"); }',
            'fn f() { write_stderr("error: bad\n")?; }',
            'fn f() { write_stderr(&format!("warning: {x}\n"))?; }',
            '#[derive(Error)]\nenum E { #[error("file not found")] A }',
        ):
            with self.subTest(site=site):
                code, out = self.run_outer(site)
                self.assertEqual(code, 1, out)

    def test_keyed_and_non_message_output_passes(self):
        code, out = self.run_outer(
            'fn f(m: &Message) { FileError::Other(Some(m.clone()));'
            ' write_stderr("\n")?; write_stderr(&text)?;'
            ' write_stderr("watching at http://x/\n")?; exit_argument_error(&m); }'
        )
        self.assertEqual(code, 0, out)

    def test_text_outside_the_message_channel_in_test_code_is_ignored(self):
        code, out = self.run_outer(
            '#[cfg(test)]\nmod tests { fn f() { FileError::Other("x".into()); write_stderr("error: x\n"); } }\n'
        )
        self.assertEqual(code, 0, out)

    def test_the_repository_passes(self):
        out = io.StringIO()
        self.assertEqual(message_catalog.gate(out=out), 0, out.getvalue())


if __name__ == '__main__':
    unittest.main()
