"""Tests of the release workflow and of the Containerfile of the image (ADM-8.1, CIN-4.3,
CIN-4.5, CIN-4.6, CIN-4.7, STO-11.11): which job builds, checks and attaches what.

They read `.github/workflows/release.yml` and `scripts/release/Containerfile` as text; what only
a run can show is shown by the run of this workflow on its pull request.
"""
import pathlib
import re
import unittest

from scripts.release import bill_of_materials

ROOT = pathlib.Path(__file__).resolve().parents[3]
WORKFLOW = ROOT / ".github" / "workflows" / "release.yml"
CONTAINERFILE = ROOT / "scripts" / "release" / "Containerfile"
JOB = re.compile(r"^  ([a-z-]+):\n", re.MULTILINE)


def jobs():
    """Return the text of each job of the release workflow, by name."""
    text = WORKFLOW.read_text(encoding="utf-8")
    body = text[text.index("\njobs:\n") + len("\njobs:\n"):]
    found = list(JOB.finditer(body))
    ends = [match.start() for match in found[1:]] + [len(body)]
    return {match[1]: body[match.end():end] for match, end in zip(found, ends)}


def needs(job):
    """Return the jobs a job's text needs."""
    found = re.search(r"^    needs: (.+)$", job, re.MULTILINE)
    return set(found[1].strip("[]").split(", ")) if found else set()


class ReleaseWorkflowTest(unittest.TestCase):
    def setUp(self):
        self.jobs = jobs()

    def test_adm_8_1_cin_4_6_every_executable_holds_the_browser_application(self):
        browser = self.jobs["browser"]
        self.assertIn("npm --prefix browser run build", browser)
        self.assertIn("path: target/browser/", browser)
        build = self.jobs["build"]
        self.assertIn("browser", needs(build))
        self.assertIn("CEYX_APPLICATION: ${{ github.workspace }}/target/browser\n", build)
        self.assertIn("name: browser\n          path: target/browser\n", build)
        self.assertLess(build.index("name: browser"), build.index("cargo build --release"))

    def test_cin_4_6_the_image_is_an_oci_archive_of_the_linux_executable_in_no_registry(self):
        image = self.jobs["image"]
        self.assertEqual(needs(image), {"check-tag", "build"})
        self.assertIn("name: build-x86_64-unknown-linux-gnu\n", image)
        self.assertIn("--file scripts/release/Containerfile", image)
        self.assertIn('archive="ceyx-$VERSION-$TARGET.oci.tar"', image)
        self.assertIn("--format oci-archive", image)
        self.assertIn('--containerfile scripts/release/Containerfile --output "assets/$archive.cdx.json"',
                      image)
        workflow = WORKFLOW.read_text(encoding="utf-8")
        for command in ("podman push", "docker push", "buildah push", "skopeo copy"):
            self.assertNotIn(command, workflow)

    def test_adm_8_1_the_image_runs_ceyx_serve_as_65532_read_only_apart_from_data(self):
        text = CONTAINERFILE.read_text(encoding="utf-8")
        bill_of_materials.base_image(text)
        self.assertIn("\nUSER 65532:65532\n", text)
        self.assertIn('\nENTRYPOINT ["/ceyx"]\nCMD ["serve"]\n', text)
        self.assertIn('\nVOLUME ["/data"]\n', text)
        self.assertIn("COPY --chown=0:0 --chmod=0555 ceyx /ceyx\n", text)
        self.assertIn("COPY --chown=65532:65532 data /data\n", text)
        image = self.jobs["image"]
        self.assertIn("'65532:65532 [\"/ceyx\"] [\"serve\"]'", image)
        self.assertIn("podman run --rm --read-only --network none", image)

    def test_cin_4_7_sto_11_11_the_previous_archive_is_restored_before_anything_is_attached(self):
        restore = self.jobs["restore"]
        self.assertEqual(needs(restore), {"check-tag", "build"})
        self.assertIn("python3 scripts/release/previous_release.py tag", restore)
        self.assertIn("--pattern \"$executable\" --pattern SHA256SUMS", restore)
        self.assertLess(restore.index("previous_release.py verify"),
                        restore.index("restore_previous.py"))
        self.assertIn('--current "built/ceyx-$VERSION-$TARGET"', restore)
        self.assertNotIn("if:", restore)
        self.assertTrue({"image", "restore"} <= needs(self.jobs["assets"]))

    def test_cin_4_3_cin_4_6_the_image_archive_is_attested_with_the_executables(self):
        attest = self.jobs["attest"]
        self.assertTrue({"build", "image"} <= needs(attest))
        self.assertIn("subject-path: assets/ceyx-*-x86_64-unknown-linux-gnu.oci.tar\n", attest)
        self.assertIn("if: github.event_name == 'push'", attest)
        self.assertEqual(needs(self.jobs["publish"]), {"check-tag", "attest", "assets"})

    def test_cin_4_5_the_assets_of_0_2_0_and_not_those_of_0_4_0(self):
        assets = self.jobs["assets"]
        self.assertIn("cp contracts/design-tokens/ceyx.design_tokens.json release/", assets)
        self.assertIn("name: image\n          path: release\n", assets)
        self.assertLess(assets.index("ceyx.design_tokens.json"), assets.index("xargs sha256sum > SHA256SUMS"))
        self.assertNotIn("compatibility.json", WORKFLOW.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
