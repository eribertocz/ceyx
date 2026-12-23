"""A person signing in to the server under test at a real provider (TST-3.2): the navigation to
`/signin`, the provider's own steps, and the return to `/signin/return`.

At Keycloak the person fills in the provider's login form. Hydra has no login screen of its
own: the address it sends the person to carries a challenge, which these tests accept through
its admin API as a login and consent application would, with the groups of the person in the
ID token.
"""

import json
import urllib.parse
from html.parser import HTMLParser

from conformance.identity.providers import SERVER_ADDRESS

REDIRECTIONS = (301, 302, 303, 307, 308)
MOST_STEPS = 10
KEYCLOAK_FORM = "kc-form-login"
HYDRA_GROUPS = {"reader_north": ["north-readers"], "outsider": []}


class SignInError(AssertionError):
    """A step of the sign-in did not answer as a provider or the server should."""


class FormAction(HTMLParser):
    """Finds the `action` of the form of a given `id` in a page."""

    def __init__(self, form_id):
        super().__init__()
        self.form_id = form_id
        self.action = None

    def handle_starttag(self, tag, attrs):
        """Keeps the action of the form whose `id` is the one looked for."""
        attributes = dict(attrs)
        if tag == "form" and attributes.get("id") == self.form_id:
            self.action = attributes.get("action")


def start(agent, entry=""):
    """Navigates to `/signin`, naming the issuer entry `entry` when given (REL-5.4); gives the
    address of the provider it redirects to."""
    query = f"?issuer={entry}" if entry else ""
    answer = agent.navigate(SERVER_ADDRESS + "/signin" + query)
    if answer.status not in REDIRECTIONS or not answer.location:
        raise SignInError(f"/signin answered {answer.status}: {answer.text()[:500]}")
    return answer.location


def follow(agent, address, stop_at):
    """Navigates from `address` through the provider's redirections until one leads to an
    address that starts with `stop_at`; gives that address."""
    for _ in range(MOST_STEPS):
        if address.startswith(stop_at):
            return address
        answer = agent.navigate(address, "cross-site")
        if answer.status not in REDIRECTIONS:
            raise SignInError(f"{address} answered {answer.status}: {answer.text()[:500]}")
        address = urllib.parse.urljoin(address, answer.location)
    raise SignInError(f"no redirection to {stop_at} after {MOST_STEPS} steps")


def keycloak(agent, person, password, entry=""):
    """Signs `person` in at Keycloak, at the issuer entry `entry` when given, through its login
    form; gives the return address."""
    page = login_page(agent, start(agent, entry))
    parser = FormAction(KEYCLOAK_FORM)
    parser.feed(page.text())
    if page.status != 200 or not parser.action:
        raise SignInError(f"the login page answered {page.status}: {page.text()[:500]}")
    answer = agent.submit(parser.action, {"username": person, "password": password})
    if answer.status not in REDIRECTIONS:
        raise SignInError(f"the login form answered {answer.status}: {answer.text()[:500]}")
    return follow(agent, answer.location, SERVER_ADDRESS)


def login_page(agent, authorization):
    """Navigates to the authorization address and through the redirections Keycloak makes
    within its own origin (from 26, to `login-actions/authenticate`); gives the page that
    answers with no redirection."""
    origin = urllib.parse.urlsplit(authorization)[:2]
    address, fetch_site = authorization, "cross-site"
    for _ in range(MOST_STEPS):
        page = agent.navigate(address, fetch_site)
        following = urllib.parse.urljoin(address, page.location)
        if page.status not in REDIRECTIONS or urllib.parse.urlsplit(following)[:2] != origin:
            return page
        address, fetch_site = following, "same-origin"
    raise SignInError(f"the login page still redirects after {MOST_STEPS} steps")


def hydra(agent, provider, person, entry=""):
    """Signs `person` in at Hydra, at the issuer entry `entry` when given, accepting its login and consent challenges; gives the
    return address."""
    login = follow(agent, start(agent, entry), "https://login.invalid/login")
    accepted = accept(agent, provider, "login", challenge(login, "login_challenge"),
                      {"subject": person})
    consent_address = follow(agent, accepted, "https://login.invalid/consent")
    consent_challenge = challenge(consent_address, "consent_challenge")
    request = admin(agent, provider, "GET", "consent", consent_challenge)
    grant = {
        "grant_scope": request.get("requested_scope", []),
        "grant_access_token_audience": request.get("requested_access_token_audience", []),
        "session": {"id_token": {"groups": HYDRA_GROUPS[person]}},
    }
    accepted = accept(agent, provider, "consent", consent_challenge, grant)
    return follow(agent, accepted, SERVER_ADDRESS)


def challenge(address, name):
    """The challenge `name` of the query of `address`."""
    values = urllib.parse.parse_qs(urllib.parse.urlsplit(address).query).get(name)
    if not values:
        raise SignInError(f"{address} carries no {name}")
    return values[0]


def accept(agent, provider, flow, challenge_value, document):
    """Accepts the challenge of the `flow` (`login` or `consent`); gives where to go next."""
    answer = admin(agent, provider, "PUT", f"{flow}/accept", challenge_value, document)
    return answer["redirect_to"]


def admin(agent, provider, method, path, challenge_value, document=None):
    """Calls the admin API of Hydra for the challenge of a flow; gives its JSON answer."""
    flow = path.split("/")[0]
    query = urllib.parse.urlencode({f"{flow}_challenge": challenge_value})
    address = f"{provider.admin}/admin/oauth2/auth/requests/{path}?{query}"
    body = None if document is None else json.dumps(document)
    headers = {} if body is None else {"Content-Type": "application/json"}
    answer = agent.request(method, address, headers, body)
    if answer.status != 200:
        raise SignInError(f"{method} {address} answered {answer.status}: {answer.text()[:500]}")
    return json.loads(answer.body)


def finish(agent, return_address):
    """Navigates to the return address the provider gave; gives the server's answer."""
    return agent.navigate(return_address, "cross-site")
