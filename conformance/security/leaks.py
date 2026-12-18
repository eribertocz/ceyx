"""The search of SGN-1.3: no token in a log, a trace, an error, an address or storage.

What is searched is everything the server let out during a case: what it printed (its log
lines; `ceyx serve` exports no trace of its own in 0.2.0, so its traces are what it prints),
every answer it gave (status, header lines and body: errors and the addresses of `Location`),
every address it sent the stand-in provider to (path and query, never a form body, which is
where a token is meant to travel), and the bytes of every file of its storage.

What is searched for is every token, code and secret the provider handed out, and for a JWT also
its payload and its signature alone, which are as secret as the whole.
"""
from urllib.parse import urlsplit

JWT_SEGMENTS = 3


def forms_of(secret):
    """The texts of `secret` that must never be found."""
    forms = {secret}
    segments = secret.split(".")
    if len(segments) == JWT_SEGMENTS:
        forms.update(segment for segment in segments[1:] if segment)
    return forms


def places(server, provider):
    """Each place the server let something out to, by name, as text."""
    found = {"the printed output": server.printed()}
    for number, answer in enumerate(server.answers):
        found[f"answer {number + 1}"] = answer.text()
    for number, request in enumerate(list(provider.received)):
        found[f"the address of request {number + 1} to the provider"] = request["path"]
        location = urlsplit(request["path"])
        found[f"the query of request {number + 1} to the provider"] = location.query
    for path, data in server.stored().items():
        found[f"the stored file {path}"] = data.decode("latin-1")
    return found


def leaks(server, provider, secrets=()):
    """The pairs (secret, place) of each secret of `provider`, or of `secrets`, found in a place
    the server let out; empty when nothing leaked."""
    searched = set(provider.issued) | set(secrets)
    found = []
    for name, text in places(server, provider).items():
        for secret in sorted(searched):
            if any(form in text for form in forms_of(secret)):
                found.append((secret[:24], name))
    return found
