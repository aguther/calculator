import unittest

from check_glibc import check_versions


class GlibcTests(unittest.TestCase):
    def test_numeric_order_and_inclusive_limit(self):
        self.assertEqual(check_versions("GLIBC_2.9 GLIBC_2.35 GLIBC_2.2.5"), (2, 35))

    def test_newer_version(self):
        with self.assertRaises(ValueError):
            check_versions("GLIBC_2.36 GLIBC_2.35")

    def test_missing_versions(self):
        with self.assertRaises(ValueError):
            check_versions("GLIBC_PRIVATE GLIBCXX_3.4")
