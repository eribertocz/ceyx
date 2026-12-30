"""What the identity conformance tests prove against each real provider (TST-3.2), whatever its
login steps: `ceyx check` reads the provider, a person of a configured group signs in, is
known to the server and signs out, and a person of no configured group is refused with
`CYX_SIGN_NO_ROLE` and gets no session (SGN-3.8).
"""

import tempfile
from pathlib import Path

from conformance.identity import providers
from conformance.identity.agent import Agent
from conformance.identity.server import Server
from conformance.identity.sign_in import finish

SESSION_COOKIE = "__Host-Http-ceyx-session"
NO_ROLE = "code=CYX_SIGN_NO_ROLE"
SIGNED_OUT = 401
NO_ACCIPITER = "FAIL accipiter.ready CYX_ADM_NEIGHBOR_UNAVAILABLE /accipiter/address"


class Run:
    """The world of one provider's tests: the folder of the run, its authority, the provider
    and the server under test."""

    def __init__(self, start_provider):
        self.temporary = tempfile.TemporaryDirectory(prefix="ceyx-identity-")
        folder = Path(self.temporary.name)
        self.authority = providers.make_authority(folder / "tls")
        self.provider = None
        self.server = None
        try:
            self.provider = start_provider(self.authority)
            self.server = Server(folder / "server", self.provider.issuer, self.authority)
            self.server.start()
        except BaseException:
            self.close()
            raise

    def close(self):
        """Stops the server and the provider and removes the folder of the run."""
        if self.server is not None:
            self.server.stop()
        if self.provider is not None:
            providers.stop(self.provider)
        self.temporary.cleanup()

    def agent(self):
        """A new user agent, with no cookie."""
        return Agent(self.authority.context(), self.server.port)

    def session_cookie(self, agent):
        """The session cookie the agent holds for the server, or None."""
        return agent.cookies.get(providers.SERVER_ADDRESS, {}).get(SESSION_COOKIE)


def check_passes(test, run):
    """`ceyx check` passes against the provider: it misses only Accipiter, which is not there
    (ADM-2.3)."""
    checked = run.server.check()
    failures = [line for line in checked.stdout.splitlines() if line.startswith("FAIL")]
    test.assertEqual(failures, [NO_ACCIPITER], checked.stdout + checked.stderr)
    test.assertEqual(checked.returncode, 1, checked.stdout + checked.stderr)


def signs_in_and_out(test, run, sign_in):
    """A person of a configured group signs in with `sign_in(agent)`, which gives the return
    address; the server knows the person; after signing out it does not. The provider gave every scope
    asked for, so the sign-in leaves no line (SGN-12.5)."""
    agent = run.agent()
    before = run.server.sign_in_lines()
    returned = finish(agent, sign_in(agent))
    test.assertEqual(run.server.sign_in_lines(), before)
    test.assertEqual(returned.status, 200, returned.text()[:500])
    test.assertNotIn("CYX_", returned.text())
    session = run.session_cookie(agent)
    test.assertIsNotNone(session, returned.headers)
    me = agent.server("GET", "/api/v1/me")
    test.assertEqual(me.status, 200, me.text()[:500])
    signed_out = agent.server("POST", "/signout")
    test.assertEqual(signed_out.status, 200, signed_out.text()[:500])
    test.assertIsNone(run.session_cookie(agent))
    agent.cookies[providers.SERVER_ADDRESS][SESSION_COOKIE] = session
    after = agent.server("GET", "/api/v1/me")
    test.assertEqual(after.status, SIGNED_OUT, after.text()[:500])


def refuses_a_person_of_no_group(test, run, sign_in, line):
    """A person of no configured group is refused with `CYX_SIGN_NO_ROLE` and no session, and `line`,
    a name and a level, says why in the log (SGN-12.2)."""
    agent = run.agent()
    returned = finish(agent, sign_in(agent))
    test.assertEqual(returned.status, 200, returned.text()[:500])
    test.assertIn(NO_ROLE, returned.text())
    test.assertIsNone(run.session_cookie(agent))
    test.assertEqual(run.server.sign_in_lines()[-1:], [line])
