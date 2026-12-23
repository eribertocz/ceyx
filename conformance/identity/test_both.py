"""One installation that signs people in at Keycloak and at Ory Hydra at the same time, each at its
pinned version (REL-5.1, TST-3.2): a person of each, their sessions side by side, and the sign-out
of each at their own provider."""

import json
import tempfile
import unittest
from pathlib import Path

from conformance.identity import providers, sign_in
from conformance.identity.agent import Agent
from conformance.identity.cases import NO_ROLE, SESSION_COOKIE, SIGNED_OUT
from conformance.identity.server import Server

READER = ("reader_north", "invented-password-north")
HYDRA_ENTRY = "hydra"
HYDRA_PREFIX = "partner/"
KEYCLOAK_ENTRY = "people"


class BothTest(unittest.TestCase):
    """The server under test with an issuer entry for each provider, Keycloak the first."""

    @classmethod
    def setUpClass(cls):
        cls.temporary = tempfile.TemporaryDirectory(prefix="ceyx-identity-both-")
        cls.addClassCleanup(cls.temporary.cleanup)
        folder = Path(cls.temporary.name)
        cls.authority = providers.make_authority(folder / "tls")
        cls.keycloak = providers.start_keycloak(cls.authority)
        cls.addClassCleanup(providers.stop, cls.keycloak)
        cls.hydra = providers.start_hydra(cls.authority, f"/{HYDRA_ENTRY}")
        cls.addClassCleanup(providers.stop, cls.hydra)
        cls.server = Server(folder / "server", cls.keycloak.issuer, cls.authority,
                            second=(HYDRA_ENTRY, cls.hydra.issuer, HYDRA_PREFIX))
        cls.server.start()
        cls.addClassCleanup(cls.server.stop)

    def signed_in(self, entry, person=READER):
        """The agent of `person` after signing in at `entry`, and the answer of the return."""
        agent = Agent(self.authority.context(), self.server.port)
        if entry == HYDRA_ENTRY:
            address = sign_in.hydra(agent, self.hydra, person[0], entry)
        else:
            address = sign_in.keycloak(agent, *person, entry)
        return agent, sign_in.finish(agent, address)

    def session_of(self, agent):
        """The session cookie `agent` holds for the server, or None."""
        return agent.cookies.get(providers.SERVER_ADDRESS, {}).get(SESSION_COOKIE)

    def test_rel_5_7_ceyx_check_reads_both_providers(self):
        checked = self.server.check()
        self.assertEqual(checked.returncode, 0, checked.stdout + checked.stderr)

    def test_rel_5_1_rel_5_6_a_person_of_each_provider_signs_in_and_out_side_by_side(self):
        agents = {}
        for entry, provider in ((KEYCLOAK_ENTRY, self.keycloak), (HYDRA_ENTRY, self.hydra)):
            agent, returned = self.signed_in(entry)
            self.assertNotIn("CYX_", returned.text())
            self.assertIsNotNone(self.session_of(agent), returned.headers)
            agents[entry] = (agent, provider)
        for agent, provider in agents.values():
            me = agent.server("GET", "/api/v1/me")
            self.assertEqual(me.status, 200, me.text()[:500])
            self.assertEqual(json.loads(me.body)["id"]["issuer"], provider.issuer)
        agent, provider = agents.pop(KEYCLOAK_ENTRY)
        session = self.session_of(agent)
        address = json.loads(agent.server("POST", "/signout").body)["address"]
        self.assertTrue(address.startswith(provider.issuer), address)
        agent.cookies[providers.SERVER_ADDRESS][SESSION_COOKIE] = session
        self.assertEqual(agent.server("GET", "/api/v1/me").status, SIGNED_OUT)
        agent, provider = agents.pop(HYDRA_ENTRY)
        self.assertEqual(agent.server("GET", "/api/v1/me").status, 200)
        address = json.loads(agent.server("POST", "/signout").body)["address"]
        self.assertTrue(address.startswith(provider.issuer), address)

    def test_rel_5_3_a_person_of_no_group_at_the_second_provider_is_refused(self):
        agent, returned = self.signed_in(HYDRA_ENTRY, ("outsider", ""))
        self.assertIn(NO_ROLE, returned.text())
        self.assertIsNone(self.session_of(agent))


if __name__ == "__main__":
    unittest.main()
