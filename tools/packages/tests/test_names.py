import unittest

from tools.packages.model import PackageError
from tools.packages.names import snake, unique


class NamesTest(unittest.TestCase):
    def test_snake_joins_the_words_of_a_name(self):
        cases = [
            ("Payer City, State, ZIP Code", "payer_city_state_zip_code"),
            ("Corrected Patient/Insured Name", "corrected_patient_insured_name"),
            ("Payer WEB Site", "payer_web_site"),
            ("  Claim -- Date (DTM)  ", "claim_date_dtm"),
            ("Café Name", "caf_name"),
            ("2nd Address", "n_2nd_address"),
            ("124", "n_124"),
        ]
        for text, name in cases:
            with self.subTest(text=text):
                self.assertEqual(snake(text, "here"), name)

    def test_a_name_without_letters_or_digits_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            snake(" / ", "here · occurrence name")
        self.assertEqual(
            str(raised.exception), 'here · occurrence name · " / " holds no ASCII letter or digit · give it letters or digits'
        )

    def test_unique_numbers_repeated_names_in_order(self):
        cases = [
            ((), ()),
            (("a", "b"), ("a", "b")),
            (("a", "a", "b", "a"), ("a", "a_2", "b", "a_3")),
            (("a", "a_2", "a"), ("a", "a_2", "a_3")),
            (("a_2", "a", "a"), ("a_2", "a", "a_3")),
        ]
        for names, expected in cases:
            with self.subTest(names=names):
                self.assertEqual(unique(names), expected)
