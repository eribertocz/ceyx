"""Tests of the release workflow and of the Containerfile of the image (ADM-8.1, CIN-4.3,
CIN-4.6, CIN-4.7, REL-1, STO-11.11): the order of the jobs, what each may do, and what a pull
request never does.

They read `.github/workflows/release.yml` and `scripts/release/Containerfile` as text; what only
a run can show is shown by the run of this workflow on its pull request.
"""
import pathlib
import re
import tomllib
import unittest

from scripts.release import bill_of_materials, platforms, release_sheet

ROOT = pathlib.Path(__file__).resolve().parents[3]
WORKFLOW = ROOT / release_sheet.RELEASE_WORKFLOW
CONTAINERFILE = ROOT / "scripts" / "release" / "Containerfile"
JOB = re.compile(r"^  ([a-z-]+):\n", re.MULTILINE)
ONLY_ON_A_TAG = "\n    if: github.event_name == 'push'\n"
ORDER = ["check-tag", "browser", "build", "image", "files", "sign", "check", "restore", "push",
         "publish"]
# What a job may do beyond reading the repository (CIN-1.3).
WRITES = {"sign": {"id-token", "attestations"}, "push": {"packages"}, "publish": {"contents"}}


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

    def before(self, name):
        """Return every job that ends before the job `name` starts."""
        direct = needs(self.jobs[name])
        return direct.union(*(self.before(other) for other in direct))

    def in_order(self, job, *parts):
        """Assert that the texts `parts` are in a job, in that order."""
        positions = [self.jobs[job].find(part) for part in parts]
        self.assertNotIn(-1, positions, list(zip(parts, positions)))
        self.assertEqual(positions, sorted(positions))

    def test_rel_1_8_each_job_waits_for_every_one_before_it(self):
        self.assertEqual(list(self.jobs), ORDER)
        for position, name in enumerate(ORDER):
            with self.subTest(job=name):
                self.assertEqual(self.before(name), set(ORDER[:position]))

    def test_rel_1_8_a_pull_request_never_signs_pushes_or_attaches(self):
        for name, job in self.jobs.items():
            with self.subTest(job=name):
                self.assertEqual(ONLY_ON_A_TAG in job, name in WRITES)
        for command, only in (("actions/attest", "sign"), ("push_image.py", "push"),
                              ("skopeo login", "push"), ("attach_files.py", "publish")):
            self.assertEqual([name for name, job in self.jobs.items() if command in job], [only])

    def test_rel_1_6_the_image_is_never_pushed_after_a_sign_in_that_failed(self):
        steps = re.split(r"^      - ", self.jobs["push"].split("    steps:\n")[1], flags=re.MULTILINE)
        commands = [step for step in steps if "skopeo" in step or "push_image.py" in step]
        self.assertEqual([step.split("\n")[0] for step in commands],
                         ["name: Sign in to the registry", "name: Push the image"])
        # A step without a condition runs only when every step before it passed.
        for passing in ("continue-on-error", " if: ", "||", "always()", "set +e"):
            self.assertNotIn(passing, self.jobs["push"].split("    steps:\n")[1])

    def test_rel_1_8_the_check_waits_for_the_signatures_and_only_a_pull_request_lacks_them(self):
        condition = " ".join(self.jobs["check"].split("    if: >-\n")[1].split("    runs-on")[0].split())
        self.assertEqual(condition, (
            "${{ !cancelled() && needs.files.result == 'success' && (needs.sign.result == 'success' || "
            "(github.event_name == 'pull_request' && needs.sign.result == 'skipped')) }}"))
        self.assertIn("    if: ${{ !cancelled() && needs.check.result == 'success' }}\n",
                      self.jobs["restore"])
        self.assertIn('delivery_check.py --version "$VERSION" --folder release', self.jobs["check"])

    def test_rel_1_8_only_a_pull_request_rehearses(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        rehearsal = "      REHEARSAL: ${{ github.event_name == 'pull_request' && '--rehearsal' || '' }}\n"
        self.assertEqual(text.count(rehearsal), 4)
        self.assertEqual(text.count("'--rehearsal'"), 4)

    def test_rel_1_8_a_failure_inside_a_pipe_stops_its_step(self):
        self.assertIn("\ndefaults:\n  run:\n    shell: bash\n", WORKFLOW.read_text(encoding="utf-8"))

    def test_rel_1_8_nothing_changes_after_the_checksums(self):
        self.in_order("files", "traceability.py", "release_sheet.py", "checksums.py write", "name: release\n")
        self.in_order("publish", "checksums.py verify", "--bundles", "gh release view",
                      "gh release edit", "attach_files.py")

    def test_cin_4_4_the_workflow_says_how_a_tag_runs_again_and_no_line_of_it_uploads(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        head = " ".join(text[:text.index("\nname: release\n")].replace("\n#", " ").split())
        self.assertIn('use "Re-run failed jobs"', head)
        self.assertIn('Never "Re-run all jobs" once `push` has passed', head)
        self.assertNotIn("gh release upload", text)

    def test_cin_1_3_each_job_has_the_least_permissions(self):
        self.assertIn("\npermissions:\n  contents: read\n", WORKFLOW.read_text(encoding="utf-8"))
        for name, job in self.jobs.items():
            with self.subTest(job=name):
                found = set(re.findall(r"^      ([a-z-]+): write$", job, re.MULTILINE))
                self.assertEqual(found, WRITES.get(name, set()))

    def test_cin_1_3_every_image_a_job_runs_is_pinned_by_digest(self):
        channel = tomllib.loads((ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))
        channel = channel["toolchain"]["channel"]
        build = self.jobs["build"]
        self.assertRegex(build, rf'BUILD_IMAGE: "docker.io/library/rust:{channel}-bullseye\\\n'
                                r" +@sha256:[0-9a-f]{64}\"\n")
        self.assertIn(f"--env RUSTUP_TOOLCHAIN={channel} ", build)
        self.assertIn("--require-hashes", self.jobs["files"])
        self.assertNotRegex(WORKFLOW.read_text(encoding="utf-8"),
                            r"apt-get|cargo install|npm install|brew |curl |wget ")

    def test_adm_8_1_cin_4_6_every_program_holds_the_browser_application(self):
        self.in_order("browser", "npm --prefix browser run build", "browser_packages.mjs",
                      "components.py", "path: target/browser/", "path: components/")
        self.in_order("build", "name: browser\n          path: target/browser\n",
                      "CEYX_APPLICATION: ${{ github.workspace }}/target/browser\n",
                      "CEYX_APPLICATION=/src/target/browser", "package.py")

    def test_rel_1_2_the_linux_archive_is_made_twice_and_compared(self):
        self.in_order("build", "for folder in target target/second; do",
                      '--program "target/$PROGRAM" --browser components/browser.json --output assets',
                      '--program "target/second/$PROGRAM" --browser components/browser.json --output second',
                      "diff --recursive --brief assets second")

    def test_rel_1_7_the_program_of_every_platform_is_read_and_that_of_linux_runs(self):
        self.in_order("build", 'MACOSX_DEPLOYMENT_TARGET: "14.0"', "old_systems.py read",
                      "old_systems.py run", "package.py")
        self.assertEqual(re.findall(r"platform: (\S+)", self.jobs["build"].split("    env:")[0]),
                         list(platforms.BY_IDENTIFIER))

    def test_cin_4_6_rel_1_6_the_image_holds_the_program_of_the_linux_archive(self):
        self.in_order("image", "name: build-linux-x86-64\n",
                      'tar -xzf "built/ceyx-$VERSION-linux-x86-64.tar.gz" -C "$context" ceyx',
                      "--file scripts/release/Containerfile", "--format oci-archive",
                      "--containerfile scripts/release/Containerfile")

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
        self.assertIn("podman $STORAGE run --rm --read-only --network none", image)

    def test_rel_1_6_every_command_of_podman_uses_a_storage_that_writes_no_notes_in_the_image(self):
        image = self.jobs["image"]
        self.in_order("image", "STORAGE=--storage-driver vfs --root $RUNNER_TEMP/storage",
                      "podman $STORAGE build")
        commands = re.findall(r"podman (?=[^\n]*(?:build|inspect|run|save) )(\S+)", image)
        self.assertEqual(commands, ["$STORAGE"] * 4)

    def test_rel_1_5_every_file_of_c6_has_a_bundle_with_itself_as_the_only_subject(self):
        sign = self.jobs["sign"]
        suffixes = re.findall(r"^          - (\S+)$", sign, re.MULTILINE)
        self.assertEqual(sorted(f"ceyx-0.4.0-{suffix}" for suffix in suffixes),
                         platforms.signed_files("0.4.0"))
        self.in_order("sign", "FILE: ceyx-${{ needs.check-tag.outputs.version }}-${{ matrix.file }}\n",
                      "subject-path: release/${{ env.FILE }}\n", '"bundle/$FILE.sigstore.json"')
        self.assertEqual(release_sheet.RELEASE_WORKFLOW, ".github/workflows/release.yml")

    def test_cin_4_7_sto_11_11_rel_1_9_the_previous_archive_is_restored_before_the_publication(self):
        self.in_order("restore", "previous_release.py tag", "previous_release.py files",
                      "gh release download", "previous_release.py program",
                      'tar -xzf "release/ceyx-$VERSION-linux-x86-64.tar.gz" -C current ceyx',
                      "restore_previous.py --previous previous/ceyx", "--current current/ceyx")

    def test_cin_4_2_a_known_defect_stops_a_tag_before_anything_is_built(self):
        step = ('      - name: No known defect\n        run: python3 scripts/release/known_defects.py '
                '${REHEARSAL:+"$REHEARSAL"}\n')
        self.assertIn(step, self.jobs["check-tag"])
        for name in ORDER[1:]:
            self.assertIn("check-tag", self.before(name))

    def test_tst_1_4_only_a_rehearsal_goes_on_with_a_rule_nothing_covers(self):
        self.assertIn('-traceability.md" ${REHEARSAL:+"$REHEARSAL"}\n', self.jobs["files"])

    def test_cin_4_3_a_tag_without_release_notes_stops_before_anything_is_built(self):
        self.in_order("check-tag", "git merge-base --is-ancestor", 'spec/releases/$VERSION.md" ]')


if __name__ == "__main__":
    unittest.main()
