import unittest

from release_version import next_release, release_notes


class ReleaseVersionTests(unittest.TestCase):
    def test_patch_minor_major_increments(self):
        self.assertEqual(next_release("1.2.3", "v1.2.3", "Fix typo #patch")["tag"], "v1.2.4")
        self.assertEqual(next_release("1.2.3", "v1.2.3", "Add tool #minor")["tag"], "v1.3.0")
        self.assertEqual(next_release("1.2.3", "v1.2.3", "Break API #major")["tag"], "v2.0.0")

    def test_highest_level_wins_case_insensitively(self):
        result = next_release("1.2.3", "v1.2.3", "fix #patch\nfeature #MINOR\nbreak #major")
        self.assertEqual((result["level"], result["version"]), ("major", "2.0.0"))

    def test_markers_must_be_whole_tokens(self):
        result = next_release("1.2.3", "v1.2.3", "literal #patchwork")
        self.assertEqual(result["should_release"], "false")

    def test_prerelease_tag_matches_its_cargo_core_version(self):
        result = next_release("0.1.0", "v0.1.0-alpha", "small fix #patch")
        self.assertEqual(result["version"], "0.1.1")

    def test_tag_mismatch_fails_instead_of_skipping_a_version(self):
        with self.assertRaisesRegex(ValueError, "does not match"):
            next_release("1.2.3", "v1.2.2", "fix #patch")

    def test_notes_remove_markers_and_deduplicate(self):
        self.assertEqual(
            release_notes("Fix typo #patch\n\nFix typo #patch\nAdd search #minor"),
            "- Fix typo\n- Add search",
        )


if __name__ == "__main__":
    unittest.main()
