"""Tests of the programs CI downloads (ENG-7.5; standards.md test case 25a): `checked_download.py`,
`cargo_tool.py`, `rust_toolchain.py` and the lock file of `wrangler` (CIN-3.6). Every download is
invented: no network but a server of this machine.
"""
import base64
import contextlib
import hashlib
import http.server
import io
import json
import os
import pathlib
import subprocess
import tarfile
import tempfile
import threading
import tomllib
import unittest
import urllib.error
import urllib.request

from scripts.ci.tests.support import SCRIPTS

import cargo_tool
import rust_toolchain
from checked_download import DownloadRefused, compared

ROOT = SCRIPTS.parent.parent
WRANGLER = SCRIPTS / "wrangler"
TOOLS = ("just", "cargo-deny", "cargo-llvm-cov", "cargo-fuzz")
WRANGLER_VERSION = "4.173.1"


def archive(files):
    """Return a compressed tar of `files`, contents by path."""
    raw = io.BytesIO()
    with tarfile.open(fileobj=raw, mode="w:gz") as written:
        for name, content in files.items():
            entry = tarfile.TarInfo(name)
            entry.size = len(content)
            written.addfile(entry, io.BytesIO(content))
    return raw.getvalue()


def one_byte_changed(content):
    """Return `content` with its last byte changed."""
    return content[:-1] + bytes([content[-1] ^ 1])


def sha256(content):
    return hashlib.sha256(content).hexdigest()


class ComparedTest(unittest.TestCase):
    def test_eng_7_5_only_the_bytes_of_the_repository_pass(self):
        content = b"an invented program"
        self.assertEqual(compared(content, sha256(content), "one"), content)
        for changed, digest in ((one_byte_changed(content), sha256(content)), (content, ""),
                                (content, sha256(content)[:20])):
            with self.subTest(digest=digest), self.assertRaisesRegex(DownloadRefused, "ENG-7.5"):
                compared(changed, digest, "one")


class CargoToolTest(unittest.TestCase):
    def setUp(self):
        self.package = archive({"just-9.8.7/Cargo.toml": b"[package]\n",
                                "just-9.8.7/Cargo.lock": b"version = 4\n"})
        self.built = []

    def build(self, command):
        """Stand for Cargo: note the command and the files of the folder it builds from."""
        folder = pathlib.Path(command[command.index("--path") + 1])
        self.built.append((command[:-1], folder.name, sorted(p.name for p in folder.iterdir())))

    def install(self, package):
        """Install the invented `just` when `package` is what crates.io answers."""
        def fetch(url):
            self.assertEqual(url, "https://static.crates.io/crates/just/just-9.8.7.crate")
            return package

        cargo_tool.install("just", "9.8.7", sha256(self.package), fetch, self.build)

    def test_eng_7_5_a_tool_is_built_from_the_package_that_was_compared_with_its_lock_file(self):
        self.install(self.package)
        self.assertEqual(self.built, [(["cargo", "install", "--locked", "--path"], "just-9.8.7",
                                       ["Cargo.lock", "Cargo.toml"])])

    def test_eng_7_5_case_25a_a_package_of_just_with_one_byte_changed_is_never_unpacked(self):
        """The changed byte is one the unpacking does not read, so that only the comparison can
        stop it."""
        with self.assertRaisesRegex(DownloadRefused, "just-9.8.7 has the SHA-256"):
            self.install(self.package + b"\0")
        with self.assertRaisesRegex(DownloadRefused, "just-9.8.7 has the SHA-256"):
            self.install(one_byte_changed(self.package))
        self.assertEqual(self.built, [])

    def test_eng_7_5_the_repository_names_each_tool_once(self):
        text = cargo_tool.PROGRAMS.read_text(encoding="utf-8")
        self.assertEqual(sorted(tomllib.loads(text)["cargo"]), sorted(TOOLS))
        for tool in TOOLS:
            version, digest = cargo_tool.read_tool(text, tool)
            with self.subTest(tool=tool):
                self.assertRegex(version, r"^[0-9]+\.[0-9]+\.[0-9]+$")
                self.assertRegex(digest, r"^[0-9a-f]{64}$")
        with self.assertRaisesRegex(DownloadRefused, "other is not in programs.toml"):
            cargo_tool.read_tool(text, "other")


