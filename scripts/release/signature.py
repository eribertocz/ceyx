"""The signature of a file of a release of the platform (REL-1.5, REL-1.8): its Sigstore bundle, made
without a key by the release workflow of a repository for the tag of a version, on a runner of the
code host. `gh attestation verify` reads it.
"""
import subprocess

WORKFLOW = ".github/workflows/release.yml"
ISSUER = "https://token.actions.githubusercontent.com"


class CommandFailed(ValueError):
    """A command that must succeed failed; the message holds what it printed."""


def run(command):
    """Run a command that must succeed; its output is shown only when it fails."""
    result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            encoding="utf-8", check=False)
    if result.returncode != 0:
        raise CommandFailed(f"REL-1.8: {' '.join(command[:3])} failed\n{result.stdout}")


def verify(path, bundle, repository, version, run_command=run):
    """Fail unless `bundle` is the signature the release `version` of `repository` made of the file
    at `path`."""
    identity = f"https://github.com/{repository}/{WORKFLOW}@refs/tags/v{version}"
    run_command(["gh", "attestation", "verify", str(path), "--bundle", str(bundle),
                 "--repo", repository, "--cert-identity", identity,
                 "--cert-oidc-issuer", ISSUER, "--deny-self-hosted-runners"])
