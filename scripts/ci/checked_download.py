"""A download compared with its SHA-256 before it is given to anyone (ENG-7.5).

Nothing is retried (CIN-3.3): a download that fails, or whose bytes are others, stops the job.
"""
import hashlib
import re
import urllib.request

TIMEOUT_SECONDS = 60
SHA_256 = re.compile(r"[0-9a-f]{64}")


class DownloadRefused(ValueError):
    """What was downloaded is not what the repository names; the message says why."""


def download(url):
    """Return the bytes at `url`."""
    with urllib.request.urlopen(url, timeout=TIMEOUT_SECONDS) as answer:
        return answer.read()


def compared(content, sha256, name):
    """Return `content` when its SHA-256 is `sha256`; raise DownloadRefused when it is not."""
    if not SHA_256.fullmatch(sha256):
        raise DownloadRefused(f"ENG-7.5: {name} has no SHA-256 in the repository")
    found = hashlib.sha256(content).hexdigest()
    if found != sha256:
        raise DownloadRefused(f"ENG-7.5: {name} has the SHA-256 {found}, not {sha256}")
    return content