class RustToolchainTest(unittest.TestCase):
    MANIFEST = b'manifest-version = "2"\n'

    def compared(self, answer, pinned):
        """Return the manifest of an invented version, when the server gives `answer`."""
        return rust_toolchain.compared_manifest(
            "9.8.7", f'[manifest]\n"9.8.7" = "{sha256(pinned)}"\n', lambda url: answer)

    def test_eng_7_5_a_manifest_with_one_byte_changed_stops_before_rustup(self):
        self.assertEqual(self.compared(self.MANIFEST, self.MANIFEST), self.MANIFEST)
        with self.assertRaisesRegex(DownloadRefused, "the manifest of Rust 9.8.7"):
            self.compared(one_byte_changed(self.MANIFEST), self.MANIFEST)

    def test_eng_7_5_a_version_without_a_sha_256_is_not_downloaded(self):
        def fetch(url):
            raise AssertionError(url)

        with self.assertRaisesRegex(DownloadRefused, "Rust 9.8.6 has no SHA-256"):
            rust_toolchain.compared_manifest("9.8.6", '[manifest]\n"9.8.7" = ""\n', fetch)
        for channel in ("stable", "nightly-2026-12-01", "1.97"):
            with self.subTest(channel=channel), self.assertRaises(DownloadRefused):
                rust_toolchain.channel_of(f'[toolchain]\nchannel = "{channel}"\n')

    def test_eng_7_5_the_version_of_the_repository_has_its_sha_256(self):
        version = rust_toolchain.channel_of(
            (ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))
        manifests = tomllib.loads(rust_toolchain.MANIFESTS.read_text(encoding="utf-8"))["manifest"]
        self.assertRegex(manifests[version], r"^[0-9a-f]{64}$")

    def test_eng_7_5_rustup_gets_the_bytes_that_were_compared_and_the_parts_from_rust(self):
        class Stay(urllib.request.HTTPRedirectHandler):
            def redirect_request(self, *_arguments):
                return None

        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), Stay())
        path = "/dist/channel-rust-9.8.7.toml"
        with rust_toolchain.serving(rust_toolchain.answers("9.8.7", self.MANIFEST)) as address:
            with opener.open(address + path) as answer:
                self.assertEqual(answer.read(), self.MANIFEST)
            with opener.open(f"{address}{path}.sha256") as answer:
                self.assertEqual(answer.read().split(),
                                 [sha256(self.MANIFEST).encode(), b"channel-rust-9.8.7.toml"])
            with self.assertRaises(urllib.error.HTTPError) as sent:
                opener.open(f"{address}/dist/2026-07-09/rustc.tar.xz")
            sent.exception.close()
        self.assertEqual(sent.exception.headers["Location"],
                         "https://static.rust-lang.org/dist/2026-07-09/rustc.tar.xz")

    def test_eng_7_5_rustup_installs_from_this_machine_and_no_later_step_installs_by_itself(self):
        with tempfile.TemporaryDirectory() as name:
            folder = pathlib.Path(name)
            (folder / "rustup").write_text(
                '#!/bin/sh\necho "$* $RUSTUP_DIST_SERVER" >> "$CALLS"\n', encoding="utf-8")
            (folder / "rustup").chmod(0o755)
            (folder / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "9.8.7"\n',
                                                        encoding="utf-8")
            program = (
                "import pathlib, sys; sys.path.insert(0, sys.argv[1]); import rust_toolchain as r;"
                "r.MANIFESTS = pathlib.Path('manifests.toml');"
                "r.compared_manifest.__defaults__ = (lambda url: sys.argv[2].encode(),);"
                "sys.exit(r.main([]))")
            environment = {**os.environ, "PATH": f"{folder}{os.pathsep}{os.environ['PATH']}",
                           "CALLS": str(folder / "calls"), "GITHUB_ENV": str(folder / "env")}
            for pinned, status in (("another manifest", 1), ("a manifest", 0)):
                (folder / "manifests.toml").write_text(
                    f'[manifest]\n"9.8.7" = "{sha256(pinned.encode())}"\n', encoding="utf-8")
                result = subprocess.run(
                    ["python3", "-c", program, str(SCRIPTS), "a manifest"], cwd=folder,
                    env=environment, capture_output=True, text=True, check=False)
                self.assertEqual(result.returncode, status, result.stdout + result.stderr)
                self.assertEqual((folder / "calls").exists(), status == 0)
            self.assertRegex((folder / "calls").read_text(encoding="utf-8"),
                             r"^toolchain install --no-self-update http://127\.0\.0\.1:\d+\n$")
            self.assertEqual((folder / "env").read_text(encoding="utf-8"),
                             "RUSTUP_AUTO_INSTALL=0\n")

    def test_eng_7_5_the_origin_of_a_manifest_needs_the_signature_of_the_key_of_rust(self):
        with tempfile.TemporaryDirectory() as home:
            gpg = ["gpg", "--homedir", home, "--batch", "--quiet", "--pinentry-mode", "loopback",
                   "--passphrase", ""]
            subprocess.run([*gpg, "--quick-generate-key", "invented", "ed25519", "sign"],
                           check=True, capture_output=True)
            self.addCleanup(subprocess.run, ["gpgconf", "--homedir", home, "--kill", "all"],
                            capture_output=True, check=False)
            listed = subprocess.run([*gpg, "--with-colons", "--list-keys"], check=True,
                                    capture_output=True, text=True).stdout
            fingerprint = next(line.split(":")[9] for line in listed.splitlines()
                               if line.startswith("fpr:"))
            key = subprocess.run([*gpg, "--armor", "--export"], check=True,
                                 capture_output=True).stdout
            signature = subprocess.run([*gpg, "--armor", "--detach-sign"], input=self.MANIFEST,
                                       check=True, capture_output=True).stdout

        def fetch(manifest):
            files = {"rust-key.gpg.ascii": key, "channel-rust-9.8.7.toml": manifest,
                     "channel-rust-9.8.7.toml.asc": signature}
            return lambda url: files[url.rsplit("/", 1)[-1]]

        printed = io.StringIO()
        with contextlib.redirect_stdout(printed):
            rust_toolchain.print_origin("9.8.7", fetch(self.MANIFEST), fingerprint)
        self.assertEqual(printed.getvalue(), f'"9.8.7" = "{sha256(self.MANIFEST)}"\n')
        for manifest, expected in ((one_byte_changed(self.MANIFEST), fingerprint),
                                   (self.MANIFEST, rust_toolchain.KEY_FINGERPRINT)):
            with self.subTest(expected=expected), self.assertRaises(DownloadRefused):
                rust_toolchain.print_origin("9.8.7", fetch(manifest), expected)


