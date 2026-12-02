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

    def test_the_repository_passes(self):
        out = io.StringIO()
        self.assertEqual(message_catalog.gate(out=out), 0, out.getvalue())


if __name__ == '__main__':
    unittest.main()
