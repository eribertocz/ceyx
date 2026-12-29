"""The identity conformance tests against Ory Hydra at its pinned version (TST-3.2)."""

import unittest
import urllib.parse

from conformance.identity import cases, providers, sign_in
from conformance.identity.server import ACCIPITER_ADDRESS


class HydraTest(unittest.TestCase):
    """The server under test against Hydra, with the client `ceyx` registered."""

    run_of_provider = None

    @classmethod
    def setUpClass(cls):
        cls.run_of_provider = cases.Run(providers.start_hydra)

    @classmethod
    def tearDownClass(cls):
        cls.run_of_provider.close()

    def sign_in_as(self, person):
        """How `person` signs in at Hydra, for one user agent."""
        provider = self.run_of_provider.provider
        return lambda agent: sign_in.hydra(agent, provider, person)

    def test_tst_3_2_ceyx_check_passes_against_hydra(self):
        cases.check_passes(self, self.run_of_provider)

    def test_sgn_5_1_the_sign_ins_of_these_tests_name_accipiter_in_resource(self):
        run = self.run_of_provider
        address = sign_in.start(run.agent())
        query = urllib.parse.parse_qs(urllib.parse.urlsplit(address).query)
        self.assertEqual(query.get("resource"), [ACCIPITER_ADDRESS])

    def test_tst_3_2_a_reader_signs_in_at_hydra_and_signs_out(self):
        cases.signs_in_and_out(self, self.run_of_provider, self.sign_in_as("reader_north"))

    def test_tst_3_2_sgn_12_2_a_person_of_no_group_at_hydra_is_refused(self):
        # These tests have Hydra send an empty list, which is a list of texts.
        cases.refuses_a_person_of_no_group(self, self.run_of_provider,
                                           self.sign_in_as("outsider"),
                                           ("sign_in_refused.no_role", "info"))


if __name__ == "__main__":
    unittest.main()
