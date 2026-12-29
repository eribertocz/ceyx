"""The identity conformance tests against Keycloak at its pinned version (TST-3.2)."""

import unittest

from conformance.identity import cases, providers, sign_in

READER = ("reader_north", "invented-password-north")
OUTSIDER = ("outsider", "invented-password-outsider")


class KeycloakTest(unittest.TestCase):
    """The server under test against Keycloak, with the realm `ceyx`."""

    run_of_provider = None

    @classmethod
    def setUpClass(cls):
        cls.run_of_provider = cases.Run(providers.start_keycloak)

    @classmethod
    def tearDownClass(cls):
        cls.run_of_provider.close()

    def test_tst_3_2_ceyx_check_passes_against_keycloak(self):
        cases.check_passes(self, self.run_of_provider)

    def test_tst_3_2_a_reader_signs_in_at_keycloak_and_signs_out(self):
        cases.signs_in_and_out(self, self.run_of_provider,
                               lambda agent: sign_in.keycloak(agent, *READER))

    def test_tst_3_2_sgn_12_2_a_person_of_no_group_at_keycloak_is_refused(self):
        # Keycloak leaves the claim out for a person in no group.
        cases.refuses_a_person_of_no_group(self, self.run_of_provider,
                                           lambda agent: sign_in.keycloak(agent, *OUTSIDER),
                                           ("sign_in_refused.no_groups", "warn"))


if __name__ == "__main__":
    unittest.main()
