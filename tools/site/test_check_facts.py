"""The scope check of check_facts.py. A page that states the result of the
Pandoc test suite also states the number of tests in the test tree. A
released section of CHANGELOG.md is history and keeps the text of its
release."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_facts  # noqa: E402
import site_data  # noqa: E402


class TestSuiteResultScopeTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tokens = check_facts.build_fact_tokens(site_data._REPO)
        self.result = self.tokens["pandoc_testsuite_of"].value

    def unscoped_lines(self, text: str) -> list[int]:
        return [f.line for f in check_facts._scope_findings("CHANGELOG.md", text, self.tokens)]

    def test_a_released_section_keeps_its_result_without_the_tree_count(self) -> None:
        text = (
            "# Changelog\n\n## [Unreleased]\n\n- Fix a reader.\n\n"
            f"## [0.1.0] - 2026-12-01\n\n- {self.result} tests pass.\n"
        )
        self.assertEqual(self.unscoped_lines(text), [])

    def test_the_unreleased_section_states_the_tree_count_with_the_result(self) -> None:
        text = (
            f"# Changelog\n\n## [Unreleased]\n\n- {self.result} tests pass.\n\n"
            "## [0.1.0] - 2026-12-01\n\n- Fix a reader.\n"
        )
        self.assertEqual(self.unscoped_lines(text), [5])


if __name__ == "__main__":
    unittest.main()