REGISTRY = "https://registry.npmjs.org/"
INSTALL = ["npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund"]


class WranglerTest(unittest.TestCase):
    FILES = {
        "package/package.json": json.dumps({
            "name": "wrangler", "version": WRANGLER_VERSION, "bin": "wrangler.js",
            "scripts": {"postinstall": "touch ran"}}).encode(),
        "package/wrangler.js": b"#!/usr/bin/env node\n"}
    PACKAGE = archive(FILES)

    def install(self, answer):
        """Install the invented `wrangler` of a lock file as the workflow does, from a registry of
        this machine that answers `answer`; return the exit status, the output and the folder."""

        class Registry(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.send_header("Content-Length", str(len(answer)))
                self.end_headers()
                self.wfile.write(answer)

            def log_message(self, *_arguments):
                pass

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Registry)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        folder = pathlib.Path(temporary.name)
        root = {"name": "invented", "dependencies": {"wrangler": WRANGLER_VERSION}}
        integrity = base64.b64encode(hashlib.sha512(self.PACKAGE).digest()).decode("ascii")
        locked = {"version": WRANGLER_VERSION, "integrity": f"sha512-{integrity}",
                  "resolved": f"{REGISTRY}wrangler/-/wrangler-{WRANGLER_VERSION}.tgz",
                  "hasInstallScript": True, "bin": {"wrangler": "wrangler.js"}}
        (folder / "package.json").write_text(json.dumps(root), encoding="utf-8")
        (folder / "package-lock.json").write_text(json.dumps({
            "name": "invented", "lockfileVersion": 3, "requires": True,
            "packages": {"": root, "node_modules/wrangler": locked}}), encoding="utf-8")
        result = subprocess.run(
            [*INSTALL, "--registry", f"http://127.0.0.1:{server.server_port}/", "--cache",
             str(folder / "cache"), "--fetch-retries", "0"], cwd=folder, capture_output=True,
            text=True, check=False, env={**os.environ, "NO_PROXY": "127.0.0.1",
                                         "no_proxy": "127.0.0.1"})
        return result.returncode, result.stdout + result.stderr, folder / "node_modules/wrangler"

    def test_eng_7_5_cin_3_6_wrangler_is_installed_without_running_what_it_brings(self):
        status, output, folder = self.install(self.PACKAGE)
        self.assertEqual(status, 0, output)
        self.assertTrue((folder / "wrangler.js").is_file())
        self.assertFalse((folder / "ran").exists())

    def test_eng_7_5_case_25a_a_package_of_wrangler_with_one_byte_changed_installs_nothing(self):
        """The changed byte is one of a file, in a package that `npm` could unpack. `npm` compares
        while it reads: it stops, and leaves no file of the package."""
        name = "package/wrangler.js"
        changed = archive({**self.FILES, name: one_byte_changed(self.FILES[name])})
        status, output, folder = self.install(changed)
        self.assertNotEqual(status, 0)
        self.assertIn("EINTEGRITY", output)
        self.assertFalse(folder.exists())

    def test_eng_7_5_cin_3_6_the_lock_file_of_wrangler_has_the_hash_of_every_package(self):
        used = json.loads((WRANGLER / "package.json").read_text(encoding="utf-8"))
        self.assertEqual(used["dependencies"], {"wrangler": WRANGLER_VERSION})
        locked = json.loads((WRANGLER / "package-lock.json").read_text(encoding="utf-8"))["packages"]
        self.assertEqual(locked[""]["dependencies"], used["dependencies"])
        self.assertEqual(locked["node_modules/wrangler"]["version"], WRANGLER_VERSION)
        for name, package in locked.items():
            if name:
                with self.subTest(package=name):
                    self.assertTrue(package["integrity"].startswith("sha512-"))
                    self.assertTrue(package["resolved"].startswith(REGISTRY))


if __name__ == "__main__":
    unittest.main()
