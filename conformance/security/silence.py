"""The check `silence` (TST-2.5 kind 5): "someone else's" and "does not exist" answer the same,
byte for byte except the request identifier (CON-13.4, PRI-8).

`difference` says what tells two answers apart: their status, a header line or their body.
"""
from conformance.security.library import without_request_identifier

PARTS = ("status", "header lines", "body")


def difference(hidden, absent):
    """The name of the first part in which the answer about a `hidden` item and the one about an
    `absent` item differ, or `None` when nobody can tell one from the other."""
    pairs = zip(PARTS, without_request_identifier(hidden), without_request_identifier(absent))
    return next((part for part, first, second in pairs if first != second), None)
