import unittest

from errors import SandboxError


class ErrorTest(unittest.TestCase):
    def test_the_line_says_what_where_and_what_to_do(self):
        error = SandboxError("CMD is empty", "the make command line", "pass CMD")
        self.assertEqual(str(error), "sandbox: CMD is empty · the make command line · pass CMD")
