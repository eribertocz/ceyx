"""A stand-in OpenID Connect provider over HTTPS (TST-2.5 kind 3).

It answers discovery, its key set, the token endpoint, user information and sign-out like a
provider, and the token endpoint answers whatever the case scripts: a hostile provider is what
the attack cases need. `scripted` answers any path with any text, `offers` adds members to the
discovery document, and `header_text` is written in the headers of every answer. Every token, code and secret it hands out is kept in `issued`, so that a
case can look for each in everything the server let out (SGN-1.3), and every request it receives
is kept in `received`, so that a case can read the addresses the server sent.
"""
import json
import secrets
import ssl
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

from conformance.security.pki import HOST
from conformance.security.signing import RsaKey, signed_rs256

CLIENT_ID = "ceyx-security"
KEY_SEED = 20270111
KEY_ID = "invented-security-key"
ACCESS_TOKEN_LIFE_SECONDS = 300
ID_TOKEN_LIFE_SECONDS = 300


def token(kind):
    """A new random token of `kind`, readable in a failure message."""
    return f"{kind}-{secrets.token_urlsafe(24)}"


class Provider:
    """The stand-in provider, served on a free port of `localhost` with `certificates`."""

    def __init__(self, certificates):
        self.key = RsaKey(KEY_SEED, KEY_ID)
        self.issued = set()
        self.received = []
        self.lock = threading.Lock()
        self.token_answer = None
        self.user_information = None
        self.scripted = {}
        self.offers = {}
        self.header_text = None
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), handler_for(self))
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(str(certificates.certificate), str(certificates.key))
        self.server.socket = context.wrap_socket(self.server.socket, server_side=True)
        self.issuer = f"https://{HOST}:{self.server.server_address[1]}"
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *_details):
        self.server.shutdown()
        self.server.server_close()

    def keep(self, value):
        """Keeps `value` among the secrets the provider handed out, and returns it."""
        with self.lock:
            self.issued.add(value)
        return value

    def discovery(self):
        """The discovery document (SGN-2.2)."""
        return {
            "issuer": self.issuer,
            "authorization_endpoint": f"{self.issuer}/authorize",
            "token_endpoint": f"{self.issuer}/token",
            "jwks_uri": f"{self.issuer}/jwks",
            "userinfo_endpoint": f"{self.issuer}/userinfo",
            "end_session_endpoint": f"{self.issuer}/logout",
            "code_challenge_methods_supported": ["S256"],
            **self.offers,
        }

    def claims(self, nonce, **changes):
        """The claims of a valid ID token for `nonce`, with `changes` (a value `None` removes
        its claim)."""
        now = int(time.time())
        claims = {
            "iss": self.issuer,
            "sub": "invented-person-0001",
            "aud": CLIENT_ID,
            "azp": CLIENT_ID,
            "exp": now + ID_TOKEN_LIFE_SECONDS,
            "iat": now,
            "nonce": nonce,
            "sid": "invented-provider-session",
            "groups": ["invented-readers"],
        }
        claims.update(changes)
        return {name: value for name, value in claims.items() if value is not None}

    def id_token(self, nonce, **changes):
        """A valid ID token for `nonce`, signed with the provider's key, with `changes`."""
        return self.keep(signed_rs256(self.key, self.claims(nonce, **changes)))

    def tokens(self, id_token):
        """The answer of the token endpoint that carries `id_token` and new access and refresh
        tokens."""
        return {
            "token_type": "Bearer",
            "access_token": self.keep(token("access")),
            "refresh_token": self.keep(token("refresh")),
            "id_token": self.keep(id_token),
            "expires_in": ACCESS_TOKEN_LIFE_SECONDS,
        }

    def answer(self, request):
        """The status and the JSON document answering `request`, or the text of the body: what
        `scripted` holds for its path, before anything else."""
        path = urlsplit(request["path"]).path
        if path in self.scripted:
            return self.scripted[path]
        if path == "/.well-known/openid-configuration":
            return 200, self.discovery()
        if path == "/jwks":
            return 200, {"keys": [self.key.public_jwk()]}
        if path == "/token" and self.token_answer is not None:
            return self.token_answer(request)
        if path == "/userinfo" and self.user_information is not None:
            return self.user_information(request)
        return 400, {"error": "invalid_request"}


def handler_for(provider):
    """The request handler class of `provider`."""

    class Handler(BaseHTTPRequestHandler):
        """Keeps each request, then answers it as the provider says."""

        def do_GET(self):
            self.respond()

        def do_POST(self):
            self.respond()

        def respond(self):
            length = int(self.headers.get("Content-Length") or 0)
            body = self.rfile.read(length).decode("utf-8", "replace")
            request = {
                "method": self.command,
                "path": self.path,
                "headers": dict(self.headers.items()),
                "body": body,
                "form": parse_qs(body),
            }
            with provider.lock:
                provider.received.append(request)
            status, document = provider.answer(request)
            text = document if isinstance(document, str) else json.dumps(document)
            data = text.encode("utf-8")
            self.send_response(status, provider.header_text)
            if provider.header_text is not None:
                self.send_header("WWW-Authenticate", provider.header_text)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(data)

        def log_message(self, *_arguments):
            """Writes nothing: the provider's own lines are not the server's."""

    return Handler
